use kith::codec::decode;
use serde_json::json;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_kith")
}

fn ping() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/ping.kith")
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).output().expect("run kith")
}

#[test]
// req:cli-001
fn version_prints_the_package_version() {
    let output = run(&["--version"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
// req:cli-001 req:components-006 req:scenes-002 req:runtime-004
fn parse_check_compile_and_run_ping() {
    let ping = ping();
    let ping = ping.to_str().unwrap();

    let parsed = run(&["parse", ping]);
    assert!(parsed.status.success(), "{}", stderr(&parsed));
    let stdout = String::from_utf8_lossy(&parsed.stdout);
    assert!(
        serde_json::from_str::<serde_json::Value>(&stdout).is_err(),
        "parse must print a data codec record, not JSON"
    );
    let tree = decode(&stdout).expect("parse codec");
    assert_eq!(tree["kind"], "program");
    assert!(tree.get("root").is_none());
    assert_eq!(tree["scenes"][0]["name"], "Main");

    let checked = run(&["check", ping]);
    assert!(checked.status.success(), "{}", stderr(&checked));
    assert_eq!(String::from_utf8_lossy(&checked.stdout), "ok\n");

    let dir = std::env::temp_dir().join(format!("kith-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let no_scene = dir.join("noscene.kith");
    std::fs::write(
        &no_scene,
        "export Broken;\ncomponent Broken {\n  start {}\n}\n",
    )
    .unwrap();
    let rejected_scene = run(&["check", no_scene.to_str().unwrap()]);
    assert!(
        !rejected_scene.status.success(),
        "missing exported scene must fail"
    );

    let copied = dir.join("ping.kith");
    std::fs::copy(ping, &copied).unwrap();
    let compiled = run(&["compile", copied.to_str().unwrap()]);
    assert!(compiled.status.success(), "{}", stderr(&compiled));
    let artifact = String::from_utf8(compiled.stdout).unwrap();
    let artifact = artifact.trim();
    assert!(artifact.ends_with(".kith.ast"), "{artifact}");
    assert!(PathBuf::from(artifact).exists(), "{artifact}");
    let artifact_text = std::fs::read_to_string(artifact).unwrap();
    assert!(
        serde_json::from_str::<serde_json::Value>(&artifact_text).is_err(),
        "compile artifact must be a data codec record, not JSON"
    );

    let ran = run(&["run", ping, "--message", r#"[s"Ping" 7]"#]);
    // req:runtime-004 — process stdout is the run-result record, not a stream write.
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stdout = String::from_utf8_lossy(&ran.stdout);
    assert!(
        serde_json::from_str::<serde_json::Value>(&stdout).is_err(),
        "run must print a data codec record, not JSON"
    );
    let fields = decode(&stdout).expect("run codec");
    assert_eq!(fields["heard"], json!(7.0));
}

#[test]
// req:runtime-004
fn run_stream_writes_go_to_stderr_not_stdout() {
    let dir = std::env::temp_dir().join(format!("kith-cli-write-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("write.kith");
    std::fs::write(
        &path,
        r#"
export Box;
export Main;
component Box {
  field heard: number = 0;
  start {
    on down "Ping" n:number {
      heard -> n;
      (writeLine stdout "hi");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .unwrap();
    let ran = run(&["run", path.to_str().unwrap(), "--message", r#"["Ping",7]"#]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    let fields = decode(&String::from_utf8_lossy(&ran.stdout)).expect("run codec");
    assert_eq!(fields["heard"], json!(7.0));
    let written = decode(&stderr(&ran)).expect("stream write codec");
    assert_eq!(written, json!("hi"));
}

#[test]
// req:grammar-002
fn parse_does_not_resolve_imports_but_check_does() {
    let uses = fixture("uses_child.kith");
    let uses = uses.to_str().unwrap();
    let parsed = run(&["parse", uses]);
    assert!(parsed.status.success(), "{}", stderr(&parsed));
    let tree = decode(&String::from_utf8_lossy(&parsed.stdout)).expect("parse codec");
    assert_eq!(tree["imports"][0]["moduleUrl"], "./child.kith");
    assert!(tree["components"]
        .as_array()
        .into_iter()
        .flatten()
        .all(|component| component["name"] != "Child"));

    let checked = run(&["check", uses]);
    assert!(checked.status.success(), "{}", stderr(&checked));

    let ran = run(&["run", uses, "--message", r#"["Ping",7]"#]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    let fields = decode(&String::from_utf8_lossy(&ran.stdout)).expect("run codec");
    assert_eq!(fields["heard"], json!(7.0));
}

#[test]
// req:runtime-002 req:runtime-003
fn check_http_health() {
    let http = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/health.kith");
    let checked = run(&["check", http.to_str().unwrap()]);
    assert!(checked.status.success(), "{}", stderr(&checked));
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
// req:testing-001 req:cli-001
fn test_discovers_and_runs_a_parameter_free_test_scene() {
    let dir = std::env::temp_dir().join(format!("kith-cli-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("suite.kith");
    std::fs::write(
        &path,
        r#"
import "kith:test" Test;

export Main;
export Passes;
export Box;

component Box {
  start {
    on init {
      complete { ok: true };
    }
  }
}

[Test]
export scene Passes {
  Box()
}

export scene Main {
  Box()
}
"#,
    )
    .unwrap();
    let output = run(&["test", path.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ok Passes"), "{stdout}");
    assert!(
        stdout.trim_end().ends_with("\nok") || stdout.trim_end().ends_with("ok"),
        "{stdout}"
    );
}

#[test]
// req:testing-001
fn test_category_filters_or_and_complete_without_payload_passes() {
    let dir = std::env::temp_dir().join(format!("kith-cli-cat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("suite.kith");
    std::fs::write(
        &path,
        r#"
import "kith:test" Test Category;

export Main;
export UnitCase;
export IntegrationCase;
export Box;

component Box {
  start {
    on init {
      complete;
    }
  }
}

[Test]
[Category @Unit]
export scene UnitCase {
  Box()
}

[Test]
[Category @Integration]
export scene IntegrationCase {
  Box()
}

export scene Main {
  Box()
}
"#,
    )
    .unwrap();
    let unit = run(&["test", path.to_str().unwrap(), "--category", "@Unit"]);
    assert!(unit.status.success(), "{}", stderr(&unit));
    let stdout = String::from_utf8_lossy(&unit.stdout);
    assert!(stdout.contains("ok UnitCase"), "{stdout}");
    assert!(!stdout.contains("IntegrationCase"), "{stdout}");

    let either = run(&[
        "test",
        path.to_str().unwrap(),
        "--category",
        "Unit",
        "--category",
        "Integration",
    ]);
    assert!(either.status.success(), "{}", stderr(&either));
    let stdout = String::from_utf8_lossy(&either.stdout);
    assert!(stdout.contains("ok UnitCase"), "{stdout}");
    assert!(stdout.contains("ok IntegrationCase"), "{stdout}");
}

#[test]
// req:testing-004
fn test_runs_fixture_use_scenes() {
    let dir = std::env::temp_dir().join(format!("kith-cli-fix-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("suite.kith");
    std::fs::write(
        &path,
        r#"
import "kith:test" Test Fixture Scope Use;

export Main;
export PingDouble;
export DriveGo;
export One;
export Two;

[Fixture]
[Scope @Module]
component PingDouble {
  field hits: number = 0;
  start {
    on down @Hit {
      hits -> (add hits 1);
      send up @Hit hits;
    }
  }
}

[Fixture]
[Scope @Space]
component DriveGo {
  field seen: number = 0;
  sut: Box;
  start {
    on init {
      send to sut @Hit;
    }
    on up @Hit n:number {
      seen -> n;
      complete { ok: true, hits: n };
    }
  }
}

component Box {
  ping: PingDouble;
  start {
    on down @Hit {
      send to ping @Hit;
    }
    on up @Hit n:number {
      send up @Hit n;
    }
  }
}

[Test]
[Use DriveGo PingDouble]
export scene One(go: DriveGo, ping: PingDouble) {
  go {
    sut = Box() {
      ping = ping;
    }
  }
}

[Test]
[Use DriveGo PingDouble]
export scene Two(go: DriveGo, ping: PingDouble) {
  go {
    sut = Box() {
      ping = ping;
    }
  }
}

export scene Main {
  Box() {
    ping = PingDouble();
  }
}
"#,
    )
    .unwrap();
    let output = run(&["test", path.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("ok One"), "{stdout}");
    assert!(stdout.contains("ok Two"), "{stdout}");
    assert!(!stdout.contains("pending"), "{stdout}");
}
