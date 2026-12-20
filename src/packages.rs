use crate::error::Error;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use uffda_runtime::resolver::packages::{
    default_cache_dir, highest_satisfying, parse_specifier, sha256, Integrity, Lockfile,
};
use url::Url;

const DEFAULT_REGISTRY: &str = "https://jsr.io/";

fn registry_url() -> Url {
    if let Ok(value) = std::env::var("KITH_JSR_REGISTRY") {
        if let Ok(url) = Url::parse(&value) {
            return url;
        }
    }
    Url::parse(DEFAULT_REGISTRY).expect("jsr.io")
}

pub struct Project {
    pub root: PathBuf,
    pub imports: BTreeMap<String, String>,
}

impl Project {
    pub fn discover(entry: &Path) -> Result<Option<Self>, Error> {
        let mut dir = entry
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        loop {
            let candidate = dir.join("kith.jsonc");
            if candidate.is_file() {
                return Ok(Some(Self::load(&candidate)?));
            }
            if !dir.pop() {
                return Ok(None);
            }
        }
    }

    fn load(path: &Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path).map_err(|error| Error::new(error.to_string()))?;
        let value = parse_jsonc(&text)?;
        let imports = string_map(value.get("imports"))?;
        let root = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        Ok(Self { root, imports })
    }
}

pub struct Packages {
    registry: Url,
    cache_dir: PathBuf,
    lockfile: Lockfile,
    lock_path: Option<PathBuf>,
    chosen: HashMap<String, Vec<String>>,
    versions: HashMap<String, PackageVersion>,
}

#[derive(Clone)]
struct PackageVersion {
    package: String,
    version: String,
    manifest: BTreeMap<String, String>,
    exports: BTreeMap<String, String>,
}

pub struct FetchedModule {
    pub url: Url,
    pub source: String,
}

impl Packages {
    pub fn open(project: Option<&Project>) -> Result<Self, Error> {
        let registry = registry_url();
        let cache_dir = cache_dir()?;
        let (lockfile, lock_path) = match project {
            Some(project) => {
                let path = project.root.join("kith.lock");
                let lockfile = Lockfile::load(path.clone()).unwrap_or_else(|_| Lockfile::memory());
                (lockfile, Some(path))
            }
            None => (Lockfile::memory(), None),
        };
        Ok(Self {
            registry,
            cache_dir,
            lockfile,
            lock_path,
            chosen: HashMap::new(),
            versions: HashMap::new(),
        })
    }

    pub fn rewrite_alias(
        specifier: &str,
        project: Option<&Project>,
        from_package: bool,
    ) -> Result<String, Error> {
        if !specifier.starts_with('@') {
            return Ok(specifier.to_string());
        }
        if from_package {
            return Err(Error::new(format!(
                "package module must name packages in full, not {specifier}"
            )));
        }
        let Some(project) = project else {
            return Err(Error::new(format!(
                "module name {specifier} needs a kith.jsonc import map"
            )));
        };
        rewrite_alias(specifier, &project.imports)
    }

    pub fn load_export(&mut self, specifier: &str) -> Result<FetchedModule, Error> {
        let parsed = parse_specifier(specifier).map_err(Error::new)?;
        let version = self.choose_version(&parsed.package, parsed.range.as_deref())?;
        let info = self.package_version(&parsed.package, &version)?;
        let path = info.exports.get(&parsed.export).cloned().ok_or_else(|| {
            Error::new(format!(
                "{}@{} does not export {}",
                parsed.package, version, parsed.export
            ))
        })?;
        if !path.ends_with(".kith") {
            return Err(Error::new(format!(
                "a Kith package supplies .kith modules only, not {path}"
            )));
        }
        self.fetch_module(&info, &path)
    }

    pub fn load_relative(&mut self, from: &Url, specifier: &str) -> Result<FetchedModule, Error> {
        if !specifier.starts_with('.') {
            return Err(Error::new(format!(
                "unsupported import specifier {specifier}"
            )));
        }
        let joined = from
            .join(specifier)
            .map_err(|error| Error::new(error.to_string()))?;
        let (package, version, path) = self.file_of(&joined).ok_or_else(|| {
            Error::new(format!(
                "relative import {specifier} left its package version"
            ))
        })?;
        if !path.ends_with(".kith") {
            return Err(Error::new(format!(
                "a Kith package supplies .kith modules only, not {path}"
            )));
        }
        let root = self.package_root(&package, &version)?;
        if !joined.as_str().starts_with(root.as_str()) {
            return Err(Error::new(format!(
                "relative import {specifier} left its package version"
            )));
        }
        let info = self.package_version(&package, &version)?;
        self.fetch_module(&info, &path)
    }

    fn fetch_module(&mut self, info: &PackageVersion, path: &str) -> Result<FetchedModule, Error> {
        let bytes = self.package_file(info, path)?;
        let source = String::from_utf8(bytes).map_err(|error| Error::new(error.to_string()))?;
        let url = self
            .registry
            .join(&format!("{}/{}/{path}", info.package, info.version))
            .map_err(|error| Error::new(error.to_string()))?;
        Ok(FetchedModule { url, source })
    }

