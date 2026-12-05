use kith::doc;
use kith::parse::{parse_source, resolve_program};
use kith::World;
use serde_json::json;
use std::path::PathBuf;

const PING: &str = include_str!("../examples/ping.kith");

#[test]
// req:grammar-001 req:components-012 req:components-017
fn ping_source_parses_to_the_component_tree() {
    let program = parse_source(PING).expect("parse ping.kith");
    assert_eq!(program.kind, "program");
    let names: Vec<_> = program.exported_names().collect();
    assert!(names.contains(&"Child"));
    assert!(names.contains(&"Ping"));
    assert!(names.contains(&"Main"));
    let component_names: Vec<_> = program
        .components
        .iter()
        .map(|component| component.name.as_str())
        .collect();
    assert!(component_names.contains(&"Child"));
    assert!(component_names.contains(&"Ping"));
    let child = program.component("Child").expect("Child");
    assert_eq!(child.states[0].handlers[0].route, ["down"]);
    assert_eq!(child.states[0].handlers[0].pattern["kind"], "then");
    let prefixes = child.states[0].handlers[0].pattern["patterns"]
        .as_array()
        .expect("then");
    assert_eq!(prefixes.len(), 2);
    assert_eq!(prefixes[0]["kind"], "symbol");
    assert_eq!(prefixes[0]["name"], "Ping");
    let ping = program.component("Ping").expect("Ping");
    assert_eq!(ping.states[0].handlers[0].route, ["down"]);
    assert_eq!(ping.states[0].handlers[1].route, ["up"]);
    assert!(ping.fields.iter().any(|field| field.name == "heard"));
    assert!(ping
        .ports
        .iter()
        .any(|port| port.name == "child" && port.component == "Child"));
    let scene = program.scene("Main").expect("Main");
    assert_eq!(scene.root.component, "Ping");
    assert!(scene.root.key.is_none());
    assert!(scene
        .root
        .children
        .iter()
        .any(|child| child.key.as_deref() == Some("child") && child.component == "Child"));

    let mut world = World::start(program).expect("interpreter accepts parsed tree");
    world
        .inject_document(doc::array([doc::symbol("Ping"), doc::number(7.0)]))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(7.0)));
}

#[test]
// req:grammar-001 req:components-003
fn mixed_unnamed_child_and_send_down_kind_parse() {
    let source = r#"
export Child;
export Other;
export Parent;
export Main;

component Child {
  start {
    on any {
      complete { kind: "X" };
    }
  }
}

component Other {
  start {
    on (any) {
      complete { kind: "X" };
    }
  }
}

component Parent {
  child: Child;

  start {
    on { kind: "To" } {
      send to child { kind: "X" };
    }
    on { kind: "Down" } {
      send down { kind: "X" };
    }
    on { kind: "Later" } {
      send after 1 down { kind: "X" };
    }
  }
}

export scene Main {
  Parent() {
    child = Child();
    Other();
  }
}
"#;
    let program = parse_source(source).expect("parse mixed");
    let parent = program.component("Parent").expect("Parent");
    match &parent.states[0].handlers[0].body[0] {
        kith::ast::Statement::SendTo { port, .. } => assert_eq!(port, "child"),
        other => panic!("expected sendTo, got {other:?}"),
    }
    match &parent.states[0].handlers[1].body[0] {
        kith::ast::Statement::SendDown {
            component, after, ..
        } => {
            assert_eq!(component, &None);
            assert!(after.is_none());
        }
        other => panic!("expected sendDown, got {other:?}"),
    }
    match &parent.states[0].handlers[2].body[0] {
        kith::ast::Statement::SendDown {
            component, after, ..
        } => {
            assert_eq!(component, &None);
            assert!(after.is_some());
        }
        other => panic!("expected delayed sendDown, got {other:?}"),
    }
    let selected = parse_source(
        r#"
export Parent;
component Parent {
  start {
    on any {
      send down Child { kind: "X" };
    }
  }
}
"#,
    )
    .expect("selector still parses so check can reject it");
    match &selected.component("Parent").unwrap().states[0].handlers[0].body[0] {
        kith::ast::Statement::SendDown { component, .. } => {
            assert_eq!(component.as_deref(), Some("Child"));
        }
        other => panic!("expected named sendDown, got {other:?}"),
    }
    let children = &program.scene("Main").expect("Main").root.children;
    assert_eq!(children[0].key.as_deref(), Some("child"));
    assert_eq!(children[1].key, None);
}

