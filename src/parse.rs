use crate::ast::{Component, Contract, Decorator, Program, Scene};
use crate::error::Error;
use crate::json_util::from_uffda_value;
use serde_json::Value as Json;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use uffda_runtime::module::CompiledModuleGraph;
use uffda_runtime::pattern::MatchKind;
use uffda_runtime::resolver::packages::{JsrPackages, Lockfile};
use uffda_runtime::resolver::Resolver;
use uffda_runtime::runtime::{InputMode, Runtime};
use url::Url;

include!(concat!(env!("OUT_DIR"), "/languages.rs"));

#[derive(Clone)]
struct Language {
    graph: Rc<CompiledModuleGraph>,
    entry: Url,
}

thread_local! {
    static LANGUAGE: RefCell<Option<Result<Language, String>>> = const { RefCell::new(None) };
}

fn language() -> Result<Language, Error> {
    LANGUAGE.with(|slot| {
        if slot.borrow().is_none() {
            *slot.borrow_mut() = Some(load_language());
        }
        match slot.borrow().as_ref() {
            Some(Ok(language)) => Ok(language.clone()),
            Some(Err(error)) => Err(Error::new(error.clone())),
            None => Err(Error::new("Kith language failed to load")),
        }
    })
}

fn load_language() -> Result<Language, String> {
    let mut resolver = Resolver::from_cwd().map_err(|error| error.to_string())?;
    let root = Url::parse("file:///kith/builtin/").map_err(|error| error.to_string())?;
    let declarations = native_declarations();
    if declarations.is_empty() {
        return Err("embedded Kith grammar is missing".into());
    }
    let path = declarations
        .iter()
        .map(|(path, _)| *path)
        .find(|path| path.ends_with("kith.lang.uff"))
        .ok_or_else(|| "embedded Kith language module is missing".to_string())?;
    for (module_path, declaration) in declarations {
        let url = root.join(module_path).map_err(|error| error.to_string())?;
        resolver.insert_declaration(url, declaration);
    }
    let lockfile = lockfile();
    let packages = JsrPackages::standard(lockfile).map_err(|error| error.to_string())?;
    resolver.set_packages(packages);
    let mut imports = BTreeMap::new();
    imports.insert(
        "@justinmchase/uffda".into(),
        "jsr:@justinmchase/uffda@^0.11.0".into(),
    );
    resolver
        .set_import_map(imports)
        .map_err(|error| error.to_string())?;
    let entry = root.join(path).map_err(|error| error.to_string())?;
    let graph = resolver
        .load_graph(&entry)
        .map_err(|error| error.to_string())?;
    let graph = Rc::new(CompiledModuleGraph::compile(graph).map_err(|error| error.to_string())?);
    Ok(Language { graph, entry })
}

fn lockfile() -> Lockfile {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("uffda.lock");
    Lockfile::load(manifest).unwrap_or_else(|_| Lockfile::memory())
}

