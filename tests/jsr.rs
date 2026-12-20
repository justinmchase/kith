use kith::parse::{parse_file, resolve_program};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use uffda_runtime::resolver::packages::sha256;
use url::Url;

static REGISTRY_LOCK: Mutex<()> = Mutex::new(());

fn scratch() -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kith-jsr-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Registry {
    _url: Url,
    _guard: MutexGuard<'static, ()>,
}

impl Drop for Registry {
    fn drop(&mut self) {
        std::env::remove_var("KITH_JSR_REGISTRY");
    }
}

fn serve(files: BTreeMap<String, Vec<u8>>) -> Registry {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 2048];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..n]);
            let path = request
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let key = path.trim_start_matches('/');
            if let Some(body) = files.get(key) {
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(body);
            } else {
                let _ = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
        }
    });
    let url = Url::parse(&format!("http://{addr}/")).unwrap();
    let guard = REGISTRY_LOCK
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    std::env::set_var("KITH_JSR_REGISTRY", url.as_str());
    Registry {
        _url: url,
        _guard: guard,
    }
}

fn manifest_entry(bytes: &[u8]) -> serde_json::Value {
    serde_json::json!({ "checksum": format!("sha256-{}", sha256(bytes)) })
}

fn publish_lib() -> (Registry, String) {
    static N: AtomicU64 = AtomicU64::new(0);
    let package = format!("@acme/kit{}", N.fetch_add(1, Ordering::Relaxed));
    let child = b"export Child;\ncomponent Child {\n  start {}\n}\n".to_vec();
    let root = b"import \"./child.kith\" Child;\nexport Kit Child;\ncomponent Kit {\n  child: Child;\n  start {}\n}\n".to_vec();
    let project = br#"{
  "exports": { ".": "./mod.kith" }
}
"#
    .to_vec();
    let mut files = BTreeMap::new();
    files.insert(format!("{package}/1.2.0/mod.kith"), root.clone());
    files.insert(format!("{package}/1.2.0/child.kith"), child.clone());
    files.insert(format!("{package}/1.2.0/kith.jsonc"), project.clone());
    let meta = serde_json::json!({
        "manifest": {
            "/mod.kith": manifest_entry(&root),
            "/child.kith": manifest_entry(&child),
            "/kith.jsonc": manifest_entry(&project),
        }
    });
    files.insert(
        format!("{package}/1.2.0_meta.json"),
        serde_json::to_vec(&meta).unwrap(),
    );
    files.insert(
        format!("{package}/meta.json"),
        serde_json::to_vec(&serde_json::json!({
            "versions": { "1.2.0": {} }
        }))
        .unwrap(),
    );
    let registry = serve(files);
    (registry, package)
}

#[test]
// req:scenes-004
fn jsr_import_loads_package_export_and_relative_child() {
    let (_registry, package) = publish_lib();
    let dir = scratch();
    std::fs::write(
        dir.join("main.kith"),
        format!(
            r#"
import "jsr:{package}@^1.2.0" Kit Child;
export scene Main {{ Kit() {{ child = Child(); }} }}
"#
        ),
    )
    .unwrap();
    let parsed = parse_file(&dir.join("main.kith")).expect("parse");
    assert!(parsed.component("Kit").is_none());
    let program = resolve_program(&dir.join("main.kith")).expect("jsr import");
    assert!(program.component("Kit").is_some());
    assert!(program.component("Child").is_some());
}

#[test]
// req:scenes-004
fn import_map_rewrites_module_name_to_jsr() {
    let (_registry, package) = publish_lib();
    let dir = scratch();
    std::fs::write(
        dir.join("kith.jsonc"),
        format!(r#"{{ "imports": {{ "{package}": "jsr:{package}@^1.2.0" }} }}"#),
    )
    .unwrap();
    std::fs::write(
        dir.join("main.kith"),
        format!(
            r#"
import "{package}" Kit Child;
export scene Main {{ Kit() {{ child = Child(); }} }}
"#
        ),
    )
    .unwrap();
    let program = resolve_program(&dir.join("main.kith")).expect("mapped import");
    assert!(program.component("Kit").is_some());
    assert!(dir.join("kith.lock").is_file());
}

#[test]
// req:scenes-004
fn missing_kith_export_fails() {
    let (_registry, package) = publish_lib();
    let dir = scratch();
    std::fs::write(
        dir.join("main.kith"),
        format!(
            r#"
import "jsr:{package}@^1.2.0/missing" Kit;
export scene Main {{ Kit() {{}} }}
"#
        ),
    )
    .unwrap();
    let err = resolve_program(&dir.join("main.kith")).expect_err("missing export");
    assert!(err.message.contains("does not export"));
}