#[test]
// req:grammar-002
fn import_list_parses_and_relative_files_resolve() {
    let source = include_str!("fixtures/uses_child.kith");
    let parsed = parse_source(source).expect("parse uses_child");
    assert_eq!(parsed.imports.len(), 1);
    assert_eq!(parsed.imports[0].module_url, "./child.kith");
    assert_eq!(parsed.imports[0].names, vec!["Child"]);
    assert!(parsed.component("Child").is_none());

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/uses_child.kith");
    let program = resolve_program(&path).expect("resolve import");
    assert!(program.component("Child").is_some());
    let mut world = World::start(program).expect("start imported child");
    world.inject(json!(["Ping", 7])).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(7.0)));

    let dir = std::env::temp_dir().join(format!("kith-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("child.kith"),
        "export Other;\ncomponent Other {\n  start {}\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.kith"),
        "import \"./child.kith\" Child;\nexport Main;\ncomponent Box {\n  start {}\n}\nexport scene Main {\n  Box()\n}\n",
    )
    .unwrap();
    let err = resolve_program(&dir.join("main.kith")).expect_err("missing export");
    assert!(err.message.contains("not exported"));
}

#[test]
// req:grammar-001 req:components-008 req:components-009 req:components-010 req:components-011 req:dispatch-003 req:runtime-001
fn carrier_and_summarize_parse() {
    let program = parse_source(
        r#"
export ValidateOrder;
export MockShip;
export Carrier;
export Summarize;
export Main;
component ValidateOrder {
  start {
    on { kind: "Order" id: any } {
      complete { kind: "Accepted" };
    }
    else {
      complete { kind: "Rejected" };
    }
  }
}
component MockShip {
  start {
    on down { kind: "Dispatch" item: any index: number } {
      (writeLine stdout { kind: "InTransit", item: item, index: index });
      send after (rand 1 3) up { kind: "Delivered" };
    }
  }
}
component Carrier {
  field item: string = "";
  field index: number = 0;
  ship: MockShip;
  start Waiting {
    on down { kind: "Item" item: any index: number } {
      item -> item;
      index -> index;
      send to ship { kind: "Dispatch" item index };
      goto Shipping;
    }
  }
  state Shipping {
    on up { kind: "Delivered" } {
      complete { kind: "Shipped" item index };
    }
  }
}
component Summarize {
  field orderId: any;
  field total: number = 0;
  start {
    on item: any {
      total -> (add total 1);
    }
    else complete { kind: "Summarize" orderId total };
  }
}
export scene Main {
  Carrier() {
    ship = MockShip();
  }
}
"#,
    )
    .expect("parse components");
    let summarize = program.component("Summarize").expect("Summarize");
    assert!(summarize.fields.iter().any(|field| field.name == "total"));
    assert!(summarize.fields.iter().any(|field| field.name == "orderId"));
    assert_eq!(summarize.states[0].name, "Start");
    assert!(!summarize.states[0].named);
    let fold = &summarize.states[0].handlers[0];
    assert_eq!(fold.pattern["kind"], "variable");
    assert_eq!(fold.pattern["name"], "item");
    assert_eq!(fold.route, ["up", "down", "self"]);
    assert!(fold.item.is_none());
    let done = summarize.states[0].handlers.last().expect("else");
    assert_eq!(done.pattern["kind"], "any");
    assert_eq!(done.route, ["up", "down", "self"]);
    assert!(matches!(
        done.body.last(),
        Some(kith::ast::Statement::Complete {
            message: Some(message)
        }) if message["kind"] == "object"
    ));
    let validate = program.component("ValidateOrder").expect("ValidateOrder");
    let last = validate.states[0].handlers.last().expect("else");
    assert_eq!(last.pattern["kind"], "any");
    let carrier = program.component("Carrier").expect("Carrier");
    assert!(carrier
        .ports
        .iter()
        .any(|port| port.name == "ship" && port.component == "MockShip"));
    assert!(carrier.states.iter().any(|state| state.name == "Shipping"));
    assert!(matches!(
        carrier.states[0].handlers[0].body.last(),
        Some(kith::ast::Statement::Goto { state }) if state == "Shipping"
    ));
    let mock = program.component("MockShip").expect("MockShip");
    assert_eq!(mock.states[0].handlers[0].route, ["down"]);
    assert!(matches!(
        &mock.states[0].handlers[0].body.last(),
        Some(kith::ast::Statement::SendUp { after: Some(delay), .. })
            if delay["kind"] == "invocation"
                && delay["expression"]["name"] == "rand"
    ));
    assert_eq!(carrier.states[0].handlers[0].route, ["down"]);
    let shipping = carrier
        .states
        .iter()
        .find(|state| state.name == "Shipping")
        .expect("Shipping");
    assert_eq!(shipping.handlers[0].route, ["up"]);
    let scene = &program.scene("Main").expect("Main").root;
    assert!(scene
        .children
        .iter()
        .any(|child| { child.key.as_deref() == Some("ship") && child.component == "MockShip" }));
    World::check(&program).expect("component scene checks");
}

