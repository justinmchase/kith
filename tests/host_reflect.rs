use kith::ast::{ping_program, Statement};
use kith::interpreter::World;
use kith::reflect::{reflect_instance, reflect_kind, reflect_program, reflect_tree};
use kith::Program;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn parse_program(source: &str) -> Program {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kith-reflect-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("scratch");
    let path = dir.join("main.kith");
    std::fs::write(&path, source).expect("write");
    kith::parse::resolve_program(&path).expect("parse")
}

fn ping_source() -> Program {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/ping.kith");
    kith::parse::resolve_program(&path).expect("parse ping")
}

fn field_value<'a>(
    instance: &'a kith::reflect::InstanceReflection,
    name: &str,
) -> Option<&'a serde_json::Value> {
    instance
        .fields
        .iter()
        .find(|field| field.name == name)
        .map(|field| &field.value)
}

#[test]
// req:reflection-011
fn live_instance_reflects_kind_state_fields_ports_and_metadata() {
    let mut world = World::start(ping_program()).expect("start");
    let root = world.root_id();
    let child = world.child(root, "child").expect("child port");

    let ping = reflect_instance(&world, root).expect("root");
    assert_eq!(ping.kind, "Ping");
    assert_eq!(ping.state, "Idle");
    assert_eq!(field_value(&ping, "heard"), Some(&json!(0.0)));
    let port = ping
        .ports
        .iter()
        .find(|port| port.name == "child")
        .expect("port child");
    assert_eq!(port.component, "Child");
    assert_eq!(port.child, Some(child));

    let reflected_child = reflect_instance(&world, child).expect("child");
    assert_eq!(reflected_child.kind, "Child");
    assert_eq!(reflected_child.parent, Some(root));

    world
        .inject_document(kith::doc::array([
            kith::doc::symbol("Ping"),
            kith::doc::number(7.0),
        ]))
        .unwrap();
    world.run_until_idle().unwrap();
    let after = world.reflect_instance(root).expect("root after ping");
    assert_eq!(field_value(&after, "heard"), Some(&json!(7.0)));

    assert!(reflect_instance(&world, kith::ActorId(999)).is_none());

    let decorated = parse_program(
        r#"
export Box;
export Main;
decorator Logged = { kind: "logged" };
[Logged]
component Box {
  start {
    on any {}
  }
}
export scene Main { Box(); }
"#,
    );
    let world = World::start(decorated).expect("decorated start");
    let box_instance = world.reflect_instance(world.root_id()).expect("Box");
    assert_eq!(
        box_instance.metadata.get("Logged"),
        Some(&json!({ "kind": "logged" }))
    );
}

#[test]
// req:reflection-012
fn kind_reflection_reports_ports_fields_states_and_metadata() {
    let prepared = World::prepare(ping_source()).expect("prepare");
    let ping = reflect_kind(&prepared, "Ping").expect("Ping");
    assert_eq!(ping.name, "Ping");
    assert!(ping.fields.iter().any(|field| field.name == "heard"));
    let port = ping
        .ports
        .iter()
        .find(|port| port.name == "child")
        .expect("port");
    assert_eq!(port.component, "Child");
    assert!(ping.states.iter().any(|state| state.start));
    assert!(ping.states.iter().any(|state| !state.handlers.is_empty()));

    let decorated = World::prepare(parse_program(
        r#"
export Box;
export Main;
decorator Logged = { kind: "logged" };
decorator Tag<name: string> = { kind: "tag", name: name };
[Logged]
[Tag "net"]
component Box {
  start {
    on any {}
  }
}
export scene Main { Box(); }
"#,
    ))
    .expect("prepare decorated");
    let box_kind = reflect_kind(&decorated, "Box").expect("Box");
    assert_eq!(
        box_kind.metadata.get("Logged"),
        Some(&json!({ "kind": "logged" }))
    );
    assert_eq!(
        box_kind.metadata.get("Tag"),
        Some(&json!({ "kind": "tag", "name": "net" }))
    );

    let program = reflect_program(&prepared);
    assert!(program.components.iter().any(|kind| kind.name == "Ping"));
    assert!(program.components.iter().any(|kind| kind.name == "Child"));
    assert!(reflect_kind(&prepared, "Missing").is_none());
}

