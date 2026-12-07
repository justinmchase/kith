use kith::codec::decode;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_kith")
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().expect("run kith")
}

fn manifest(relative: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative))
        .unwrap_or_else(|error| panic!("read {relative}: {error}"))
}

#[test]
// req:runtime-008
fn req_runtime_008_cli_runs_raw_source_and_precompiled_ast() {
    let ping = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/ping.kith");
    let source = run(&["run", ping.to_str().unwrap(), "--message", r#"[s"Ping" 7]"#]);
    assert!(source.status.success(), "{}", stderr(&source));
    let source_fields = decode(std::str::from_utf8(&source.stdout).unwrap()).expect("source codec");

    let dir = std::env::temp_dir().join(format!("kith-embed-run-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let copied = dir.join("ping.kith");
    fs::copy(&ping, &copied).unwrap();
    let compiled = run(&["compile", copied.to_str().unwrap()]);
    assert!(compiled.status.success(), "{}", stderr(&compiled));
    let artifact = String::from_utf8(compiled.stdout).unwrap();
    let artifact = artifact.trim();
    assert!(artifact.ends_with(".kith.ast"), "{artifact}");

    let precompiled = run(&["run", artifact, "--message", r#"[s"Ping" 7]"#]);
    assert!(precompiled.status.success(), "{}", stderr(&precompiled));
    let artifact_fields =
        decode(std::str::from_utf8(&precompiled.stdout).unwrap()).expect("artifact codec");
    assert_eq!(source_fields, artifact_fields);
    assert_eq!(source_fields["heard"], serde_json::json!(7.0));
}

#[test]
// req:runtime-008
fn req_runtime_008_manifests_pin_uffda_and_call_embed_rust() {
    let cli = manifest("Cargo.toml");
    let runtime = manifest("crates/kith-runtime/Cargo.toml");
    let build = manifest("build.rs");
    for (name, cargo) in [("kith", &cli), ("kith-runtime", &runtime)] {
        assert!(
            !cargo.contains("embed-languages"),
            "{name} must not enable embed-languages"
        );
        assert!(
            !cargo.contains("uffda-build"),
            "{name} must embed with uffda_runtime::embed::rust, not uffda-build"
        );
        for line in cargo.lines().filter(|line| line.contains("uffda-")) {
            assert!(
                line.contains("version = \"0.11.2\""),
                "{name} Uffda dependency must name version 0.11.2: {line}"
            );
            assert!(
                line.contains("tag = \"0.11.2\""),
                "{name} Uffda dependency must name tag 0.11.2: {line}"
            );
        }
    }
    assert!(
        build.contains("uffda_runtime::embed::rust"),
        "CLI build must call uffda_runtime::embed::rust"
    );
    assert!(
        build.contains("kith_runtime::embed::rust"),
        "CLI build must exercise the Kith program embed hook"
    );
    assert!(
        !build.contains("uffda_build"),
        "CLI build must not call uffda-build"
    );
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