pub fn parse_source(source: &str) -> Result<Program, Error> {
    let language = language()?;
    let mut runtime = Runtime::with_mode(
        Rc::clone(&language.graph),
        &language.entry,
        Some("KithLang"),
        serde_json::json!(source),
        InputMode::Scalar,
    )
    .map_err(|error| Error::new(error.to_string()))?;
    runtime
        .run()
        .map_err(|error| Error::new(error.to_string()))?;
    let failed = runtime.read(|execution| {
        let Some(matched) = execution.result() else {
            return Some("Kith parse produced no result".to_string());
        };
        if matched.kind == MatchKind::Ok {
            None
        } else {
            let diagnostics = execution.diagnostics();
            Some(if diagnostics.is_empty() {
                "Kith source did not match the grammar".to_string()
            } else {
                diagnostics
                    .into_iter()
                    .map(|diagnostic| diagnostic.message)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
        }
    });
    if let Some(message) = failed {
        return Err(Error::new(message));
    }
    if let Ok(Some(serialized)) = runtime.serialize_result() {
        let tree: Json =
            serde_json::from_str(&serialized).map_err(|error| Error::new(error.to_string()))?;
        return serde_json::from_value(tree).map_err(|error| Error::new(error.to_string()));
    }
    let tree = runtime.read(|execution| {
        let matched = execution
            .result()
            .ok_or_else(|| Error::new("Kith parse produced no result"))?;
        from_uffda_value(matched.value)
    })?;
    serde_json::from_value(tree).map_err(|error| Error::new(error.to_string()))
}

pub fn parse_file(path: &Path) -> Result<Program, Error> {
    let source = std::fs::read_to_string(path).map_err(|error| Error::new(error.to_string()))?;
    parse_source(&source)
}

pub fn load_program(path: &Path) -> Result<Program, Error> {
    if looks_like_artifact(path) {
        load_artifact(path)
    } else {
        resolve_program(path)
    }
}

pub fn resolve_program(path: &Path) -> Result<Program, Error> {
    let project = crate::packages::Project::discover(path)?;
    let mut ctx = ResolveCtx {
        packages: crate::packages::Packages::open(project.as_ref())?,
        project,
        visited: HashSet::new(),
    };
    load_file(path, &mut ctx)
}

struct ResolveCtx {
    project: Option<crate::packages::Project>,
    packages: crate::packages::Packages,
    visited: HashSet<String>,
}

enum ModuleOrigin {
    File(PathBuf),
    Package(Url),
}

fn load_file(path: &Path, ctx: &mut ResolveCtx) -> Result<Program, Error> {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let key = format!("file:{}", canonical.display());
    if !ctx.visited.insert(key) {
        return Err(Error::new(format!("import cycle at {}", path.display())));
    }
    let program = parse_file(path)?;
    resolve_imports(program, ModuleOrigin::File(path.to_path_buf()), ctx)
}

fn load_fetched(
    module: crate::packages::FetchedModule,
    ctx: &mut ResolveCtx,
) -> Result<Program, Error> {
    let key = module.url.as_str().to_string();
    if !ctx.visited.insert(key) {
        return Err(Error::new(format!("import cycle at {}", module.url)));
    }
    let program = parse_source(&module.source)?;
    resolve_imports(program, ModuleOrigin::Package(module.url), ctx)
}

fn resolve_imports(
    mut program: Program,
    origin: ModuleOrigin,
    ctx: &mut ResolveCtx,
) -> Result<Program, Error> {
    let imports = program.imports.clone();
    let from_package = matches!(origin, ModuleOrigin::Package(_));
    for import in imports {
        if crate::builtin::classify(&import.module_url)? {
            crate::builtin::bind(&mut program, &import.module_url, &import.names)?;
            continue;
        }
        let specifier = crate::packages::Packages::rewrite_alias(
            &import.module_url,
            ctx.project.as_ref(),
            from_package,
        )?;
        let dep = if specifier.starts_with("jsr:") {
            let fetched = ctx.packages.load_export(&specifier)?;
            load_fetched(fetched, ctx)?
        } else if specifier.starts_with('.') {
            match &origin {
                ModuleOrigin::File(path) => {
                    let target = path
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .join(&specifier);
                    load_file(&target, ctx)?
                }
                ModuleOrigin::Package(url) => {
                    let fetched = ctx.packages.load_relative(url, &specifier)?;
                    load_fetched(fetched, ctx)?
                }
            }
        } else {
            return Err(Error::new(format!(
                "unsupported import specifier {}",
                import.module_url
            )));
        };
        bind_exports(&mut program, &dep, &import.names, &import.module_url)?;
    }
    Ok(program)
}

fn bind_exports(
    program: &mut Program,
    dep: &Program,
    names: &[String],
    module_url: &str,
) -> Result<(), Error> {
    let exported: HashSet<String> = dep.exported_names().map(str::to_string).collect();
    for name in names {
        if !exported.contains(name) {
            return Err(Error::new(format!(
                "{name} is not exported by {module_url}"
            )));
        }
        let had_component = program.component(name).is_some();
        let had_binding = had_component
            || program.contract(name).is_some()
            || program.decorator(name).is_some()
            || program.scene(name).is_some()
            || program.functions.iter().any(|item| item == name)
            || program.rules.iter().any(|item| item == name);
        if let Some(component) = dep.component(name).cloned() {
            merge_component(program, component);
            if !had_component && dep.host_kinds.iter().any(|kind| kind == name) {
                crate::builtin::reexport(program, name, &[], &[], true);
            }
        } else if let Some(contract) = dep.contract(name).cloned() {
            merge_contract(program, contract);
        } else if let Some(decorator) = dep.decorator(name).cloned() {
            merge_decorator(program, decorator);
        } else if let Some(scene) = dep.scene(name).cloned() {
            merge_scene(program, scene);
        } else if !had_binding
            && (dep.functions.iter().any(|item| item == name)
                || dep.rules.iter().any(|item| item == name))
        {
            crate::builtin::reexport(program, name, &dep.functions, &dep.rules, false);
        } else if had_binding {
            continue;
        } else {
            return Err(Error::new(format!(
                "{name} is exported by {module_url} but is not a component, contract, decorator, or scene"
            )));
        }
    }
    Ok(())
}

fn merge_component(program: &mut Program, component: Component) {
    if program.component(&component.name).is_none() {
        program.components.push(component);
    }
}

fn merge_contract(program: &mut Program, contract: Contract) {
    if program.contract(&contract.name).is_none() {
        program.contracts.push(contract);
    }
}

fn merge_decorator(program: &mut Program, decorator: Decorator) {
    if program.decorator(&decorator.name).is_none() {
        program.decorators.push(decorator);
    }
}

fn merge_scene(program: &mut Program, scene: Scene) {
    if program.scene(&scene.name).is_none() {
        program.scenes.push(scene);
    }
}

pub fn looks_like_artifact(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension == "ast")
        || path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".kith.ast"))
}

pub fn load_artifact(path: &Path) -> Result<Program, Error> {
    let text = std::fs::read_to_string(path).map_err(|error| Error::new(error.to_string()))?;
    crate::artifact::program_from_artifact(&text)
}

pub fn artifact_document(program: &Program) -> Json {
    serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "program": program,
    })
}