#[test]
// req:reflection-013
fn reflection_does_not_change_a_run() {
    let world = World::start(ping_program()).expect("start");
    let root = world.root_id();
    let before_heard = world.field(root, "heard").cloned();
    let before_state = world.state(root).map(str::to_string);
    let before_prints = world.prints().to_vec();
    let before_completed = world.completed(root);

    let first = world.reflect_tree().expect("tree");
    let _ = world.reflect_program();
    let _ = world.reflect_kind("Ping");
    let _ = world.reflect_instance(world.child(root, "child").expect("child"));
    let second = world.reflect_tree().expect("tree again");

    assert_eq!(first, second);
    assert_eq!(world.field(root, "heard").cloned(), before_heard);
    assert_eq!(world.state(root).map(str::to_string), before_state);
    assert_eq!(world.prints(), before_prints.as_slice());
    assert_eq!(world.completed(root), before_completed);

    let reflect_import = parse_program_result(
        r#"
import "kith:reflect" reflect;
component Box { start { on any {} } }
export scene Main { Box(); }
"#,
    );
    assert!(
        reflect_import.is_err(),
        "kith:reflect must not be a built-in module"
    );
}

fn parse_program_result(source: &str) -> Result<Program, kith::Error> {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kith-reflect-err-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("scratch");
    let path = dir.join("main.kith");
    std::fs::write(&path, source).expect("write");
    kith::parse::resolve_program(&path)
}

#[test]
// req:reflection-014
fn child_tree_includes_port_and_unnamed_children() {
    let program = parse_program(
        r#"
component Child {
  start { on any {} }
}
component Other {
  start { on any {} }
}
component Parent {
  child: Child;
  start { on any {} }
}
export scene Main {
  Parent() {
    child = Child();
    Other();
  }
}
"#,
    );
    let world = World::start(program).expect("start");
    let root = world.reflect_tree().expect("tree");
    assert_eq!(root.kind, "Parent");
    assert_eq!(root.children.len(), 2);

    let port_child = root
        .children
        .iter()
        .find(|child| child.port.as_deref() == Some("child"))
        .expect("port child");
    assert_eq!(port_child.kind, "Child");

    let unnamed = root
        .children
        .iter()
        .find(|child| child.port.is_none())
        .expect("unnamed child");
    assert_eq!(unnamed.kind, "Other");

    let tree = reflect_tree(&world).expect("nested");
    let kinds: Vec<_> = tree
        .children
        .iter()
        .map(|child| child.kind.as_str())
        .collect();
    assert!(kinds.contains(&"Child"));
    assert!(kinds.contains(&"Other"));
}

#[test]
// req:reflection-015
fn kind_reflection_keeps_expression_and_pattern_ast() {
    let prepared = World::prepare(ping_program()).expect("prepare");
    let ping = reflect_kind(&prepared, "Ping").expect("Ping");
    let heard = ping
        .fields
        .iter()
        .find(|field| field.name == "heard")
        .expect("heard");
    assert_eq!(heard.init, Some(json!({"kind": "number", "value": 0})));

    let start = ping.states.iter().find(|state| state.start).expect("start");
    let send = start
        .handlers
        .iter()
        .find(|handler| {
            handler
                .body
                .iter()
                .any(|statement| matches!(statement, Statement::SendTo { .. }))
        })
        .expect("send handler");
    assert_eq!(
        send.pattern.get("kind").and_then(|kind| kind.as_str()),
        Some("then")
    );
    match &send.body[0] {
        Statement::SendTo { port, message, .. } => {
            assert_eq!(port, "child");
            assert!(message.get("kind").is_some(), "{message}");
        }
        other => panic!("expected sendTo, got {other:?}"),
    }

    let parsed = World::prepare(ping_source()).expect("parsed ping");
    let parsed_ping = reflect_kind(&parsed, "Ping").expect("Ping");
    let parsed_heard = parsed_ping
        .fields
        .iter()
        .find(|field| field.name == "heard")
        .expect("heard");
    let init = parsed_heard.init.as_ref().expect("init AST");
    assert_eq!(
        init.get("kind").and_then(|kind| kind.as_str()),
        Some("number")
    );

    let scoped = World::start(parse_program(
        r#"
component Box {
  field total: number = 0;
  field note: number? = null {
    in Open write
  }
  start Idle {
    on down @Go { goto Open; }
  }
  state Open {}
}
export scene Main { Box(); }
"#,
    ))
    .expect("scoped start");
    let idle = scoped.reflect_tree().expect("idle");
    assert!(idle.fields.iter().any(|field| field.name == "total"));
    assert!(idle.fields.iter().all(|field| field.name != "note"));
    let kind = scoped.reflect_kind("Box").expect("Box kind");
    assert!(kind.fields.iter().any(|field| field.name == "note"));
}