    fn choose_version(&mut self, package: &str, range: Option<&str>) -> Result<String, Error> {
        let key = format!(
            "jsr:{package}{}",
            range.map(|range| format!("@{range}")).unwrap_or_default()
        );
        if let Some(version) = self.lockfile.data.specifiers.get(&key) {
            return Ok(version.clone());
        }
        let range = range.unwrap_or("*");
        if let Some(chosen) = self.chosen.get(package) {
            if let Some(version) =
                highest_satisfying(chosen.iter().map(String::as_str), range).map_err(Error::new)?
            {
                self.record_version(&key, package, &version)?;
                return Ok(version);
            }
        }
        let path = format!("{package}/meta.json");
        let bytes = self.download_fresh(&path)?;
        let value: Value =
            serde_json::from_slice(&bytes).map_err(|error| Error::new(error.to_string()))?;
        let versions = value
            .get("versions")
            .and_then(Value::as_object)
            .ok_or_else(|| Error::new("meta.json lists no versions"))?;
        let version = highest_satisfying(
            versions
                .iter()
                .filter(|(_, value)| value.get("yanked") != Some(&Value::Bool(true)))
                .map(|(version, _)| version.as_str()),
            range,
        )
        .map_err(Error::new)?
        .ok_or_else(|| Error::new(format!("{package} has no version matching {range}")))?;
        self.record_version(&key, package, &version)?;
        Ok(version)
    }

    fn record_version(&mut self, key: &str, package: &str, version: &str) -> Result<(), Error> {
        self.lockfile
            .data
            .specifiers
            .insert(key.to_string(), version.to_string());
        self.chosen
            .entry(package.to_string())
            .or_default()
            .push(version.to_string());
        self.save_lock()
    }

    fn package_version(&mut self, package: &str, version: &str) -> Result<PackageVersion, Error> {
        let key = format!("{package}@{version}");
        if let Some(info) = self.versions.get(&key) {
            return Ok(info.clone());
        }
        let meta_path = format!("{package}/{version}_meta.json");
        let bytes = self.download_cached(&meta_path)?;
        let integrity = sha256(&bytes);
        if let Some(locked) = self.lockfile.data.jsr.get(&key) {
            if locked.integrity != integrity {
                return Err(Error::new(format!(
                    "{key}'s version meta does not match the lockfile integrity"
                )));
            }
        }
        self.lockfile
            .data
            .jsr
            .insert(key.clone(), Integrity { integrity });
        self.save_lock()?;
        let parsed: Value =
            serde_json::from_slice(&bytes).map_err(|error| Error::new(error.to_string()))?;
        let files = parsed
            .get("manifest")
            .and_then(Value::as_object)
            .ok_or_else(|| Error::new("version meta lists no manifest"))?;
        let mut manifest = BTreeMap::new();
        for (path, info) in files {
            let path = path
                .strip_prefix('/')
                .ok_or_else(|| Error::new("manifest paths must start with /"))?;
            let hash = info
                .get("checksum")
                .and_then(Value::as_str)
                .and_then(|value| value.strip_prefix("sha256-"))
                .ok_or_else(|| Error::new("manifest entry lacks sha256 checksum"))?;
            manifest.insert(path.to_string(), hash.to_string());
        }
        let mut info = PackageVersion {
            package: package.to_string(),
            version: version.to_string(),
            manifest,
            exports: BTreeMap::new(),
        };
        let project_bytes = self.package_file(&info, "kith.jsonc")?;
        let text =
            String::from_utf8(project_bytes).map_err(|error| Error::new(error.to_string()))?;
        let project = parse_jsonc(&text)?;
        if let Some(exports) = project.get("exports") {
            for (name, path) in exports
                .as_object()
                .ok_or_else(|| Error::new("exports must be an object"))?
            {
                let path = path
                    .as_str()
                    .ok_or_else(|| Error::new("export target must be a string"))?;
                info.exports
                    .insert(name.clone(), relative_project_path(path)?);
            }
        }
        self.versions.insert(key, info.clone());
        Ok(info)
    }

    fn package_file(&self, info: &PackageVersion, path: &str) -> Result<Vec<u8>, Error> {
        let checksum = info.manifest.get(path).ok_or_else(|| {
            Error::new(format!(
                "{}@{} has no file {path}",
                info.package, info.version
            ))
        })?;
        let registry_path = format!("{}/{}/{path}", info.package, info.version);
        if let Some(bytes) = self.read_cache(&registry_path)? {
            if sha256(&bytes) == *checksum {
                return Ok(bytes);
            }
        }
        let bytes = self.download(&registry_path)?;
        if sha256(&bytes) != *checksum {
            return Err(Error::new(format!(
                "{path} does not match its manifest checksum"
            )));
        }
        self.write_cache(&registry_path, &bytes)?;
        Ok(bytes)
    }

    fn package_root(&self, package: &str, version: &str) -> Result<Url, Error> {
        self.registry
            .join(&format!("{package}/{version}/"))
            .map_err(|error| Error::new(error.to_string()))
    }