#[test]
// req:grammar-001 req:runtime-002 req:components-012 req:runtime-003 req:components-014 req:components-015 req:components-016 req:components-017
fn http_source_parses_client_and_mock() {
    let program = parse_source(include_str!("../examples/health.kith")).expect("parse http.kith");
    assert!(program
        .imports
        .iter()
        .all(|import| import.module_url != "kith:http"));
    let client = program.component("Client").expect("Client");
    assert_eq!(client.states[0].name, "Idle");
    assert!(client.states[0].named);
    assert_eq!(client.states[0].handlers[0].route, ["down"]);
    let go = &client.states[0].handlers[0].pattern["patterns"][0];
    assert_eq!(go["kind"], "symbol");
    assert_eq!(go["name"], "Go");
    let sending = client
        .states
        .iter()
        .find(|state| state.name == "Sending")
        .expect("Sending");
    assert_eq!(sending.handlers[0].route, ["up"]);
    assert!(matches!(
        sending.handlers[0].body.last(),
        Some(kith::ast::Statement::Goto { state }) if state == "Idle"
    ));
    let http = program.component("Http").expect("Http");
    assert!(!http.states[0].named);
    assert_eq!(http.states[0].name, "Start");
    assert_eq!(http.states[0].handlers[0].route, ["down"]);
    let health = program.component("HealthCheck").expect("HealthCheck");
    assert_eq!(health.states[0].name, "Checking");
    assert!(health.states[0].named);
    assert_eq!(health.states[0].handlers[0].route, ["init"]);
    assert_eq!(health.states[0].handlers[1].route, ["self"]);
    assert!(matches!(
        &health.states[0].handlers[1].body[0],
        kith::ast::Statement::SendTo { .. }
    ));
    let validating = health
        .states
        .iter()
        .find(|state| state.name == "Validating")
        .expect("Validating");
    assert!(matches!(
        &validating.handlers[0].body[1],
        kith::ast::Statement::Send { after: Some(delay), .. }
            if delay["kind"] == "number" && delay["value"] == 5.0
    ));
    assert!(matches!(
        validating.handlers[0].body.last(),
        Some(kith::ast::Statement::Goto { state }) if state == "Checking"
    ));
    World::check(&program).expect("http checks");
}

#[test]
// req:components-015
fn send_without_a_route_fails_parse() {
    let err = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send { kind: "Tick" };
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect_err("send requires a route");
    assert!(!err.message.is_empty());
    let delayed = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send after 5 { kind: "Tick" };
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect_err("send after requires a route");
    assert!(!delayed.message.is_empty());
}

#[test]
// req:components-012
fn on_route_or_list_parses() {
    let program = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on up or down { kind: "Tick" } {}
    on { kind: "Check" } {}
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse or list");
    let box_kind = program.component("Box").expect("Box");
    assert_eq!(box_kind.states[0].handlers[0].route, ["up", "down"]);
    assert_eq!(box_kind.states[0].handlers[1].route, ["up", "down", "self"]);
    World::check(&program).expect("or list checks");
}

