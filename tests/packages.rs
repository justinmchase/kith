use std::fs;
use std::path::PathBuf;

fn manifest(relative: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative))
        .unwrap_or_else(|error| panic!("read {relative}: {error}"))
}

#[test]
// req:runtime-006
fn cli_package_stays_off_crates_io() {
    let cargo = manifest("Cargo.toml");
    assert!(
        cargo.contains("name = \"kith\""),
        "CLI package must be named kith"
    );
    assert!(
        cargo.contains("publish = false"),
        "CLI package must not publish to crates.io"
    );
}

#[test]
// req:runtime-006
fn runtime_package_is_publishable() {
    let cargo = manifest("crates/kith-runtime/Cargo.toml");
    assert!(
        cargo.contains("name = \"kith-runtime\""),
        "library package must be named kith-runtime"
    );
    assert!(
        cargo.contains("publish = true"),
        "kith-runtime must be publishable to crates.io"
    );
    for dep in ["uffda-heap", "uffda-runtime"] {
        let line = cargo
            .lines()
            .find(|line| line.contains(dep))
            .unwrap_or_else(|| panic!("{dep} dependency line missing"));
        assert!(
            line.contains("version = \"0.11.2\""),
            "{dep} must declare crates.io version 0.11.2 for publish: {line}"
        );
        assert!(
            line.contains("tag = \"0.11.2\""),
            "{dep} must keep Uffda release tag 0.11.2: {line}"
        );
    }
}

#[test]
// req:runtime-009
fn jsr_package_exports_the_kith_grammar() {
    let deno = manifest("deno.jsonc");
    assert!(deno.contains("\"name\": \"@justinmchase/kith\""));
    assert!(deno.contains("\".\": \"./mod.ts\""));
    assert!(deno.contains("uffda.jsonc"));
    assert!(deno.contains("src/grammar/**/*.uff"));
    assert!(deno.contains("\"bin\""));
    assert!(deno.contains("!bin/"));
    let project = manifest("uffda.jsonc");
    assert!(project.contains("\"./src/grammar/kith.lang.uff\""));
    assert!(project.contains("\"outDir\": \"./bin\""));
    let notice = manifest("mod.ts");
    assert!(notice.contains("not a JavaScript library"));
    let publish = manifest(".github/workflows/publish.yml");
    assert!(publish.contains("npx jsr publish"));
    assert!(publish.contains("id-token: write"));
    assert!(!publish.contains("JSR_TOKEN"));
    assert!(publish.contains("uffda compile"));
}