    fn file_of(&self, url: &Url) -> Option<(String, String, String)> {
        let relative = url.as_str().strip_prefix(self.registry.as_str())?;
        let parts: Vec<_> = relative.split('/').collect();
        if parts.len() < 4 || !parts[0].starts_with('@') {
            return None;
        }
        Some((
            format!("{}/{}", parts[0], parts[1]),
            parts[2].to_string(),
            parts[3..].join("/"),
        ))
    }

    fn download_fresh(&self, path: &str) -> Result<Vec<u8>, Error> {
        match self.download(path) {
            Ok(bytes) => {
                self.write_cache(path, &bytes)?;
                Ok(bytes)
            }
            Err(download_error) => self.read_cache(path)?.ok_or(download_error),
        }
    }

    fn download_cached(&self, path: &str) -> Result<Vec<u8>, Error> {
        if let Some(bytes) = self.read_cache(path)? {
            return Ok(bytes);
        }
        let bytes = self.download(path)?;
        self.write_cache(path, &bytes)?;
        Ok(bytes)
    }

    fn download(&self, path: &str) -> Result<Vec<u8>, Error> {
        let url = self
            .registry
            .join(path)
            .map_err(|error| Error::new(error.to_string()))?;
        if url.scheme() != "https" && url.scheme() != "http" {
            return Err(Error::new(format!(
                "unsupported transport protocol {}",
                url.scheme()
            )));
        }
        let mut response = ureq::get(url.as_str())
            .call()
            .map_err(|error| Error::new(format!("unable to fetch {url}: {error}")))?;
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| Error::new(error.to_string()))?;
        Ok(bytes)
    }

    fn cache_path(&self, path: &str) -> Result<PathBuf, Error> {
        if path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(Error::new(format!("invalid cache path {path}")));
        }
        Ok(self.cache_dir.join("jsr").join(path))
    }

    fn read_cache(&self, path: &str) -> Result<Option<Vec<u8>>, Error> {
        match std::fs::read(self.cache_path(path)?) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Error::new(error.to_string())),
        }
    }

    fn write_cache(&self, path: &str, bytes: &[u8]) -> Result<(), Error> {
        let path = self.cache_path(path)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| Error::new(error.to_string()))?;
        }
        std::fs::write(path, bytes).map_err(|error| Error::new(error.to_string()))
    }

    fn save_lock(&self) -> Result<(), Error> {
        let Some(path) = &self.lock_path else {
            return Ok(());
        };
        let mut text = serde_json::to_string_pretty(&self.lockfile.data)
            .map_err(|error| Error::new(error.to_string()))?;
        text.push('\n');
        std::fs::write(path, text).map_err(|error| Error::new(error.to_string()))
    }
}

fn cache_dir() -> Result<PathBuf, Error> {
    let uffda = default_cache_dir().map_err(Error::new)?;
    Ok(uffda
        .parent()
        .map(|parent| parent.join("kith"))
        .unwrap_or_else(|| PathBuf::from("kith")))
}

fn rewrite_alias(specifier: &str, imports: &BTreeMap<String, String>) -> Result<String, Error> {
    let mut best: Option<(&str, &str)> = None;
    for (alias, target) in imports {
        if (specifier == alias || specifier.starts_with(&format!("{alias}/")))
            && best.is_none_or(|(current, _)| alias.len() > current.len())
        {
            best = Some((alias, target));
        }
    }
    let Some((alias, target)) = best else {
        return Err(Error::new(format!(
            "module name {specifier} is not in the import map"
        )));
    };
    if specifier == alias {
        Ok(target.to_string())
    } else {
        Ok(format!("{target}{}", &specifier[alias.len()..]))
    }
}

fn parse_jsonc(text: &str) -> Result<Value, Error> {
    serde_json::from_str(&strip_jsonc(text)).map_err(|error| Error::new(error.to_string()))
}

fn strip_jsonc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    let mut escape = false;
    while let Some(ch) = chars.next() {
        if in_string {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
            continue;
        }
        if ch == '/' && chars.peek() == Some(&'/') {
            for next in chars.by_ref() {
                if next == '\n' {
                    out.push('\n');
                    break;
                }
            }
            continue;
        }
        out.push(ch);
    }
    out
}

fn string_map(value: Option<&Value>) -> Result<BTreeMap<String, String>, Error> {
    let mut map = BTreeMap::new();
    let Some(value) = value else {
        return Ok(map);
    };
    for (key, item) in value
        .as_object()
        .ok_or_else(|| Error::new("imports must be an object"))?
    {
        map.insert(
            key.clone(),
            item.as_str()
                .ok_or_else(|| Error::new("import target must be a string"))?
                .to_string(),
        );
    }
    Ok(map)
}

fn relative_project_path(path: &str) -> Result<String, Error> {
    let path = path
        .strip_prefix("./")
        .ok_or_else(|| Error::new("project path must start with ./"))?;
    if path.is_empty() || path.split('/').any(|part| part.is_empty() || part == "..") {
        return Err(Error::new(format!("invalid package path {path}")));
    }
    Ok(path.to_string())
}