#[test]
// req:components-017 req:components-019 req:grammar-001
fn message_sequences_and_object_patterns_parse() {
    let program = parse_source(
        r#"
export Box;
export Main;
component Box {
  field s1: any = 200;
  field s2: any = 200;
  field s3: any = 200;
  start {
    on self "Check" a:200 b:200 c:200 {
      send self "Check" s1 s2 s3;
    }
    on down { kind: "GET" url: any } {
      send up { kind: "Done" status: 200 };
    }
    on up v:{ kind: "Done" status: number } {
      (writeLine stdout v);
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse sequences");
    let box_kind = program.component("Box").expect("Box");
    let handlers = &box_kind.states[0].handlers;
    assert_eq!(handlers[0].pattern["kind"], "then");
    assert_eq!(
        handlers[0].pattern["patterns"]
            .as_array()
            .expect("then")
            .len(),
        4
    );
    match &handlers[0].body[0] {
        kith::ast::Statement::Send { message, .. } => {
            assert_eq!(message["kind"], "sequence");
            assert_eq!(message["items"].as_array().expect("items").len(), 4);
        }
        other => panic!("expected send, got {other:?}"),
    }
    assert_eq!(handlers[1].pattern["kind"], "over");
    assert!(handlers[1].pattern["keys"].get("kind").is_some());
    assert!(handlers[1].pattern["keys"].get("url").is_some());
    assert_eq!(handlers[2].pattern["kind"], "variable");
    assert_eq!(handlers[2].pattern["name"], "v");
    assert_eq!(handlers[2].pattern["pattern"]["kind"], "over");
    match &handlers[2].body[0] {
        kith::ast::Statement::Expr { expression } => {
            assert_eq!(expression["kind"], "invocation");
            assert_eq!(expression["expression"]["name"], "writeLine");
        }
        other => panic!("expected expr, got {other:?}"),
    }
    World::check(&program).expect("sequence program checks");

    let later = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on up @Env { HOST_NAME: string PORT: string } {
      send self "Ready";
    }
    on "Tick" {}
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse later object");
    let start = &later.component("Box").expect("Box").states[0];
    assert_eq!(start.handlers[0].pattern["kind"], "then");
    let prefixes = start.handlers[0].pattern["patterns"]
        .as_array()
        .expect("prefixes");
    assert_eq!(prefixes.len(), 2);
    assert_eq!(prefixes[0]["kind"], "symbol");
    assert_eq!(prefixes[0]["name"], "Env");
    assert_eq!(prefixes[1]["kind"], "over");
    assert!(prefixes[1].get("name").is_none());
    assert!(start.handlers[0].body.len() == 1);
    assert!(start.handlers[1].body.is_empty());
    assert_eq!(start.handlers[1].pattern["kind"], "equal");
    World::check(&later).expect("later object checks");
}

#[test]
// req:components-019 req:grammar-001
fn expression_statements_parse_and_print_is_not_a_statement() {
    let program = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      (writeLine stdout "hi");
      (print "hi");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse expr stmts");
    let body = &program.component("Box").expect("Box").states[0].handlers[0].body;
    assert!(matches!(body[0], kith::ast::Statement::Expr { .. }));
    assert!(matches!(body[1], kith::ast::Statement::Expr { .. }));
    World::check(&program).expect("expr stmts check");

    let err = parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      print "hi";
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect_err("print statement is gone");
    assert!(!err.to_string().is_empty());
}

const PING_CONTRACT: &str = r#"
export contract Ping {
  start Idle {
    in @Ping host: string -> Working;
  }

  state Working {
    out @Pong host: string rtt: number -> Reported;
    out @Unreachable host: string -> Idle;
  }

  state Reported {
    out @Done host: string -> Idle;
  }
}
"#;

const NET_PING: &str = r#"
export component NetPing fulfills Ping {
  start Idle {
    on down @Ping host:string {
      send self @Probe host;
      goto Working;
    }
  }

  state Working {
    on self @Probe "down" {
      send up @Unreachable "down";
      goto Idle;
    }
    on self @Probe host:string {
      send up @Pong host 1;
      send self @Finish host;
      goto Reported;
    }
  }

  state Reported {
    on self @Finish host:string {
      send up @Done host;
      goto Idle;
    }
  }
}

export scene Main { NetPing(); }
"#;

fn check_message(source: &str) -> String {
    let program = parse_source(source).expect("parse");
    World::check(&program)
        .expect_err("check should fail")
        .to_string()
}

#[test]
// req:contracts-008
fn a_contract_parses_as_a_machine() {
    let program = parse_source(&format!("{PING_CONTRACT}{NET_PING}")).expect("parse contract");
    let ping = program.contract("Ping").expect("Ping contract");
    assert_eq!(ping.phases.len(), 3);
    let idle = ping.start_phase().expect("one start phase");
    assert_eq!(idle.name, "Idle");
    assert_eq!(idle.transitions.len(), 1);
    let accept = &idle.transitions[0];
    assert_eq!(accept.kind, "in");
    assert_eq!(accept.target, "Working");
    let inbound = accept.pattern["patterns"]
        .as_array()
        .expect("ping is a sequence");
    assert_eq!(inbound[0]["name"], "Ping");
    assert_eq!(inbound[1]["kind"], "variable");
    assert_eq!(inbound[1]["name"], "host");

    let working = ping.phase("Working").expect("Working");
    assert!(!working.start);
    assert_eq!(working.transitions.len(), 2);
    assert!(working.transitions.iter().all(|t| t.kind == "out"));
    assert_eq!(working.transitions[0].target, "Reported");
    assert_eq!(working.transitions[1].target, "Idle");
    let pong = working.transitions[0].pattern["patterns"]
        .as_array()
        .expect("pong is a sequence");
    assert_eq!(pong.len(), 3);
    assert_eq!(pong[0]["name"], "Pong");
    assert_eq!(pong[1]["name"], "host");
    assert_eq!(pong[2]["name"], "rtt");

    World::check(&program).expect("a well-formed contract checks");

    parse_source("export contract Ping { state Working { in @Ping -> Working; } }")
        .expect_err("a contract declares a start");
}

#[test]
// req:contracts-008
fn a_malformed_contract_fails_check() {
    let box_scene = "export component Box { start {} }\nexport scene Main { Box(); }";

    let empty = check_message(&format!(
        "export contract Ping {{ start Idle {{}} }}\n{box_scene}"
    ));
    assert!(empty.contains("empty"), "{empty}");

    let unknown = check_message(&format!(
        "export contract Ping {{ start Idle {{ in @Ping -> Missing; }} }}\n{box_scene}"
    ));
    assert!(unknown.contains("Ping"), "{unknown}");
    assert!(unknown.contains("Missing"), "{unknown}");

    let twice = check_message(&format!(
        "export contract Ping {{ start Idle {{ in @Ping -> Idle; }} state Idle {{ in @Ping -> Idle; }} }}\n{box_scene}"
    ));
    assert!(twice.contains("Idle twice"), "{twice}");
}

#[test]
// req:contracts-001
fn a_claimant_implements_the_contract_states() {
    let source = format!("{PING_CONTRACT}{NET_PING}");
    let program = parse_source(&source).expect("parse claim");
    let net = program.component("NetPing").expect("NetPing");
    assert_eq!(net.fulfills, ["Ping"]);
    World::check(&program).expect("NetPing implements Ping");

    let no_working = check_message(&format!(
        r#"{PING_CONTRACT}
export component NetPing fulfills Ping {{
  start Idle {{
    on down @Ping host:string {{
      goto Reported;
    }}
  }}
  state Reported {{
    on self @Finish host:string {{
      send up @Done host;
      goto Idle;
    }}
  }}
}}
export scene Main {{ NetPing(); }}
"#
    ));
    assert!(no_working.contains("NetPing"), "{no_working}");
    assert!(no_working.contains("Working"), "{no_working}");
    assert!(no_working.contains("Ping"), "{no_working}");

    let extra = check_message(&format!(
        "{PING_CONTRACT}{}",
        NET_PING.replace("state Reported {", "state Extra {}\n  state Reported {")
    ));
    assert!(extra.contains("Extra"), "{extra}");

    let wrong_start = check_message(&format!(
        "{PING_CONTRACT}{}",
        NET_PING.replace("start Idle {", "start Other {")
    ));
    assert!(wrong_start.contains("must start in Idle"), "{wrong_start}");

    let never_moves = check_message(&format!(
        "{PING_CONTRACT}{}",
        NET_PING.replace("goto Working;", "")
    ));
    assert!(never_moves.contains("NetPing"), "{never_moves}");
    assert!(never_moves.contains("Idle"), "{never_moves}");
    assert!(never_moves.contains("Working"), "{never_moves}");
    assert!(never_moves.contains("Ping"), "{never_moves}");

    let unknown = check_message(&NET_PING.replace("fulfills Ping", "fulfills Missing"));
    assert!(unknown.contains("Missing"), "{unknown}");

    let mut two = parse_source(&format!(
        "{PING_CONTRACT}{NET_PING}\nexport contract Other {{ start Idle {{ in @Other -> Idle; }} }}"
    ))
    .expect("parse two contracts");
    two.components[0].fulfills.push("Other".into());
    let err = World::check(&two)
        .expect_err("one claim at most")
        .to_string();
    assert!(err.contains("more than one"), "{err}");

    parse_source(&NET_PING.replace("fulfills Ping", "fulfills Ping, Other"))
        .expect_err("source has no list of claims");
}

#[test]
// req:decorators-001 req:decorators-002
fn a_decorator_parses_and_attributes_attach() {
    let source = r#"
export Logged;
export Tag;
export Box;
export Ping;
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

[Tag "protocol"]
contract Ping {
  start Idle {
    in @Ping host: string -> Idle;
  }
}

export scene Main {
  Box()
}
"#;
    let program = parse_source(source).expect("parse decorators");
    let logged = program.decorator("Logged").expect("Logged");
    assert_eq!(logged.kind, "decorator");
    assert_eq!(logged.pattern["kind"], "end");
    let tag = program.decorator("Tag").expect("Tag");
    assert_ne!(tag.pattern["kind"], "end");
    assert!(program.exported_names().any(|name| name == "Logged"));
    assert!(program.exported_names().any(|name| name == "Tag"));

    let box_component = program.component("Box").expect("Box");
    assert_eq!(box_component.attributes.len(), 2);
    assert_eq!(box_component.attributes[0].name, "Logged");
    assert!(box_component.attributes[0].args.is_empty());
    assert_eq!(box_component.attributes[1].name, "Tag");
    assert_eq!(box_component.attributes[1].args.len(), 1);

    let ping = program.contract("Ping").expect("Ping");
    assert_eq!(ping.attributes.len(), 1);
    assert_eq!(ping.attributes[0].name, "Tag");
    assert_eq!(ping.attributes[0].args.len(), 1);
}

#[test]
// req:testing-003
fn test_scene_parameters_and_place_parse() {
    let source = r#"
export DriveGo;
export Box;
export Ping;
export PingReplies;

component DriveGo {
  sut: Box;
  start {
    on any {}
  }
}

component Box {
  ping: Ping;
  start {
    on any {}
  }
}

component Ping {
  start {
    on any {}
  }
}

scene PingReplies(go: DriveGo, ping: Ping) {
  go {
    sut = Box() {
      ping = ping;
    }
  }
}
"#;
    let program = parse_source(source).expect("parse params/place");
    let scene = program.scene("PingReplies").expect("PingReplies");
    assert_eq!(scene.parameters.len(), 2);
    assert_eq!(scene.parameters[0].name, "go");
    assert_eq!(scene.parameters[0].type_name, "DriveGo");
    assert_eq!(scene.parameters[1].name, "ping");
    assert_eq!(scene.parameters[1].type_name, "Ping");
    assert_eq!(scene.root.kind, "place");
    assert_eq!(scene.root.name.as_deref(), Some("go"));
    assert!(scene.root.component.is_empty());
    let box_child = scene
        .root
        .children
        .iter()
        .find(|child| child.key.as_deref() == Some("sut"))
        .expect("sut");
    assert_eq!(box_child.component, "Box");
    let ping_bind = box_child
        .children
        .iter()
        .find(|child| child.key.as_deref() == Some("ping"))
        .expect("ping bind");
    assert_eq!(ping_bind.binding.as_deref(), Some("ping"));
    assert!(ping_bind.component.is_empty());
}
