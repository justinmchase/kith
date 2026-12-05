use kith::ast::{
    ping_program, Component, Export, Field, Handler, Instance, Port, Program, Scene, State,
    Statement,
};
use kith::doc::{self, Doc};
use kith::interpreter::World;
use serde_json::json;

fn export(name: &str) -> Export {
    Export {
        kind: "export".into(),
        name: name.into(),
    }
}

fn port(component: &str, name: &str) -> Port {
    Port {
        kind: "port".into(),
        component: component.into(),
        name: name.into(),
    }
}

fn idle(name: &str, ports: Vec<Port>, handlers: Vec<Handler>) -> Component {
    Component {
        kind: "component".into(),
        name: name.into(),
        fulfills: vec![],
        fields: vec![],
        ports,
        states: vec![State {
            kind: "state".into(),
            name: "Idle".into(),
            start: true,
            named: true,
            handlers,
        }],
        attributes: vec![],
        metadata: Default::default(),
    }
}

fn counting(name: &str) -> Component {
    Component {
        kind: "component".into(),
        name: name.into(),
        fulfills: vec![],
        fields: vec![Field {
            kind: "field".into(),
            name: "seen".into(),
            pattern: None,
            init: Some(json!({"kind": "number", "value": 0})),
            rules: None,
        }],
        ports: vec![],
        states: vec![State {
            kind: "state".into(),
            name: "Idle".into(),
            start: true,
            named: true,
            handlers: vec![Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: json!({"kind": "any"}),
                body: vec![Statement::Assign {
                    field: "seen".into(),
                    expression: json!({"kind": "number", "value": 1}),
                }],
            }],
        }],
        attributes: vec![],
        metadata: Default::default(),
    }
}

fn over_equal(key: &str, value: serde_json::Value) -> serde_json::Value {
    json!({
        "kind": "over",
        "keys": {
            key: {
                "kind": "equal",
                "value": {"kind": "value.literal", "value": value}
            }
        }
    })
}

fn instance(component: &str, key: Option<&str>, children: Vec<Instance>) -> Instance {
    Instance {
        kind: "instance".into(),
        component: component.into(),
        name: None,
        key: key.map(str::to_string),
        args: Vec::new(),
        children,
        binding: None,
    }
}

fn scene_program(components: Vec<Component>, root: Instance) -> Program {
    let mut exports: Vec<Export> = components
        .iter()
        .map(|component| export(&component.name))
        .collect();
    exports.push(export("Main"));
    Program {
        kind: "program".into(),
        imports: vec![],
        exports,
        decorators: vec![],
        contracts: vec![],
        components,
        scenes: vec![Scene {
            kind: "scene".into(),
            name: "Main".into(),
            parameters: vec![],
            root,
            attributes: vec![],
            metadata: Default::default(),
        }],
        functions: vec![],
        rules: vec![],
        host_kinds: vec![],
    }
}

fn kind_eq(kind: &str) -> serde_json::Value {
    json!({
        "kind": "over",
        "keys": {
            "kind": {
                "kind": "equal",
                "value": {"kind": "value.literal", "value": kind}
            }
        }
    })
}

fn string_msg() -> serde_json::Value {
    json!({"kind": "string", "values": ["x"]})
}

fn object_kind(kind: &str) -> serde_json::Value {
    json!({
        "kind": "object",
        "keys": [{
            "kind": "objectKey",
            "name": "kind",
            "expression": {"kind": "string", "values": [kind]}
        }]
    })
}

fn mixed_parent_program(handlers: Vec<Handler>) -> Program {
    scene_program(
        vec![
            idle("Parent", vec![port("Child", "child")], handlers),
            counting("Child"),
            counting("Other"),
        ],
        instance(
            "Parent",
            None,
            vec![
                instance("Child", Some("child"), vec![]),
                instance("Other", None, vec![]),
            ],
        ),
    )
}

#[test]
// req:components-001 req:scenes-001
fn parent_owns_scene_constructed_children() {
    let mut world = World::start(ping_program()).expect("start");
    world
        .inject_document(kith::doc::array([
            kith::doc::symbol("Ping"),
            kith::doc::number(1.0),
        ]))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.kind(world.root_id()), Some("Ping"));
    assert_eq!(world.children_of_kind(world.root_id(), "Child").len(), 1);

    let program = mixed_parent_program(vec![]);
    let mut world = World::start(program).expect("mixed start");
    world.inject(json!({"kind": "Nope"})).ok();
    world.run_until_idle().ok();
    let parent = world.root_id();
    assert!(world.child(parent, "child").is_some());
    assert_eq!(world.children_of_kind(parent, "Other").len(), 1);
}

#[test]
// req:scenes-001 req:scenes-003
fn check_rejects_unknown_kind_duplicate_missing_and_wrong_port() {
    let mut unknown = mixed_parent_program(vec![]);
    unknown.scenes[0].root.children[0].component = "Nope".into();
    assert!(World::check(&unknown).is_err());

    let mut duplicate = mixed_parent_program(vec![]);
    duplicate.scenes[0]
        .root
        .children
        .push(instance("Child", Some("child"), vec![]));
    let err = World::check(&duplicate).expect_err("duplicate port");
    assert!(err.message.contains("duplicate port fill"));

    let mut missing = mixed_parent_program(vec![]);
    missing.scenes[0].root.children.clear();
    let err = World::check(&missing).expect_err("missing port");
    assert!(err.message.contains("missing port fill"));

    let mut extra = mixed_parent_program(vec![]);
    extra.scenes[0]
        .root
        .children
        .push(instance("Child", Some("other"), vec![]));
    let err = World::check(&extra).expect_err("unknown port");
    assert!(err.message.contains("unknown port"));

    let mut wrong = mixed_parent_program(vec![]);
    wrong.components.push(idle("OtherKind", vec![], vec![]));
    wrong.scenes[0].root.children[0].component = "OtherKind".into();
    let err = World::check(&wrong).expect_err("wrong kind");
    assert!(err.message.contains("expects Child"));
}

#[test]
// req:scenes-002
fn start_requires_a_unique_exported_scene() {
    World::start(ping_program()).expect("ping exports Main");
    let mut none = ping_program();
    none.exports.retain(|export| export.name != "Main");
    assert!(World::check(&none).is_err());

    let mut two = ping_program();
    two.scenes.push(Scene {
        kind: "scene".into(),
        name: "Other".into(),
        parameters: vec![],
        root: instance("Ping", None, vec![]),
        attributes: vec![],
        metadata: Default::default(),
    });
    two.exports.push(export("Other"));
    let err = World::check(&two).expect_err("two scenes");
    assert!(err.message.contains("more than one scene"));
}

#[test]
// req:components-002
fn check_requires_exactly_one_start_state() {
    World::check(&ping_program()).expect("valid program");
    let mut none = ping_program();
    none.components[0].states[0].start = false;
    assert!(World::check(&none).is_err());
}

#[test]
// req:components-009
fn check_rejects_goto_of_an_unknown_state() {
    let mut program = ping_program();
    program.components[0].states[0].handlers[0]
        .body
        .push(Statement::Goto {
            state: "Nope".into(),
        });
    let err = World::check(&program).expect_err("unknown state");
    assert!(err.message.contains("unknown state Nope"));
}

#[test]
// req:components-009
fn check_rejects_goto_of_unnamed_start() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on down any {
      goto Start;
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse unnamed start goto");
    let err = World::check(&program).expect_err("unnamed start is not a goto target");
    assert!(err.message.contains("unknown state Start"));
}

#[test]
// req:components-009
fn delivered_while_waiting_is_unmatched() {
    let program = kith::parse::parse_source(
        r#"
export Carrier;
export Main;
component Carrier {
  start Waiting {
    on { kind: "Item", item: any, index: number } {
      goto Shipping;
    }
  }
  state Shipping {
    on { kind: "Delivered" } {
      complete { kind: "Shipped" };
    }
  }
}
export scene Main { Carrier(); }
"#,
    )
    .expect("parse carrier");
    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Delivered"})).unwrap();
    let err = world.run_until_idle().expect_err("still waiting");
    assert!(err.message.contains("unmatched"));
}

#[test]
// req:scenes-002
fn check_accepts_a_component_scene_root() {
    let program = scene_program(
        vec![idle("Box", vec![], vec![])],
        instance("Box", None, vec![]),
    );
    World::check(&program).expect("component root");
}

#[test]
// req:components-003
fn routing_is_explicit_and_does_not_capture() {
    let program = mixed_parent_program(vec![]);
    let mut world = World::start(program).expect("start");
    let err = world
        .inject(json!({"kind": "Nope"}))
        .and_then(|_| world.run_until_idle())
        .expect_err("unhandled inject must not be offered to children");
    assert!(err.message.contains("unmatched"));
}

#[test]
// req:components-003
fn send_to_and_send_down_kind_select_named_and_unnamed() {
    let parent = idle(
        "Parent",
        vec![port("Child", "child")],
        vec![
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("To"),
                body: vec![Statement::SendTo {
                    port: "child".into(),
                    message: string_msg(),
                    after: None,
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Down"),
                body: vec![Statement::SendDown {
                    component: None,
                    message: string_msg(),
                    after: None,
                }],
            },
        ],
    );
    let program = scene_program(
        vec![parent, counting("Child"), counting("Other")],
        instance(
            "Parent",
            None,
            vec![
                instance("Child", Some("child"), vec![]),
                instance("Other", None, vec![]),
            ],
        ),
    );

    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!({"kind": "To"})).unwrap();
    world.run_until_idle().unwrap();
    let parent_id = world.root_id();
    let child = world.child(parent_id, "child").unwrap();
    let sibling = world.children_of_kind(parent_id, "Other")[0];
    assert_eq!(world.field(child, "seen"), Some(&json!(1.0)));
    assert_eq!(world.field(sibling, "seen"), Some(&json!(0.0)));

    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Down"})).unwrap();
    world.run_until_idle().unwrap();
    let parent_id = world.root_id();
    let child = world.child(parent_id, "child").unwrap();
    let sibling = world.children_of_kind(parent_id, "Other")[0];
    assert_eq!(world.field(child, "seen"), Some(&json!(1.0)));
    assert_eq!(world.field(sibling, "seen"), Some(&json!(1.0)));
}

#[test]
// req:components-022
fn unreachable_children_are_destroyed_between_turns() {
    let child = idle(
        "Child",
        vec![],
        vec![Handler {
            kind: "handler".into(),
            route: vec![],
            item: None,
            pattern: kind_eq("Ping"),
            body: vec![Statement::SendUp {
                message: object_kind("Heard"),
                after: None,
            }],
        }],
    );
    let item = idle(
        "Item",
        vec![],
        vec![Handler {
            kind: "handler".into(),
            route: vec![],
            item: None,
            pattern: kind_eq("Tick"),
            body: vec![Statement::SendUp {
                message: object_kind("Pong"),
                after: None,
            }],
        }],
    );
    let parent = idle(
        "Parent",
        vec![port("Child", "child")],
        vec![
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Ping"),
                body: vec![Statement::SendTo {
                    port: "child".into(),
                    message: object_kind("Ping"),
                    after: None,
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec!["up".into()],
                item: None,
                pattern: kind_eq("Heard"),
                body: vec![Statement::Assign {
                    field: "heard".into(),
                    expression: json!({"kind": "number", "value": 1}),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec!["up".into()],
                item: None,
                pattern: kind_eq("Pong"),
                body: vec![Statement::Assign {
                    field: "reply".into(),
                    expression: json!({"kind": "number", "value": 1}),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Later"),
                body: vec![Statement::SendTo {
                    port: "item".into(),
                    message: object_kind("Tick"),
                    after: Some(json!({"kind": "number", "value": 1})),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Drop"),
                body: vec![
                    Statement::SendTo {
                        port: "item".into(),
                        message: object_kind("Tick"),
                        after: None,
                    },
                    Statement::Release {
                        filter: over_equal("port", json!("item")),
                    },
                ],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Scene"),
                body: vec![Statement::Release {
                    filter: over_equal("port", json!("child")),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Kind"),
                body: vec![Statement::Release {
                    filter: over_equal("kind", json!("Item")),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Field"),
                body: vec![Statement::Release {
                    filter: over_equal("seen", json!(0)),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Missing"),
                body: vec![Statement::Release {
                    filter: over_equal("port", json!("missing")),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Done"),
                body: vec![Statement::Complete {
                    message: Some(json!({"kind": "number", "value": 1})),
                }],
            },
        ],
    );
    let parent = Component {
        kind: parent.kind,
        name: parent.name,
        fulfills: vec![],
        fields: vec![
            Field {
                kind: "field".into(),
                name: "heard".into(),
                pattern: None,
                init: Some(json!({"kind": "number", "value": 0})),
                rules: None,
            },
            Field {
                kind: "field".into(),
                name: "reply".into(),
                pattern: None,
                init: Some(json!({"kind": "number", "value": 0})),
                rules: None,
            },
        ],
        ports: parent.ports,
        states: parent.states,
        attributes: vec![],
        metadata: Default::default(),
    };
    let program = scene_program(
        vec![parent, child, item, idle("Grand", vec![], vec![])],
        instance(
            "Parent",
            None,
            vec![instance("Child", Some("child"), vec![])],
        ),
    );
    let mut world = World::start(program).expect("start");
    let root = world.root_id();
    let item_id = world
        .hold_dynamic_child(
            root,
            &instance(
                "Item",
                Some("item"),
                vec![instance("Grand", Some("inner"), vec![])],
            ),
        )
        .expect("hold");
    let grand_id = world.children_of_kind(item_id, "Grand")[0];

    world.inject(json!({"kind": "Ping"})).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(root, "heard"), Some(&json!(1.0)));

    for kind in ["Missing", "Kind", "Field"] {
        world.inject(json!({"kind": kind})).unwrap();
        let err = world.run_until_idle().expect_err(kind);
        assert!(
            err.message.contains("no child matched"),
            "{kind}: {}",
            err.message
        );
        assert!(world.kind(item_id).is_some());
        assert!(world.child(root, "child").is_some());
    }

    world.inject(json!({"kind": "Scene"})).unwrap();
    let err = world.run_until_idle().expect_err("scene child stays");
    assert!(err.message.contains("scene-constructed"), "{}", err.message);
    assert!(world.kind(item_id).is_some());
    assert!(world.kind(grand_id).is_some());
    assert!(world.child(root, "child").is_some());

    world.inject(json!({"kind": "Later"})).unwrap();
    world.run_until_idle().unwrap();
    world.inject(json!({"kind": "Drop"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(world.kind(item_id).is_none());
    assert!(world.kind(grand_id).is_none());
    assert!(world.child(root, "child").is_some());
    assert_eq!(world.field(root, "heard"), Some(&json!(1.0)));
    assert_eq!(world.field(root, "reply"), Some(&json!(0.0)));
    assert!(!world.fire_next_timer().unwrap());
    assert_eq!(world.field(root, "reply"), Some(&json!(0.0)));

    world.inject(json!({"kind": "Done"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(world.child(root, "child").is_some());
    assert_eq!(world.output(root), Some(&json!(1.0)));
}

#[test]
// req:components-023
fn a_transition_constructs_an_unnamed_child_that_inits_once() {
    let number = |value: i64| json!({"kind": "number", "value": value});
    let text = |value: &str| json!({"kind": "string", "values": [value]});
    let field = |name: &str| Field {
        kind: "field".into(),
        name: name.into(),
        pattern: None,
        init: Some(number(0)),
        rules: None,
    };
    let phase = json!({"kind": "reference", "name": "phase"});
    let item = idle(
        "Item",
        vec![port("Leaf", "inner")],
        vec![
            Handler {
                kind: "handler".into(),
                route: vec!["init".into()],
                item: None,
                pattern: json!({"kind": "any"}),
                body: vec![
                    Statement::Assign {
                        field: "phase".into(),
                        expression: number(1),
                    },
                    Statement::SendUp {
                        message: object_kind("Hi"),
                        after: None,
                    },
                ],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Tick"),
                body: vec![Statement::Assign {
                    field: "saw".into(),
                    expression: phase,
                }],
            },
        ],
    );
    let item = Component {
        kind: item.kind,
        name: item.name,
        fulfills: vec![],
        fields: vec![field("phase"), field("saw")],
        ports: item.ports,
        states: item.states,
        attributes: vec![],
        metadata: Default::default(),
    };
    let child = idle(
        "Child",
        vec![],
        vec![Handler {
            kind: "handler".into(),
            route: vec![],
            item: None,
            pattern: kind_eq("Tick"),
            body: vec![],
        }],
    );
    let parent = idle(
        "Parent",
        vec![port("Child", "child")],
        vec![
            Handler {
                kind: "handler".into(),
                route: vec!["up".into()],
                item: None,
                pattern: kind_eq("Hi"),
                body: vec![Statement::Assign {
                    field: "heard".into(),
                    expression: number(1),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Make"),
                body: vec![
                    Statement::Construct {
                        component: "Item".into(),
                        key: Some(text("one")),
                        children: vec![instance("Leaf", Some("inner"), vec![])],
                    },
                    Statement::Construct {
                        component: "Item".into(),
                        key: Some(text("two")),
                        children: vec![instance("Leaf", Some("inner"), vec![])],
                    },
                    Statement::SendDown {
                        component: None,
                        message: object_kind("Tick"),
                        after: None,
                    },
                ],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("DropOne"),
                body: vec![Statement::Release {
                    filter: over_equal("key", json!("one")),
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("DropEarly"),
                body: vec![
                    Statement::Construct {
                        component: "Item".into(),
                        key: None,
                        children: vec![instance("Leaf", Some("inner"), vec![])],
                    },
                    Statement::Release {
                        filter: over_equal("port", json!(null)),
                    },
                ],
            },
        ],
    );
    let parent = Component {
        kind: parent.kind,
        name: parent.name,
        fulfills: vec![],
        fields: vec![field("heard")],
        ports: parent.ports,
        states: parent.states,
        attributes: vec![],
        metadata: Default::default(),
    };
    let program = scene_program(
        vec![
            parent.clone(),
            child,
            item.clone(),
            idle("Leaf", vec![], vec![]),
        ],
        instance(
            "Parent",
            None,
            vec![instance("Child", Some("child"), vec![])],
        ),
    );
    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!({"kind": "Make"})).unwrap();
    world.run_until_idle().unwrap();
    let root = world.root_id();
    let items = world.children_of_kind(root, "Item");
    assert_eq!(items.len(), 2);
    let port_child = world.child(root, "child").unwrap();
    assert!(items.iter().all(|id| *id != port_child));
    assert!(world.child(root, "item").is_none());
    assert!(items
        .iter()
        .all(|id| world.field(*id, "phase") == Some(&json!(1.0))));
    assert!(items
        .iter()
        .all(|id| world.field(*id, "saw") == Some(&json!(1.0))));
    assert_eq!(world.field(root, "heard"), Some(&json!(1.0)));
    let keys: Vec<_> = items
        .iter()
        .map(|id| world.held_key(*id).unwrap())
        .collect();
    assert!(keys.contains(&json!("one")));
    assert!(keys.contains(&json!("two")));
    assert!(items.iter().all(|id| world.child(*id, "inner").is_some()));

    world.inject(json!({"kind": "DropOne"})).unwrap();
    world.run_until_idle().unwrap();
    let left = world.children_of_kind(root, "Item");
    assert_eq!(left.len(), 1);
    assert_eq!(world.held_key(left[0]), Some(json!("two")));
    assert!(world.child(root, "child").is_some());

    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "DropEarly"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(world.children_of_kind(world.root_id(), "Item").is_empty());
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(0.0)));
    assert!(world.child(world.root_id(), "child").is_some());

    let mut bad = scene_program(
        vec![
            parent,
            idle("Child", vec![], vec![]),
            item,
            idle("Leaf", vec![], vec![]),
            idle("Stranger", vec![], vec![]),
        ],
        instance(
            "Parent",
            None,
            vec![instance("Child", Some("child"), vec![])],
        ),
    );
    if let Statement::Construct { children, .. } =
        &mut bad.components[0].states[0].handlers[1].body[0]
    {
        children[0].component = "Stranger".into();
    }
    let err = World::check(&bad).expect_err("stranger is not Leaf");
    assert!(err.message.contains("expects Leaf"), "{}", err.message);
}

#[test]
// req:components-024
fn a_post_condition_must_match_before_the_turn_commits() {
    let gate = r#"
component Counter {
  field seen: number = 0;
  start {
    on down @Tick {
      seen -> 1;
    }
  }
}

component Gate {
  field n: number = 0 {
    in Closed
      post 0
    in Open
      post 1
  }
  tick: Counter;

  start Closed {
    on down @Open {
      send to tick @Tick;
      goto Open;
    }
    on down @Stuck {
      n -> 1;
      send to tick @Tick;
      goto Open;
    }
    on down @Stay {
      n -> 1;
      send to tick @Tick;
    }
    on down @Finish {
      n -> 1;
      complete 7;
    }
    on down @FinishOk {
      complete 7;
    }
  }

  state Open {}
}

export scene Main {
  Gate() {
    tick = Counter();
  }
}
"#;
    let deliver = |source: &str, name: &str| {
        let mut world =
            World::start(kith::parse::parse_source(source).expect("parse")).expect("start");
        world
            .send_document(world.root_id(), kith::doc::symbol(name))
            .unwrap();
        world
    };
    let seen = |world: &World| {
        let tick = world.child(world.root_id(), "tick").unwrap();
        world.field(tick, "seen").cloned()
    };

    let mut world = deliver(gate, "Open");
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Open"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));
    assert_eq!(seen(&world), Some(json!(1.0)));

    let mut world = deliver(gate, "Stuck");
    let err = world.run_until_idle().expect_err("closed post misses");
    assert!(err.message.contains("post"), "{}", err.message);
    assert!(err.message.contains("Closed"), "{}", err.message);
    assert_eq!(world.state(world.root_id()), Some("Closed"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));
    assert_eq!(seen(&world), Some(json!(0.0)));

    let mut world = deliver(gate, "Stay");
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Closed"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(1.0)));
    assert_eq!(seen(&world), Some(json!(1.0)));

    let mut world = deliver(gate, "Finish");
    world.run_until_idle().unwrap();
    assert!(world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Closed"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(1.0)));

    let mut world = deliver(gate, "FinishOk");
    world.run_until_idle().unwrap();
    assert!(world.completed(world.root_id()));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));

    let created = r#"
component Closed {
  field n: number = 0 {
    in Idle
      post 1
  }
  field heard: number = 0;
  start Idle {
    on init {
      heard -> 1;
    }
  }
}
export scene Main { Closed(); }
"#;
    let mut world = World::start(kith::parse::parse_source(created).expect("parse created"))
        .expect("creation skips post");
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(1.0)));
}

#[test]
// req:components-024
fn the_gate_post_example_commits_a_match_and_drops_a_miss() {
    let source = r#"
component Counter {
  field seen: number = 0;
  start {
    on down @Tick {
      seen -> 1;
    }
  }
}

component Gate {
  field n: number = 0 {
    in Closed
      post 0
    in Open
      post 1
  }
  tick: Counter;

  start Closed {
    on down @Open {
      send to tick @Tick;
      goto Open;
    }
    on down @Stuck {
      n -> 1;
      send to tick @Tick;
      goto Open;
    }
  }

  state Open {}
}

export scene Main {
  Gate() {
    tick = Counter();
  }
}
"#;
    let mut world =
        World::start(kith::parse::parse_source(source).expect("parse gate")).expect("start");
    let root = world.root_id();
    world
        .send_document(root, kith::doc::symbol("Open"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(root), Some("Open"));
    assert_eq!(world.field(root, "n"), Some(&json!(0.0)));
    let tick = world.child(root, "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(1.0)));

    let mut world =
        World::start(kith::parse::parse_source(source).expect("parse gate")).expect("start");
    let root = world.root_id();
    world
        .send_document(root, kith::doc::symbol("Stuck"))
        .unwrap();
    let err = world.run_until_idle().expect_err("post misses");
    assert!(err.message.contains("post"), "{}", err.message);
    assert!(err.message.contains("Closed"), "{}", err.message);
    assert_eq!(world.state(root), Some("Closed"));
    assert_eq!(world.field(root, "n"), Some(&json!(0.0)));
    let tick = world.child(root, "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(0.0)));
}

#[test]
// req:components-025
fn the_latch_entry_example_commits_a_match_and_drops_a_miss() {
    let source = r#"
component Counter {
  field seen: number = 0;
  start {
    on down @Tick {
      seen -> 1;
    }
  }
}

component Latch {
  field n: number = 0 {
    in Shut
    in Open
      pre 1
  }
  tick: Counter;

  start Shut {
    on down @Open {
      n -> 1;
      send to tick @Tick;
      goto Open;
    }
    on down @Stuck {
      send to tick @Tick;
      goto Open;
    }
  }

  state Open {}
}

export scene Main {
  Latch() {
    tick = Counter();
  }
}
"#;
    let mut world =
        World::start(kith::parse::parse_source(source).expect("parse latch")).expect("start");
    let root = world.root_id();
    world
        .send_document(root, kith::doc::symbol("Open"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(root), Some("Open"));
    assert_eq!(world.field(root, "n"), Some(&json!(1.0)));
    let tick = world.child(root, "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(1.0)));

    let mut world =
        World::start(kith::parse::parse_source(source).expect("parse latch")).expect("start");
    let root = world.root_id();
    world
        .send_document(root, kith::doc::symbol("Stuck"))
        .unwrap();
    let err = world.run_until_idle().expect_err("pre misses");
    assert!(err.message.contains("pre"), "{}", err.message);
    assert!(err.message.contains("Open"), "{}", err.message);
    assert!(!err.message.contains("post"), "{}", err.message);
    assert_eq!(world.state(root), Some("Shut"));
    assert_eq!(world.field(root, "n"), Some(&json!(0.0)));
    let tick = world.child(root, "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(0.0)));
}

#[test]
// req:components-025
fn an_entry_pattern_is_matched_before_the_post_condition() {
    let counter = r#"
component Counter {
  field seen: number = 0;
  start {
    on down @Tick {
      seen -> 1;
    }
  }
}
"#;
    let scene = r#"
export scene Main {
  Box() {
    tick = Counter();
  }
}
"#;
    let order = format!(
        r#"
{counter}
component Box {{
  field n: number = 0 {{
    in Shut
      post 9
    in Open
      pre 1
  }}
  tick: Counter;
  start Shut {{
    on down @LeaveBad {{
      send to tick @Tick;
      goto Open;
    }}
  }}
  state Open {{}}
}}
{scene}
"#
    );
    let mut world =
        World::start(kith::parse::parse_source(&order).expect("parse order")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("LeaveBad"))
        .unwrap();
    let err = world.run_until_idle().expect_err("pre before post");
    assert!(err.message.contains("pre"), "{}", err.message);
    assert!(err.message.contains("Open"), "{}", err.message);
    assert!(!err.message.contains("post"), "{}", err.message);
    assert_eq!(world.state(world.root_id()), Some("Shut"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));
    let tick = world.child(world.root_id(), "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(0.0)));

    let post_miss = format!(
        r#"
{counter}
component Box {{
  field n: number = 1 {{
    in Idle
      post 1
    in Wide
      pre 0
  }}
  tick: Counter;
  start Idle {{
    on down @PostMiss {{
      n -> 0;
      send to tick @Tick;
      goto Wide;
    }}
  }}
  state Wide {{}}
}}
{scene}
"#
    );
    let mut world =
        World::start(kith::parse::parse_source(&post_miss).expect("parse post")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("PostMiss"))
        .unwrap();
    let err = world.run_until_idle().expect_err("post after pre");
    assert!(err.message.contains("post"), "{}", err.message);
    assert!(err.message.contains("Idle"), "{}", err.message);
    assert!(!err.message.contains("Wide"), "{}", err.message);
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(1.0)));
    let tick = world.child(world.root_id(), "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(0.0)));

    let moves = format!(
        r#"
{counter}
component Box {{
  field n: number = 9 {{
    in Idle
      pre 9
    in Open
      pre 1
  }}
  field heard: number = 1;
  tick: Counter;
  start Idle {{
    on down @Break {{
      n -> 0;
      send to tick @Tick;
    }}
    on down @Finish {{
      n -> 0;
      complete 7;
    }}
    on down @Bad {{
      n -> "no";
      goto Open;
    }}
    on down @Pick {{
      n -> 0;
      goto Open;
    }}
    on down @Pick {{
      heard -> 4;
    }}
  }}
  state Open {{}}
}}
{scene}
"#
    );
    let mut world =
        World::start(kith::parse::parse_source(&moves).expect("parse moves")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("Break"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));
    let tick = world.child(world.root_id(), "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(1.0)));

    let mut world =
        World::start(kith::parse::parse_source(&moves).expect("parse moves")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("Finish"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert!(world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(0.0)));

    let mut world =
        World::start(kith::parse::parse_source(&moves).expect("parse moves")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("Bad"))
        .unwrap();
    let err = world.run_until_idle().expect_err("field pattern first");
    assert!(
        err.message.contains("field n did not match"),
        "{}",
        err.message
    );
    assert!(!err.message.contains("pre"), "{}", err.message);
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(9.0)));

    let mut world =
        World::start(kith::parse::parse_source(&moves).expect("parse moves")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("Pick"))
        .unwrap();
    let err = world.run_until_idle().expect_err("first handler");
    assert!(err.message.contains("pre"), "{}", err.message);
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(1.0)));
    assert_eq!(world.field(world.root_id(), "n"), Some(&json!(9.0)));

    let closed = r#"
component Closed {
  field n: number = 0 {
    in Idle
      pre 1
  }
  start Idle {
    on init {}
  }
}
export scene Main { Closed(); }
"#;
    let err = World::start(kith::parse::parse_source(closed).expect("parse closed"))
        .err()
        .expect("creation pre misses");
    assert!(err.message.contains("pre"), "{}", err.message);
    assert!(err.message.contains("Idle"), "{}", err.message);
}

#[test]
// req:components-026
fn a_field_stays_in_scope_only_in_the_states_it_names() {
    let source = r#"
component Box {
  field total: number = 0;
  field note: number? = null {
    in Open|Hold write
      post number
  }
  field phase: number = 1 {
    in Open write
  }

  start Idle {
    on down @Go {
      total -> 2;
      goto Open;
    }
    on down @Again {
      goto Open;
    }
    on down @Done {
      complete 7;
    }
  }

  state Open {
    on down @Bump {
      note -> 5;
      goto Hold;
    }
    on down @Wipe {
      note -> 9;
      goto Idle;
    }
    on down @Finish {
      complete 3;
    }
  }

  state Hold {
    on down @Drop {
      goto Idle;
    }
  }
}

export scene Main { Box(); }
"#;
    let program = kith::parse::parse_source(source).expect("parse box");
    let note = program
        .component("Box")
        .expect("Box")
        .fields
        .iter()
        .find(|field| field.name == "note")
        .expect("note");
    let rules = note.rules.as_ref().expect("note rules");
    assert_eq!(rules.len(), 1);
    assert_eq!(
        rules[0].states,
        vec!["Open".to_string(), "Hold".to_string()]
    );
    assert!(rules[0].write);
    assert!(rules[0].pre.is_none());
    assert_eq!(rules[0].post.as_ref().expect("post")["kind"], "type");
    assert!(program
        .component("Box")
        .unwrap()
        .fields
        .iter()
        .find(|field| field.name == "total")
        .unwrap()
        .rules
        .is_none());

    let root_fields = |world: &World| {
        let root = world.root_id();
        (
            world.state(root).unwrap().to_string(),
            world.field(root, "total").cloned(),
            world.field(root, "note").cloned(),
            world.field(root, "phase").cloned(),
        )
    };
    let deliver = |world: &mut World, name: &str| {
        world
            .send_document(world.root_id(), kith::doc::symbol(name))
            .unwrap();
        world.run_until_idle().unwrap();
    };

    let mut world = World::start(program.clone()).expect("start");
    let root = world.root_id();
    assert_eq!(world.field(root, "total"), Some(&json!(0.0)));
    assert!(world.field(root, "note").is_none());
    assert!(world.field(root, "phase").is_none());
    deliver(&mut world, "Go");
    assert_eq!(
        root_fields(&world),
        (
            "Open".into(),
            Some(json!(2.0)),
            Some(json!(null)),
            Some(json!(1.0))
        )
    );
    deliver(&mut world, "Bump");
    assert_eq!(
        root_fields(&world),
        ("Hold".into(), Some(json!(2.0)), Some(json!(5.0)), None)
    );
    deliver(&mut world, "Drop");
    assert_eq!(
        root_fields(&world),
        ("Idle".into(), Some(json!(2.0)), None, None)
    );
    deliver(&mut world, "Again");
    assert_eq!(
        root_fields(&world),
        (
            "Open".into(),
            Some(json!(2.0)),
            Some(json!(null)),
            Some(json!(1.0))
        )
    );

    let mut world = World::start(program.clone()).expect("start");
    deliver(&mut world, "Go");
    deliver(&mut world, "Wipe");
    assert_eq!(
        root_fields(&world),
        ("Idle".into(), Some(json!(2.0)), None, None)
    );

    let mut world = World::start(program.clone()).expect("start");
    deliver(&mut world, "Go");
    deliver(&mut world, "Finish");
    assert!(world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Open"));
    assert_eq!(world.field(world.root_id(), "note"), Some(&json!(null)));

    let mut world = World::start(program.clone()).expect("start");
    deliver(&mut world, "Done");
    assert!(world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert!(world.field(world.root_id(), "note").is_none());
    assert_eq!(world.field(world.root_id(), "total"), Some(&json!(0.0)));

    let strict_source = r#"
component Box {
  field strict: number = "no";
  start Idle {}
}
export scene Main { Box(); }
"#;
    let err = World::start(kith::parse::parse_source(strict_source).expect("parse strict"))
        .err()
        .expect("strict misses at create");
    assert!(
        err.message.contains("field strict did not match"),
        "{}",
        err.message
    );

    let enter_source = r#"
component Counter {
  field seen: number = 0;
  start {
    on down @Tick {
      seen -> 1;
    }
  }
}
component Box {
  field total: number = 0;
  field broken: number = "no" {
    in Tight
  }
  tick: Counter;
  start Idle {
    on down @Bad {
      send to tick @Tick;
      goto Tight;
    }
  }
  state Tight {}
}
export scene Main {
  Box() {
    tick = Counter();
  }
}
"#;
    let mut world = World::start(kith::parse::parse_source(enter_source).expect("parse enter"))
        .expect("broken is absent at create");
    assert_eq!(world.field(world.root_id(), "total"), Some(&json!(0.0)));
    assert!(world.field(world.root_id(), "broken").is_none());
    world
        .send_document(world.root_id(), kith::doc::symbol("Bad"))
        .unwrap();
    let err = world.run_until_idle().expect_err("entering init misses");
    assert!(
        err.message.contains("field broken did not match"),
        "{}",
        err.message
    );
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.field(world.root_id(), "total"), Some(&json!(0.0)));
    let tick = world.child(world.root_id(), "tick").unwrap();
    assert_eq!(world.field(tick, "seen"), Some(&json!(0.0)));

    let write_source = r#"
component Box {
  field total: number = 0;
  field note: number = 0 {
    in Open write
  }
  start Idle {
    on down @Write {
      note -> 1;
    }
  }
  state Open {}
}
export scene Main { Box(); }
"#;
    let write = kith::parse::parse_source(write_source).expect("parse write");
    let err = World::check(&write).expect_err("write outside the set");
    assert!(err.message.contains("not in scope"), "{}", err.message);
    assert!(err.message.contains("Idle"), "{}", err.message);

    let read_source = r#"
component Box {
  field total: number = 0;
  field note: number = 0 {
    in Open
  }
  start Idle {
    on down @Read {
      total -> note;
    }
  }
  state Open {}
}
export scene Main { Box(); }
"#;
    let read = kith::parse::parse_source(read_source).expect("parse read");
    let err = World::check(&read).expect_err("read outside the set");
    assert!(err.message.contains("not in scope"), "{}", err.message);

    let locked = r#"
component Box {
  field shown: number = 1 {
    in Idle
    in Open write
  }
  start Idle {
    on down @Set {
      shown -> 2;
    }
  }
  state Open {}
}
export scene Main { Box(); }
"#;
    let err = World::check(&kith::parse::parse_source(locked).expect("parse locked"))
        .expect_err("not writable");
    assert!(err.message.contains("not writable"), "{}", err.message);
    assert!(err.message.contains("Idle"), "{}", err.message);

    let leave = r#"
component Box {
  field note: number = 3 {
    in Open
    in Hold write
  }
  start Idle {
    on down @Go {
      goto Open;
    }
  }
  state Open {
    on down @Next {
      goto Hold;
    }
  }
  state Hold {}
}
export scene Main { Box(); }
"#;
    let mut world =
        World::start(kith::parse::parse_source(leave).expect("parse leave")).expect("start");
    world
        .send_document(world.root_id(), kith::doc::symbol("Go"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "note"), Some(&json!(3.0)));
    world
        .send_document(world.root_id(), kith::doc::symbol("Next"))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Hold"));
    assert_eq!(world.field(world.root_id(), "note"), Some(&json!(3.0)));

    let dup_source = r#"
component Box {
  field total: number = 0;
  field total: number = 1;
  start Idle {}
}
export scene Main { Box(); }
"#;
    let err = World::check(&kith::parse::parse_source(dup_source).expect("parse duplicate"))
        .expect_err("one name");
    assert!(
        err.message.contains("duplicate field total"),
        "{}",
        err.message
    );

    let twice = r#"
component Box {
  field note: number = 0 {
    in Open
    in Open|Hold
  }
  start Idle {}
  state Open {}
  state Hold {}
}
export scene Main { Box(); }
"#;
    let err = World::check(&kith::parse::parse_source(twice).expect("parse twice"))
        .expect_err("named twice");
    assert!(err.message.contains("names Open twice"), "{}", err.message);

    let unknown = r#"
component Box {
  field note: number = 0 {
    in Nope
  }
  start Idle {}
}
export scene Main { Box(); }
"#;
    let err = World::check(&kith::parse::parse_source(unknown).expect("parse unknown"))
        .expect_err("unknown state");
    assert!(
        err.message.contains("unknown state Nope"),
        "{}",
        err.message
    );

    let mut empty = program.clone();
    empty
        .components
        .iter_mut()
        .find(|component| component.name == "Box")
        .unwrap()
        .fields
        .push(Field {
            kind: "field".into(),
            name: "ghost".into(),
            pattern: None,
            init: None,
            rules: Some(vec![]),
        });
    let err = World::check(&empty).expect_err("empty state list");
    assert!(err.message.contains("names no states"), "{}", err.message);
}

#[test]
// req:components-004
fn unmatched_send_up_drops_and_unmatched_send_to_fails() {
    let child = idle(
        "Child",
        vec![],
        vec![Handler {
            kind: "handler".into(),
            route: vec![],
            item: None,
            pattern: kind_eq("Go"),
            body: vec![Statement::SendUp {
                message: object_kind("Ghost"),
                after: None,
            }],
        }],
    );
    let parent = idle(
        "Parent",
        vec![port("Child", "child")],
        vec![
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Go"),
                body: vec![Statement::SendTo {
                    port: "child".into(),
                    message: object_kind("Go"),
                    after: None,
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Miss"),
                body: vec![Statement::SendTo {
                    port: "child".into(),
                    message: object_kind("Miss"),
                    after: None,
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("None"),
                body: vec![Statement::SendDown {
                    component: None,
                    message: object_kind("Nope"),
                    after: None,
                }],
            },
            Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("Missing"),
                body: vec![Statement::SendTo {
                    port: "missing".into(),
                    message: string_msg(),
                    after: None,
                }],
            },
        ],
    );
    let program = scene_program(
        vec![parent, child.clone()],
        instance(
            "Parent",
            None,
            vec![instance("Child", Some("child"), vec![])],
        ),
    );

    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!({"kind": "Go"})).unwrap();
    world.run_until_idle().expect("unmatched send up drops");

    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!({"kind": "Miss"})).unwrap();
    let err = world.run_until_idle().expect_err("unmatched down fails");
    assert!(err.message.contains("unmatched down"));
    assert!(err.message.contains("Child"));

    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!({"kind": "None"})).unwrap();
    world
        .run_until_idle()
        .expect("unmatched send down is ignored");

    let empty = scene_program(
        vec![idle(
            "Parent",
            vec![],
            vec![Handler {
                kind: "handler".into(),
                route: vec![],
                item: None,
                pattern: kind_eq("None"),
                body: vec![Statement::SendDown {
                    component: None,
                    message: string_msg(),
                    after: None,
                }],
            }],
        )],
        instance("Parent", None, vec![]),
    );
    let mut world = World::start(empty).expect("start");
    world.inject(json!({"kind": "None"})).unwrap();
    world
        .run_until_idle()
        .expect("send down with no children is not an error");

    let named = scene_program(
        vec![
            idle(
                "Parent",
                vec![port("Child", "child")],
                vec![Handler {
                    kind: "handler".into(),
                    route: vec![],
                    item: None,
                    pattern: kind_eq("Down"),
                    body: vec![Statement::SendDown {
                        component: Some("Child".into()),
                        message: string_msg(),
                        after: None,
                    }],
                }],
            ),
            child.clone(),
        ],
        instance(
            "Parent",
            None,
            vec![instance("Child", Some("child"), vec![])],
        ),
    );
    let err = World::check(&named).expect_err("selector is rejected");
    assert!(
        err.message.contains("must not name a component"),
        "{}",
        err.message
    );

    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Missing"})).unwrap();
    let err = world.run_until_idle().expect_err("missing port fails");
    assert!(err.message.contains("unknown port missing"));
}

#[test]
// req:components-003 req:components-004
fn a_send_down_is_ignored_when_a_child_does_not_handle_it() {
    let mixed = kith::parse::parse_source(
        r#"
export Forest;
export Main;
component Deciduous {
  field kept: number = 0;
  start {
    on down @Season @Winter {
      kept -> 1;
    }
  }
}
component Evergreen {
  field kept: number = 0;
  start {
    on down @Drought {
      kept -> 1;
    }
  }
}
component Forest {
  start {
    on down @Go {
      send down @Season @Winter;
    }
  }
}
export scene Main {
  Forest() {
    Deciduous();
    Evergreen();
  }
}
"#,
    )
    .expect("parse mixed forest");
    let mut world = World::start(mixed).expect("start mixed");
    world.inject_document(kith::doc::symbol("Go")).unwrap();
    world.run_until_idle().expect("mixed forest succeeds");
    let root = world.root_id();
    let deciduous = world.children_of_kind(root, "Deciduous")[0];
    let evergreen = world.children_of_kind(root, "Evergreen")[0];
    assert_eq!(world.field(deciduous, "kept"), Some(&json!(1.0)));
    assert_eq!(world.field(evergreen, "kept"), Some(&json!(0.0)));

    let evergreens = kith::parse::parse_source(
        r#"
export Forest;
export Main;
component Evergreen {
  field kept: number = 0;
  start {
    on down @Drought {
      kept -> 1;
    }
  }
}
component Forest {
  start {
    on down @Go {
      send down @Season @Winter;
    }
  }
}
export scene Main {
  Forest() {
    Evergreen();
    Evergreen();
  }
}
"#,
    )
    .expect("parse evergreen forest");
    let mut world = World::start(evergreens).expect("start evergreens");
    world.inject_document(kith::doc::symbol("Go")).unwrap();
    world
        .run_until_idle()
        .expect("a forest of only evergreens succeeds");
    let root = world.root_id();
    let trees = world.children_of_kind(root, "Evergreen");
    assert_eq!(trees.len(), 2);
    assert!(trees
        .iter()
        .all(|id| world.field(*id, "kept") == Some(&json!(0.0))));
}

#[test]
// req:components-005
fn first_matching_handler_consumes_the_message() {
    let one = Component {
        kind: "component".into(),
        name: "One".into(),
        fulfills: vec![],
        fields: vec![Field {
            kind: "field".into(),
            name: "picked".into(),
            pattern: None,
            init: Some(json!({"kind": "number", "value": 0})),
            rules: None,
        }],
        ports: vec![],
        states: vec![State {
            kind: "state".into(),
            name: "Idle".into(),
            start: true,
            named: true,
            handlers: vec![
                Handler {
                    kind: "handler".into(),
                    route: vec![],
                    item: None,
                    pattern: json!({"kind": "any"}),
                    body: vec![Statement::Assign {
                        field: "picked".into(),
                        expression: json!({"kind": "number", "value": 1}),
                    }],
                },
                Handler {
                    kind: "handler".into(),
                    route: vec![],
                    item: None,
                    pattern: json!({"kind": "any"}),
                    body: vec![Statement::Assign {
                        field: "picked".into(),
                        expression: json!({"kind": "number", "value": 2}),
                    }],
                },
            ],
        }],
        attributes: vec![],
        metadata: Default::default(),
    };
    let program = scene_program(vec![one], instance("One", None, vec![]));
    let mut world = World::start(program).expect("start");
    world.inject(json!("go")).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "picked"), Some(&json!(1.0)));
}

#[test]
// req:components-006 req:components-017
fn ping_example_sets_heard_to_seven() {
    let mut missed = World::start(ping_program()).expect("start");
    let err = missed
        .inject(json!(["Ping", 7.0]))
        .and_then(|_| missed.run_until_idle())
        .expect_err("string Ping does not match @Ping");
    assert!(err.message.contains("unmatched"), "{}", err.message);

    let mut world = World::start(ping_program()).expect("start");
    world
        .inject_document(kith::doc::array([
            kith::doc::symbol("Ping"),
            kith::doc::number(7.0),
        ]))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "heard"), Some(&json!(7.0)));
}

#[test]
// req:components-008
fn else_matches_a_message_the_typed_handler_missed() {
    let program = kith::parse::parse_source(
        r#"
export ValidateOrder;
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
export scene Main { ValidateOrder(); }
"#,
    )
    .expect("parse else");
    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Nope"})).unwrap();
    world.run_until_idle().unwrap();
    let output = world.output(world.root_id()).expect("rejected");
    assert_eq!(output["kind"], json!("Rejected"));
}

#[test]
// req:components-010
fn else_complete_uses_field_shorthand() {
    let program = kith::parse::parse_source(
        r#"
export Summarize;
export Main;
component Summarize {
  field orderId: any = "o-1";
  field total: number = 0;
  start {
    on down { kind: "Item" } {
      total -> (add total 1);
    }
    else complete { kind: "Summarize" orderId total };
  }
}
export scene Main { Summarize(); }
"#,
    )
    .expect("parse else complete");
    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Item"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(!world.completed(world.root_id()));
    assert_eq!(world.field(world.root_id(), "total"), Some(&json!(1.0)));
    world.inject(json!({"kind": "Done"})).unwrap();
    world.run_until_idle().unwrap();
    let output = world.output(world.root_id()).expect("summary");
    assert_eq!(output["kind"], json!("Summarize"));
    assert_eq!(output["orderId"], json!("o-1"));
    assert_eq!(output["total"], json!(1.0));
}

#[test]
// req:components-009 req:components-011 req:dispatch-003 req:runtime-001
fn carrier_waits_for_mock_ship_then_completes() {
    let program = kith::parse::parse_source(
        r#"
export MockShip;
export Carrier;
export Main;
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
      (writeLine stdout { kind: "PickupRequested", item: item, index: index });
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
export scene Main {
  Carrier() {
    ship = MockShip();
  }
}
"#,
    )
    .expect("parse carrier");
    let mut world = World::start(program).expect("start");
    world
        .inject(json!({"kind": "Item", "item": "book", "index": 0}))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Shipping"));
    assert!(!world.completed(world.root_id()));
    assert_eq!(
        world.kind(world.child(world.root_id(), "ship").unwrap()),
        Some("MockShip")
    );
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("PickupRequested")));
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("InTransit")));
    world.run().unwrap();
    let output = world.output(world.root_id()).expect("shipped");
    assert_eq!(output["kind"], json!("Shipped"));
    assert_eq!(output["item"], json!("book"));
}

fn http_program() -> kith::ast::Program {
    kith::parse::parse_source(include_str!("../examples/health.kith")).expect("parse http.kith")
}

fn settle_http_request(world: &mut World) {
    world.run_until_idle().unwrap();
    assert!(world.fire_next_timer().unwrap(), "http timer");
    world.run_until_idle().unwrap();
}

fn health_cycle(world: &mut World) {
    assert!(world.fire_next_timer().unwrap(), "tick timer");
    settle_http_request(world);
}

#[test]
// req:runtime-002 req:components-012 req:dispatch-003 req:runtime-001 req:runtime-003 req:components-014 req:components-015 req:components-017
fn http_mock_waits_then_client_sends_up() {
    let mut world = World::start(http_program()).expect("start http");
    world.run_until_idle().unwrap();
    assert!(!world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Waiting"));
    let client = world.child(world.root_id(), "client").expect("client");
    assert_eq!(world.state(client), Some("Sending"));
    assert!(!world.completed(client));
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!(["Requested", "https://example.com"])));

    settle_http_request(&mut world);
    assert_eq!(world.state(world.root_id()), Some("Checking"));
    assert_eq!(world.state(client), Some("Idle"));
    assert!(!world.completed(world.root_id()));
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Indeterminate")));
}

#[test]
// req:components-013
fn complete_marks_done_without_changing_state() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on down any {
      complete { kind: "Done" };
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse box");
    let mut world = World::start(program).expect("start");
    world.inject(json!({"kind": "Go"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(world.completed(world.root_id()));
    assert_eq!(world.state(world.root_id()), Some("Start"));
    assert_eq!(
        world.output(world.root_id()),
        Some(&json!({"kind": "Done"}))
    );
    let err = world
        .inject(json!({"kind": "Again"}))
        .and_then(|_| world.run_until_idle())
        .expect_err("complete takes no further turns");
    assert!(err.message.contains("unmatched"));
}

#[test]
// req:components-013 req:runtime-002
fn http_stays_in_start_and_does_not_complete() {
    let mut world = World::start(http_program()).expect("start http");
    world.run_until_idle().unwrap();
    let client = world.child(world.root_id(), "client").expect("client");
    let http = world.child(client, "http").expect("http port");
    assert_eq!(world.state(http), Some("Start"));
    assert!(!world.completed(http));
    assert_eq!(world.state(client), Some("Sending"));
    assert_eq!(world.state(world.root_id()), Some("Waiting"));
}

#[test]
// req:components-012
fn http_parent_response_is_unmatched_down() {
    let mut world = World::start(http_program()).expect("start http");
    world.run_until_idle().unwrap();
    let client = world.child(world.root_id(), "client").expect("client");
    let err = world
        .send_document(
            client,
            kith::doc::array([
                kith::doc::symbol("Response"),
                kith::doc::number(200.0),
                kith::doc::string("ok"),
            ]),
        )
        .and_then(|_| world.run_until_idle())
        .expect_err("parent Response must not match on up");
    assert!(err.message.contains("unmatched"));
}

#[test]
// req:runtime-003 req:components-015 req:components-018
fn health_check_three_ok_statuses_are_not_unhealthy() {
    let mut world = World::start(http_program()).expect("start http");
    settle_http_request(&mut world);
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Indeterminate")));
    health_cycle(&mut world);
    health_cycle(&mut world);
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Healthy")));
    assert!(world
        .prints()
        .iter()
        .all(|value| value != &json!("Unhealthy")));
    assert_eq!(world.field(world.root_id(), "s3"), Some(&json!(200.0)));
}

#[test]
// req:runtime-003
fn health_check_prints_unhealthy_when_last_three_are_not_200() {
    let program = kith::parse::parse_source(
        r#"
export Http;
export Client;
export HealthCheck;
export Main;

component Http {
  start {
    on down "GET" url:any {
      send after 1 up "Response" 500 "no";
    }
  }
}

component Client {
  http: Http;
  start Idle {
    on down "Go" url:any {
      send to http "GET" url;
      goto Sending;
    }
  }
  state Sending {
    on up "Response" status:number body:any {
      send up "Done" status body;
      goto Idle;
    }
  }
}

component HealthCheck {
  field s1: number?;
  field s2: number?;
  field s3: number?;
  client: Client;
  start Checking {
    on init {
      send self "Tick";
    }
    on self "Tick" {
      send to client "Go" "https://example.com";
      goto Waiting;
    }
  }
  state Waiting {
    on up "Done" status:number body:any {
      s1 -> s2;
      s2 -> s3;
      s3 -> status;
      send self "Check" s1 s2 s3;
      goto Validating;
    }
  }
  state Validating {
    on self "Check" a:200 b:200 c:200 {
      (writeLine stdout "Healthy");
      send after 5 self "Tick";
      goto Checking;
    }
    on self "Check" a:(number & not 200) b:(number & not 200) c:(number & not 200) {
      (writeLine stdout "Unhealthy");
      send after 5 self "Tick";
      goto Checking;
    }
    else {
      (writeLine stdout "Indeterminate");
      send after 5 self "Tick";
      goto Checking;
    }
  }
}

export scene Main {
  HealthCheck() {
    client = Client() {
      http = Http();
    }
  }
}
"#,
    )
    .expect("parse unhealthy");
    let mut world = World::start(program).expect("start");
    settle_http_request(&mut world);
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Indeterminate")));
    health_cycle(&mut world);
    health_cycle(&mut world);
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Unhealthy")));
}

#[test]
// req:components-014 req:components-015 req:components-016
fn send_then_goto_matches_the_final_state() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start Home {
    on init {
      send self { kind: "Ping" };
      goto Away;
    }
    on self { kind: "Ping" } {
      (writeLine stdout { kind: "Home" });
    }
  }
  state Away {
    on self { kind: "Ping" } {
      (writeLine stdout { kind: "Away" });
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse send then goto");
    let mut world = World::start(program).expect("start");
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Away"));
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("Away")));
    assert!(world
        .prints()
        .iter()
        .all(|value| value["kind"] != json!("Home")));
}

#[test]
// req:components-016
fn check_rejects_goto_then_send() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start Home {
    on down any {
      goto Home;
      send self { kind: "Tick" };
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse goto then send");
    let err = World::check(&program).expect_err("goto must be last");
    assert!(err.message.contains("must be last"));
}

#[test]
// req:components-016
fn check_rejects_two_gotos_or_goto_and_complete() {
    let two_gotos = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start Home {
    on down any {
      goto Home;
      goto Home;
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse two gotos");
    let err = World::check(&two_gotos).expect_err("two gotos");
    assert!(err.message.contains("must be last"));

    let both = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start Home {
    on down any {
      goto Home;
      complete { kind: "Done" };
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse goto and complete");
    let err = World::check(&both).expect_err("goto and complete");
    assert!(err.message.contains("must be last"));
}

#[test]
// req:components-015
fn send_self_matches_unqualified_on_not_on_down() {
    let implied = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self { kind: "Tick" };
    }
    on down { kind: "Tick" } {
      (writeLine stdout { kind: "Down" });
    }
    on { kind: "Tick" } {
      (writeLine stdout { kind: "Implied" });
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse implied self");
    let mut world = World::start(implied).expect("start");
    world.run_until_idle().unwrap();
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("Implied")));
    assert!(world
        .prints()
        .iter()
        .all(|value| value["kind"] != json!("Down")));

    let down_only = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self { kind: "Tick" };
    }
    on down { kind: "Tick" } {
      (writeLine stdout { kind: "Down" });
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse down only");
    let mut world = World::start(down_only).expect("start");
    let err = world
        .run_until_idle()
        .expect_err("on down must not take send self");
    assert!(err.message.contains("unmatched self"));
}

#[test]
// req:components-012 req:components-015
fn on_up_or_self_matches_self_not_down() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self { kind: "Tick" };
    }
    on up or self { kind: "Tick" } {
      (writeLine stdout { kind: "Hit" });
    }
    on down { kind: "Tick" } {
      (writeLine stdout { kind: "Down" });
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse up or self");
    let mut world = World::start(program).expect("start");
    world.run_until_idle().unwrap();
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("Hit")));
    assert!(world
        .prints()
        .iter()
        .all(|value| value["kind"] != json!("Down")));
    world.inject(json!({"kind": "Tick"})).unwrap();
    world.run_until_idle().unwrap();
    assert!(world
        .prints()
        .iter()
        .any(|value| value["kind"] == json!("Down")));
}

#[test]
// req:components-012
fn check_rejects_duplicate_handler_route() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on down or down { kind: "Tick" } {}
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse duplicate route");
    let err = World::check(&program).expect_err("duplicate route");
    assert!(err.message.contains("duplicate route down"));
}

#[test]
// req:components-012
fn on_up_or_down_does_not_match_send_self() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self { kind: "Tick" };
    }
    on up or down { kind: "Tick" } {
      (writeLine stdout { kind: "Hit" });
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse up or down");
    let mut world = World::start(program).expect("start");
    let err = world
        .run_until_idle()
        .expect_err("up or down must not take send self");
    assert!(err.message.contains("unmatched self"));
}

#[test]
// req:components-017
fn send_sequence_matches_then_and_object_still_captures() {
    let sequence = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self "Check" 200 200 200;
    }
    on self "Check" a:200 b:200 c:200 {
      (writeLine stdout "Healthy");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse sequence");
    let mut world = World::start(sequence).expect("start sequence");
    world.run_until_idle().unwrap();
    assert!(world
        .prints()
        .iter()
        .any(|value| value == &json!("Healthy")));

    let object = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send self { kind: "Done" status: 200 };
    }
    on self v:{ kind: "Done" status: number } {
      (writeLine stdout v.status);
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse object capture");
    let mut world = World::start(object).expect("start object");
    world.run_until_idle().unwrap();
    assert!(world.prints().iter().any(|value| value == &json!(200.0)));

    let broken = r#"
export Child;
export Parent;
export Main;
component Child {
  start {
    on down @Listen host:string port:number {
      (writeLine stdout host);
      (writeLine stdout port);
    }
  }
}
component Parent {
  child: Child;
  start {
    on init {
      send to child @Listen
        (coalesce "127.0.0.1")
        (int (coalesce "3000"));
    }
  }
}
export scene Main {
  Parent() { child = Child(); }
}
"#;
    let program = kith::parse::parse_source(broken).expect("parse multiline listen");
    let parent = program.component("Parent").expect("Parent");
    let init = parent.states[0].handlers.iter().next().expect("init");
    match &init.body[0] {
        kith::ast::Statement::SendTo { message, .. } => {
            assert_eq!(message["kind"], "sequence");
            let items = message["items"].as_array().expect("items");
            assert_eq!(items.len(), 3);
            assert_eq!(items[0]["kind"], "symbol");
            assert_eq!(items[0]["name"], "Listen");
        }
        other => panic!("expected send, got {other:?}"),
    }
    let mut world = World::start(program).expect("start multiline listen");
    world.run_until_idle().unwrap();
    assert_eq!(world.prints()[0], json!("127.0.0.1"));
    assert_eq!(world.prints()[1], json!(3000.0));

    let string_name = broken.replace("on down @Listen", "on down \"Listen\"");
    let missed =
        World::start(kith::parse::parse_source(&string_name).expect("parse string listen"))
            .and_then(|mut world| world.run_until_idle())
            .expect_err("a string Listen does not match @Listen");
    assert!(missed.message.contains("unmatched"), "{}", missed.message);
}

#[test]
// req:components-018
fn assign_must_match_the_field_pattern() {
    let ok = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field s1: number?;
  start {
    on init {
      s1 -> 200;
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse number?");
    let mut world = World::start(ok).expect("start");
    world.run_until_idle().unwrap();
    assert_eq!(world.field(world.root_id(), "s1"), Some(&json!(200.0)));

    let bad = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field s1: number?;
  start {
    on init {
      s1 -> "no";
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse string assign");
    let err = World::start(bad)
        .and_then(|mut world| world.run_until_idle())
        .expect_err("string is not number?");
    assert!(err.message.contains("field s1 did not match"));

    let required = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field n: number;
  start {}
}
export scene Main { Box(); }
"#,
    )
    .expect("parse required number");
    let err = World::start(required)
        .map(|_| ())
        .expect_err("null is not number");
    assert!(err.message.contains("field n did not match"));

    let unknown = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      ghost -> 1;
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse unknown field");
    let err = World::start(unknown)
        .and_then(|mut world| world.run_until_idle())
        .expect_err("unknown field");
    assert!(err.message.contains("unknown field ghost"));
}

#[test]
// req:components-007 req:components-019 req:runtime-004
fn write_line_and_print_record_diagnostics() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      (writeLine stdout "hi");
      (print "Requested" "https://example.com");
      (write stdout "no newline");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse writeLine");
    let mut world = World::start(program).expect("start");
    world.run_until_idle().unwrap();
    assert_eq!(
        world.prints(),
        &[
            json!("hi"),
            json!(["Requested", "https://example.com"]),
            json!("no newline"),
        ]
    );
    assert!(!world.completed(world.root_id()));
}

#[test]
// req:components-019
fn check_rejects_io_and_async_in_assign_and_expr_stmt() {
    let assign_io = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field heard: any;
  start {
    on init {
      heard -> (writeLine stdout "n");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse assign io");
    let err = World::check(&assign_io).expect_err("assign writeLine");
    assert!(err.message.contains("same-turn I/O"));

    let init_io = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field heard: any = (writeLine stdout "n");
  start {
    on init {}
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse field init io");
    let err = World::check(&init_io).expect_err("field init writeLine");
    assert!(err.message.contains("same-turn I/O"));

    let assign_async = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  field heard: any;
  start {
    on init {
      heard -> (http_get "https://example.com");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse assign async");
    let err = World::check(&assign_async).expect_err("assign http_get");
    assert!(err.message.contains("async callee"));

    let expr_async = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      (http_get "https://example.com");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse expr async");
    let err = World::check(&expr_async).expect_err("expr http_get");
    assert!(err.message.contains("async callee"));
}

#[test]
// req:runtime-004
fn unknown_callee_fails_evaluation() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      (nope 1);
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse unknown callee");
    let err = World::start(program)
        .and_then(|mut world| world.run_until_idle())
        .expect_err("unknown callee");
    assert!(!err.message.is_empty());
}

#[test]
// req:runtime-005
fn http_get_result_matches_on_in_the_goto_state() {
    let program = kith::parse::parse_source(
        r#"
export Client;
export Main;
component Client {
  start Idle {
    on down "Go" url:any {
      send self (http_get url);
      goto Fetching;
    }
  }
  state Fetching {
    on { status: 200 url: any } {
      (writeLine stdout "ok");
      goto Idle;
    }
    else {
      (writeLine stdout "unknown");
      goto Idle;
    }
  }
}
export scene Main { Client(); }
"#,
    )
    .expect("parse http_get");
    let mut world = World::start(program).expect("start");
    world.inject(json!(["Go", "https://example.com"])).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Fetching"));
    assert!(world.fire_next_timer().unwrap());
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.prints(), &[json!("ok")]);
}

#[test]
// req:runtime-005 req:components-019
fn http_get_send_joins_and_goto_is_this_turn() {
    let program = kith::parse::parse_source(
        r#"
export Client;
export Main;
component Client {
  start Idle {
    on down "Go" url1:any url2:any {
      send self (http_get url1) (http_get url2);
      goto Fetching;
    }
  }
  state Fetching {
    on a:any b:any {
      (writeLine stdout a.status);
      (writeLine stdout b.url);
      goto Idle;
    }
  }
}
export scene Main { Client(); }
"#,
    )
    .expect("parse join");
    let mut world = World::start(program).expect("start");
    world
        .inject(json!(["Go", "https://a.example", "https://b.example"]))
        .unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Fetching"));
    assert!(world.fire_next_timer().unwrap(), "http_get join");
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Idle"));
    assert_eq!(world.prints(), &[json!(200.0), json!("https://b.example")]);
}

#[test]
// req:runtime-005
fn send_after_cannot_take_http_get() {
    let program = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Box {
  start {
    on init {
      send after 1 self (http_get "https://example.com");
    }
  }
}
export scene Main { Box(); }
"#,
    )
    .expect("parse send after async");
    let err = World::check(&program).expect_err("send after http_get");
    assert!(err.message.contains("send after"));
}

#[test]
// req:runtime-005
fn http_get_snapshot_restore_still_delivers() {
    let source = r#"
export Client;
export Main;
component Client {
  start Idle {
    on down "Go" url:any {
      send self (http_get url);
      goto Fetching;
    }
  }
  state Fetching {
    on { status: 200 url: any } {
      (writeLine stdout "ok");
      goto Idle;
    }
  }
}
export scene Main { Client(); }
"#;
    let program = kith::parse::parse_source(source).expect("parse http_get snapshot");
    let mut world = World::start(program.clone()).expect("start");
    world.inject(json!(["Go", "https://example.com"])).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(world.state(world.root_id()), Some("Fetching"));
    let snap = world.snapshot().expect("snapshot");
    let mut restored = World::restore(program, &snap).expect("restore");
    assert_eq!(restored.state(restored.root_id()), Some("Fetching"));
    assert!(restored.fire_next_timer().unwrap());
    restored.run_until_idle().unwrap();
    assert_eq!(restored.state(restored.root_id()), Some("Idle"));
    assert_eq!(restored.prints(), &[json!("ok")]);
}

#[test]
// req:components-027
fn send_to_an_array_field_offers_each_element() {
    let source = r#"
export Forest;
export Main;
component Tree {
  field kept: number = 0;
  start Awake {
    on down @Season @Summer {
      kept -> (add kept 1);
    }
    on down @Sleep {
      goto Asleep;
    }
  }
  state Asleep {}
}
component Quiet {
  field kept: number = 0;
  start {
    on down @Poke {
      kept -> (add kept 1);
    }
  }
}
component Leaf {
  start {
    on down @Up {
      send up "Tree" @Season @Summer;
    }
  }
}
component Forest {
  field trees: [Tree*] = [];
  field heard: number = 0;
  field bag: any = [];
  field note: number = 0;
  field one: any = null;
  child: Quiet;
  leaf: Leaf;

  start {
    on down @Go {
      send to trees @Season @Summer;
    }
    on down @Down {
      send down @Season @Summer;
    }
    on down @Miss {
      send to child @Season @Summer;
    }
    on down @Poke {
      send down @Poke;
    }
    on down @Bad {
      bag -> [1];
      send to bag @No;
    }
    on down @Num {
      heard -> 1;
      send to note @No;
    }
    on down @One {
      send to one @Season @Summer;
    }
    on down @OneMiss {
      send to one @Season @Summer;
    }
    on down @Filter {
      send to leaf @Up;
    }
    on up @Season @Summer {
      heard -> 1;
    }
  }
}
export scene Main {
  Forest() {
    child = Quiet();
    Quiet();
    leaf = Leaf();
  }
}
"#;
    let program = kith::parse::parse_source(source).expect("parse forest");
    let send = &program.component("Forest").expect("Forest").states[0].handlers[0].body[0];
    match send {
        kith::ast::Statement::SendTo { port, .. } => assert_eq!(port, "trees"),
        other => panic!("expected sendTo, got {other:?}"),
    }

    let start = |program: &kith::ast::Program| {
        let mut world = World::start(program.clone()).unwrap_or_else(|err| {
            let pattern = &program.component("Forest").unwrap().fields[0].pattern;
            panic!("start failed: {} pattern {pattern:?}", err.message);
        });
        world.run_until_idle().expect("init");
        world
    };
    let quiet_kept = |world: &World, root| {
        world
            .children_of_kind(root, "Quiet")
            .iter()
            .map(|id| world.field(*id, "kept").cloned())
            .collect::<Vec<_>>()
    };

    let mut empty = start(&program);
    let root = empty.root_id();
    empty.inject_document(kith::doc::symbol("Go")).unwrap();
    empty.run_until_idle().expect("empty array is success");
    assert_eq!(empty.field(root, "trees"), Some(&json!([])));
    assert!(empty.children_of_kind(root, "Tree").is_empty());
    assert!(empty.child(root, "child").is_some());
    assert!(empty.child(root, "trees").is_none());

    let mut world = start(&program);
    let root = world.root_id();
    let trees = world
        .hold_field_instances(root, "trees", &["Tree", "Tree"])
        .expect("hold trees");
    world.run_until_idle().expect("tree init");
    assert!(world.children_of_kind(root, "Tree").is_empty());
    world
        .send_document(trees[0], kith::doc::symbol("Sleep"))
        .unwrap();
    world.run_until_idle().expect("sleep");
    assert_eq!(world.state(trees[0]), Some("Asleep"));
    assert_eq!(world.state(trees[1]), Some("Awake"));
    world.inject_document(kith::doc::symbol("Go")).unwrap();
    world
        .run_until_idle()
        .expect("an element with no handler is ignored");
    assert_eq!(world.field(trees[0], "kept"), Some(&json!(0.0)));
    assert_eq!(world.field(trees[1], "kept"), Some(&json!(1.0)));
    assert!(world.children_of_kind(root, "Tree").is_empty());
    assert!(world.child(root, "child").is_some());
    assert!(quiet_kept(&world, root)
        .iter()
        .all(|kept| kept == &Some(json!(0.0))));

    let mut down = start(&program);
    let root = down.root_id();
    let trees = down
        .hold_field_instances(root, "trees", &["Tree", "Tree"])
        .expect("hold trees");
    down.run_until_idle().expect("tree init");
    down.inject_document(kith::doc::symbol("Down")).unwrap();
    down.run_until_idle()
        .expect("send down still ignores a child with no handler");
    assert_eq!(down.field(trees[0], "kept"), Some(&json!(0.0)));
    assert_eq!(down.field(trees[1], "kept"), Some(&json!(0.0)));
    down.inject_document(kith::doc::symbol("Poke")).unwrap();
    down.run_until_idle()
        .expect("send down reaches every direct child");
    assert_eq!(
        quiet_kept(&down, root),
        vec![Some(json!(1.0)), Some(json!(1.0))]
    );
    assert_eq!(down.field(trees[0], "kept"), Some(&json!(0.0)));

    let mut miss = start(&program);
    miss.inject_document(kith::doc::symbol("Miss")).unwrap();
    let err = miss
        .run_until_idle()
        .expect_err("send to one child still fails unmatched");
    assert!(err.message.contains("unmatched down"), "{}", err.message);
    assert!(err.message.contains("Quiet"), "{}", err.message);

    let mut bad = start(&program);
    bad.inject_document(kith::doc::symbol("Bad")).unwrap();
    let err = bad
        .run_until_idle()
        .expect_err("a non-instance element fails");
    assert!(
        err.message.contains("is not an instance"),
        "{}",
        err.message
    );
    assert_eq!(bad.field(bad.root_id(), "bag"), Some(&json!([])));

    let mut note = start(&program);
    note.inject_document(kith::doc::symbol("Num")).unwrap();
    let err = note
        .run_until_idle()
        .expect_err("a non-instance field value fails");
    assert!(
        err.message.contains("is not an instance"),
        "{}",
        err.message
    );
    assert!(!err.message.contains("is not an array"), "{}", err.message);
    assert_eq!(note.field(note.root_id(), "heard"), Some(&json!(0.0)));

    let mut one = start(&program);
    let root = one.root_id();
    let tree = one
        .hold_field_instance(root, "one", "Tree")
        .expect("hold one");
    one.run_until_idle().expect("one init");
    assert!(one.children_of_kind(root, "Tree").is_empty());
    assert!(one.child(root, "one").is_none());
    one.inject_document(kith::doc::symbol("One")).unwrap();
    one.run_until_idle()
        .expect("send to a non-array field sends to that value");
    assert_eq!(one.field(tree, "kept"), Some(&json!(1.0)));
    assert!(one.children_of_kind(root, "Tree").is_empty());

    let mut one_miss = start(&program);
    let root = one_miss.root_id();
    let tree = one_miss
        .hold_field_instance(root, "one", "Tree")
        .expect("hold one");
    one_miss.run_until_idle().expect("one init");
    one_miss
        .send_document(tree, kith::doc::symbol("Sleep"))
        .unwrap();
    one_miss.run_until_idle().expect("sleep one");
    one_miss
        .inject_document(kith::doc::symbol("OneMiss"))
        .unwrap();
    let err = one_miss
        .run_until_idle()
        .expect_err("one value with no handler fails");
    assert!(err.message.contains("unmatched down"), "{}", err.message);
    assert!(err.message.contains("Tree"), "{}", err.message);
    assert_eq!(one_miss.field(tree, "kept"), Some(&json!(0.0)));

    let mut filtered = start(&program);
    filtered
        .inject_document(kith::doc::symbol("Filter"))
        .unwrap();
    filtered.run_until_idle().expect("send up does not filter");
    assert_eq!(
        filtered.field(filtered.root_id(), "heard"),
        Some(&json!(0.0))
    );

    let selected = kith::parse::parse_source(
        r#"
export Forest;
export Main;
component Tree {
  start {}
}
component Forest {
  start {
    on down @Go {
      send down Tree @Season @Summer;
    }
  }
}
export scene Main { Forest(); }
"#,
    )
    .expect("parse selector");
    let err = World::check(&selected).expect_err("send down must not name a component");
    assert!(
        err.message.contains("must not name a component"),
        "{}",
        err.message
    );

    let both = kith::parse::parse_source(
        r#"
export Box;
export Main;
component Quiet {
  start {}
}
component Box {
  field child: number = 0;
  child: Quiet;
  start {}
}
export scene Main {
  Box() {
    child = Quiet();
  }
}
"#,
    )
    .expect("parse both");
    let err = World::check(&both).expect_err("field and port share a name");
    assert!(
        err.message.contains("both a field and a port"),
        "{}",
        err.message
    );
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
"#;

const PING_PARENT: &str = r#"
export component Box {
  field log: any = [];
  ping: Ping;
  start {
    on down @Go host:string {
      send to ping @Ping host;
    }
    on down @Poke {
      send to ping @Poke;
    }
    on up m:any {
      log -> [log m];
    }
  }
}
export scene Main {
  Box() {
    ping = NetPing();
  }
}
"#;

fn parse_program(source: &str) -> Program {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kith-contract-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("scratch");
    let path = dir.join("main.kith");
    std::fs::write(&path, source).expect("write");
    kith::parse::resolve_program(&path).expect("parse")
}

fn show_field(world: &World, name: &str) -> String {
    serde_json::to_string(world.field(world.root_id(), name).unwrap_or(&json!(null))).unwrap()
}

fn drive_ping(net: &str, messages: &[Doc]) -> Result<World, String> {
    let program = parse_program(&format!("{PING_CONTRACT}{net}{PING_PARENT}"));
    World::check(&program).map_err(|err| err.message)?;
    let mut world = World::start(program).map_err(|err| err.message)?;
    for message in messages {
        world
            .inject_document(message.clone())
            .map_err(|err| err.message)?;
        world.run_until_idle().map_err(|err| err.message)?;
    }
    Ok(world)
}

fn expect_failure(result: Result<World, String>, why: &str) -> String {
    match result {
        Ok(_) => panic!("{why}"),
        Err(message) => message,
    }
}

fn go(host: &str) -> Doc {
    doc::array([doc::symbol("Go"), doc::string(host)])
}

#[test]
// req:contracts-001
fn a_claimant_with_the_states_checks_and_starts() {
    let program = parse_program(&format!(
        "{PING_CONTRACT}{NET_PING}\nexport scene Main {{ NetPing(); }}"
    ));
    World::check(&program).expect("NetPing implements Ping");
    World::start(program).expect("start");
}

#[test]
// req:contracts-002
fn a_reply_must_match_the_current_phase() {
    let world = drive_ping(NET_PING, &[go("example.com")]).expect("a conforming exchange");
    let log = show_field(&world, "log");
    assert!(log.contains("example.com"), "{log}");
    assert!(
        log.find("Pong").expect("Pong") < log.find("Done").expect("Done"),
        "{log}"
    );

    let world = drive_ping(NET_PING, &[go("down")]).expect("the other way out of Working");
    let log = show_field(&world, "log");
    assert!(log.contains("Unreachable"), "{log}");
    assert!(!log.contains("Pong"), "{log}");

    let wrong_phase = NET_PING.replace("send up @Pong host 1;", "send up @Done host;");
    let err = expect_failure(
        drive_ping(&wrong_phase, &[go("example.com")]),
        "Done is not legal yet",
    );
    assert!(err.contains("NetPing"), "{err}");
    assert!(err.contains("Ping"), "{err}");
    assert!(err.contains("Working"), "{err}");

    let nope = NET_PING.replace("send up @Pong host 1;", "send up @Nope;");
    let err = expect_failure(
        drive_ping(&nope, &[go("example.com")]),
        "Nope is not in Ping",
    );
    assert!(err.contains("NetPing"), "{err}");
    assert!(err.contains("Ping"), "{err}");

    let ends_wrong = NET_PING.replace("goto Reported;", "goto Idle;").replace(
        "state Working {",
        "state Working {\n    on self @Never {\n      goto Reported;\n    }",
    );
    let err = expect_failure(
        drive_ping(&ends_wrong, &[go("example.com")]),
        "ended in the wrong state",
    );
    assert!(err.contains("NetPing"), "{err}");
    assert!(err.contains("Idle"), "{err}");
    assert!(err.contains("Ping"), "{err}");
    assert!(err.contains("Reported"), "{err}");

    let poke = doc::symbol("Poke");
    let open = NET_PING.replace(
        "start Idle {",
        "start Idle {\n    on down @Poke {\n      goto Idle;\n    }",
    );
    drive_ping(&open, &[poke.clone()]).expect("inbound outside the contract is delivered");

    let moves = NET_PING.replace(
        "start Idle {",
        "start Idle {\n    on down @Poke {\n      goto Working;\n    }",
    );
    let err = expect_failure(
        drive_ping(&moves, &[poke]),
        "an unnamed message moved the machine",
    );
    assert!(err.contains("NetPing"), "{err}");
    assert!(err.contains("Working"), "{err}");
    assert!(err.contains("Idle"), "{err}");
}

#[test]
// req:contracts-003 req:contracts-005
fn a_mock_records_silence_and_answers_record() {
    let source = format!(
        r#"
import "kith:mock" Mock;
{PING_CONTRACT}
export component Box {{
  field log: any = [];
  field record: any = null;
  ping: Ping;
  start {{
    on down @Send {{
      send to ping @Ping "example.com";
    }}
    on down @Ask {{
      send to ping @Record;
    }}
    on up @Record {{ messages }} {{
      record -> messages;
    }}
    on up m:any {{
      log -> [log m];
    }}
  }}
}}
export scene Main {{
  Box() {{
    ping = Mock(contract: Ping, expects: []);
  }}
}}
"#
    );
    let mut world = World::start(parse_program(&source)).unwrap();
    world.inject_document(kith::doc::symbol("Send")).unwrap();
    world
        .run_until_idle()
        .expect("unexpected ping does not fail");
    assert_eq!(show_field(&world, "log"), "[]");

    world.inject_document(kith::doc::symbol("Ask")).unwrap();
    world.run_until_idle().unwrap();
    let record = show_field(&world, "record");
    assert!(record.contains("Ping"), "{record}");
    assert!(record.contains("example.com"), "{record}");
    assert!(!record.contains("Record"), "{record}");

    world.inject_document(kith::doc::symbol("Ask")).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(show_field(&world, "record"), record);
}

#[test]
// req:contracts-004
fn each_message_consumes_one_expectation() {
    let source = format!(
        r#"
import "kith:mock" Mock;
{PING_CONTRACT}
export component Box {{
  field log: any = [];
  field record: any = null;
  ping: Ping;
  start {{
    on down @Send {{
      send to ping @Ping "example.com";
    }}
    on down @Ask {{
      send to ping @Record;
    }}
    on up @Record {{ messages }} {{
      record -> messages;
    }}
    on up m:any {{
      log -> [log m];
    }}
  }}
}}
export scene Main {{
  Box() {{
    ping = Mock(
      contract: Ping,
      expects: [
        @Ping host: string -> [],
        @Ping host: string -> [
          [@Pong, host, 1],
          [@Done, host]
        ],
        @Ping host: string -> [ [@Pong, host, 2] ]
      ]
    );
  }}
}}
"#
    );
    let mut world = World::start(parse_program(&source)).unwrap();
    let send = |world: &mut World| {
        world.inject_document(kith::doc::symbol("Send")).unwrap();
        world.run_until_idle().unwrap();
    };
    send(&mut world);
    assert_eq!(show_field(&world, "log"), "[]");
    send(&mut world);
    let second = show_field(&world, "log");
    assert!(second.contains("Pong"), "{second}");
    assert!(second.contains("Done"), "{second}");
    assert!(
        second.find("Pong").unwrap() < second.find("Done").unwrap(),
        "{second}"
    );
    assert!(
        second.contains("\"example.com\",1") || second.contains("\"example.com\",1.0"),
        "{second}"
    );
    send(&mut world);
    let third = show_field(&world, "log");
    assert!(
        third.contains("\"example.com\",2") || third.contains("\"example.com\",2.0"),
        "{third}"
    );
    let before = third.clone();
    send(&mut world);
    assert_eq!(show_field(&world, "log"), before);
    world.inject_document(kith::doc::symbol("Ask")).unwrap();
    world.run_until_idle().unwrap();
    let record = show_field(&world, "record");
    assert_eq!(record.matches("Ping").count(), 4, "{record}");

    let miss = format!(
        r#"
import "kith:mock" Mock;
{PING_CONTRACT}
export component Box {{
  field log: any = [];
  ping: Ping;
  start {{
    on down @Miss {{
      send to ping @Ping "example.com";
    }}
    on down @Hit {{
      send to ping @Ping "nope";
    }}
    on up m:any {{
      log -> [log m];
    }}
  }}
}}
export scene Main {{
  Box() {{
    ping = Mock(
      contract: Ping,
      expects: [
        @Ping host: "nope" -> [ [@Pong, host, 1] ]
      ]
    );
  }}
}}
"#
    );
    let mut world = World::start(parse_program(&miss)).unwrap();
    world.inject_document(kith::doc::symbol("Miss")).unwrap();
    world.run_until_idle().unwrap();
    assert_eq!(show_field(&world, "log"), "[]");
    world.inject_document(kith::doc::symbol("Hit")).unwrap();
    world.run_until_idle().unwrap();
    let hit = show_field(&world, "log");
    assert!(hit.contains("Pong"), "{hit}");
    assert!(hit.contains("nope"), "{hit}");
}

#[test]
// req:contracts-006
fn a_contract_port_accepts_a_claim() {
    let net = format!(
        r#"
{PING_CONTRACT}
{NET_PING}
export component Box {{
  ping: Ping;
  start {{}}
}}
export scene Main {{
  Box() {{
    ping = NetPing();
  }}
}}
"#
    );
    World::check(&parse_program(&net)).expect("NetPing claims Ping");

    let clock = format!(
        r#"
{PING_CONTRACT}
export component Clock {{
  start {{}}
}}
export component Box {{
  ping: Ping;
  start {{}}
}}
export scene Main {{
  Box() {{
    ping = Clock();
  }}
}}
"#
    );
    let err = World::check(&parse_program(&clock)).expect_err("Clock claims nothing");
    assert!(err.message.contains("Clock"), "{}", err.message);
    assert!(err.message.contains("Ping"), "{}", err.message);

    let mock = format!(
        r#"
import "kith:mock" Mock;
{PING_CONTRACT}
export component Box {{
  ping: Ping;
  start {{}}
}}
export scene Main {{
  Box() {{
    ping = Mock(contract: Ping, expects: []);
  }}
}}
"#
    );
    World::check(&parse_program(&mock)).expect("Mock claims Ping");

    let missing = mock.replace("contract: Ping, expects: []", "expects: []");
    let err = World::check(&parse_program(&missing)).expect_err("Mock omits contract");
    assert!(
        err.message.contains("Mock requires contract"),
        "{}",
        err.message
    );

    let named = mock.replace("contract: Ping", "contract: Box");
    let err = World::check(&parse_program(&named)).expect_err("Box is not a contract");
    assert!(err.message.contains("not a contract"), "{}", err.message);

    let component_port = r#"
export component NetPing {
  start {}
}
export component Other {
  start {}
}
export component Box {
  ping: NetPing;
  start {}
}
export scene Main {
  Box() {
    ping = Other();
  }
}
"#;
    let err = World::check(&parse_program(component_port)).expect_err("component port");
    assert!(err.message.contains("expects NetPing"), "{}", err.message);
}

#[test]
// req:contracts-007
fn a_mock_sends_its_script_and_does_not_enforce() {
    let source = format!(
        r#"
import "kith:mock" Mock;
{PING_CONTRACT}
export component Box {{
  field log: any = [];
  field record: any = null;
  ping: Ping;
  start {{
    on down @Send {{
      send to ping @Ping "example.com";
    }}
    on down @Ask {{
      send to ping @Record;
    }}
    on up @Record {{ messages }} {{
      record -> messages;
    }}
    on up m:any {{
      log -> [log m];
    }}
  }}
}}
export scene Main {{
  Box() {{
    ping = Mock(
      contract: Ping,
      expects: [
        @Ping host: string -> [ [@Done, host], [@Nope] ]
      ]
    );
  }}
}}
"#
    );
    World::check(&parse_program(&source)).expect("a mock has no states to implement");
    let mut world = World::start(parse_program(&source)).unwrap();
    world.inject_document(kith::doc::symbol("Send")).unwrap();
    world
        .run_until_idle()
        .expect("replies outside the contract do not fail");
    let log = show_field(&world, "log");
    assert!(log.contains("Done"), "{log}");
    assert!(log.contains("Nope"), "{log}");
    assert!(
        log.find("Done").unwrap() < log.find("Nope").unwrap(),
        "{log}"
    );

    world.inject_document(kith::doc::symbol("Ask")).unwrap();
    world.run_until_idle().unwrap();
    let record = show_field(&world, "record");
    assert!(record.contains("Ping"), "{record}");
    assert!(record.contains("example.com"), "{record}");
}

#[test]
// req:decorators-003
fn a_decorator_records_metadata_and_does_not_change_behavior() {
    let decorated = r#"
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
  field heard: number = 0;
  start {
    on down @Go n:number {
      heard -> n;
      complete 0;
    }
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
    let plain = r#"
export Box;
export Main;

component Box {
  field heard: number = 0;
  start {
    on down @Go n:number {
      heard -> n;
      complete 0;
    }
  }
}

export scene Main {
  Box()
}
"#;
    let prepared = World::prepare(parse_program(decorated)).expect("prepare");
    let box_component = prepared.component("Box").expect("Box");
    assert_eq!(
        box_component.metadata.get("Logged"),
        Some(&json!({ "kind": "logged" }))
    );
    assert_eq!(
        box_component.metadata.get("Tag"),
        Some(&json!({ "kind": "tag", "name": "net" }))
    );
    let ping = prepared.contract("Ping").expect("Ping");
    assert_eq!(
        ping.metadata.get("Tag"),
        Some(&json!({ "kind": "tag", "name": "protocol" }))
    );

    let mut decorated_world = World::start(parse_program(decorated)).unwrap();
    let mut plain_world = World::start(parse_program(plain)).unwrap();
    let go = kith::doc::array([kith::doc::symbol("Go"), kith::doc::number(7.0)]);
    decorated_world.inject_document(go.clone()).unwrap();
    plain_world.inject_document(go).unwrap();
    decorated_world.run_until_idle().unwrap();
    plain_world.run_until_idle().unwrap();
    assert_eq!(
        decorated_world.field(decorated_world.root_id(), "heard"),
        plain_world.field(plain_world.root_id(), "heard")
    );
    assert_eq!(
        decorated_world.field(decorated_world.root_id(), "heard"),
        Some(&json!(7.0))
    );
}

#[test]
// req:decorators-004
fn unknown_duplicate_and_colliding_decorators_fail_check() {
    let unknown = r#"
export Box;
export Main;

[Missing]
component Box {
  start {
    on any {}
  }
}

export scene Main {
  Box()
}
"#;
    let err = World::check(&parse_program(unknown))
        .expect_err("unknown decorator")
        .to_string();
    assert!(err.contains("unknown decorator Missing"), "{err}");

    let duplicate = r#"
export Logged;
export Box;
export Main;

decorator Logged = { kind: "logged" };

[Logged]
[Logged]
component Box {
  start {
    on any {}
  }
}

export scene Main {
  Box()
}
"#;
    let err = World::check(&parse_program(duplicate))
        .expect_err("duplicate decorator")
        .to_string();
    assert!(err.contains("duplicate decorator Logged"), "{err}");

    let collide_decorator = r#"
export Box;
export Main;

decorator Box = { kind: "x" };

component Box {
  start {
    on any {}
  }
}

export scene Main {
  Box()
}
"#;
    let err = World::check(&parse_program(collide_decorator))
        .expect_err("decorator collides with component")
        .to_string();
    assert!(err.contains("collides"), "{err}");

    let collide_component = r#"
export Logged;
export Main;

decorator Logged = { kind: "logged" };

component Logged {
  start {
    on any {}
  }
}

export scene Main {
  Logged()
}
"#;
    let err = World::check(&parse_program(collide_component))
        .expect_err("component collides with decorator")
        .to_string();
    assert!(err.contains("collides"), "{err}");
}

#[test]
// req:testing-001
fn test_scenes_are_discovered_from_metadata_after_prepare() {
    let source = r#"
import "kith:test" Test;

export Main;
export PingReplies;
export Box;

component Box {
  start {
    on init {
      complete { ok: true };
    }
  }
}

[Test]
export scene PingReplies {
  Box()
}

export scene Main {
  Box()
}
"#;
    let prepared = World::prepare(parse_program(source)).expect("prepare");
    let replies = prepared.scene("PingReplies").expect("PingReplies");
    assert!(
        replies.metadata.contains_key("Test"),
        "{:?}",
        replies.metadata
    );
    let main = prepared.scene("Main").expect("Main");
    assert!(!main.metadata.contains_key("Test"));
    let names: Vec<_> = prepared
        .test_scenes()
        .into_iter()
        .map(|scene| scene.name.as_str())
        .collect();
    assert_eq!(names, vec!["PingReplies"]);
    let source_text = source;
    assert!(source_text.contains("[Test]"));
    // Discovery is metadata-based: clearing attributes after prepare still finds Test.
    let mut cleared = prepared.clone();
    cleared.scenes[0].attributes.clear();
    assert!(cleared.scene("PingReplies").unwrap().is_test());
}

#[test]
// req:testing-002
fn unique_run_scene_ignores_test_scenes_and_rejects_parameterized_main() {
    let source = r#"
import "kith:test" Test;

export Main;
export One;
export Two;
export Box;

component Box {
  start {
    on init {
      complete { ok: true };
    }
  }
}

[Test]
export scene One {
  Box()
}

[Test]
export scene Two {
  Box()
}

export scene Main {
  Box()
}
"#;
    World::check(&parse_program(source)).expect("one Main beside tests");

    let two_mains = r#"
import "kith:test" Test;
export Main;
export Other;
export Box;
component Box { start { on any {} } }
[Test]
export scene Case { Box() }
export scene Main { Box() }
export scene Other { Box() }
"#;
    let err = World::check(&parse_program(two_mains))
        .expect_err("two non-test scenes")
        .to_string();
    assert!(err.contains("more than one scene"), "{err}");

    let parameterized_main = r#"
export Main;
export Box;
component Box { start { on any {} } }
export scene Main(box: Box) {
  box {}
}
"#;
    let err = World::check(&parse_program(parameterized_main))
        .expect_err("parameterized Main")
        .to_string();
    assert!(
        err.contains("takes parameters") || err.contains("only test scenes"),
        "{err}"
    );
}

#[test]
// req:testing-004
fn use_requires_fixtures_and_rejects_placing_module_scoped_children() {
    let good = r#"
import "kith:test" Test Fixture Scope Use;

export Main;
export PingDouble;
export DriveGo;
export One;
export Two;

[Fixture]
[Scope @Module]
component PingDouble {
  start { on any {} }
}

[Fixture]
[Scope @Space]
component DriveGo {
  sut: Box;
  start { on any {} }
}

component Box {
  ping: PingDouble;
  start { on any {} }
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
"#;
    World::check(&parse_program(good)).expect("valid Use wiring");

    let not_fixture = r#"
import "kith:test" Test Use;
export Main;
export Box;
export Case;
component Box { start { on any {} } }
[Test]
[Use Box]
export scene Case(box: Box) { box {} }
export scene Main { Box() }
"#;
    let err = World::check(&parse_program(not_fixture))
        .expect_err("Use non-fixture")
        .to_string();
    assert!(err.contains("not a Fixture"), "{err}");

    let place_module = r#"
import "kith:test" Test Fixture Scope Use;
export Main;
export Child;
export PingDouble;
export Case;
component Child { start { on any {} } }
[Fixture]
[Scope @Module]
component PingDouble { child: Child; start { on any {} } }
[Test]
[Use PingDouble]
export scene Case(ping: PingDouble) {
  ping {
    child = Child();
  }
}
export scene Main {
  PingDouble() { child = Child(); }
}
"#;
    let err = World::check(&parse_program(place_module))
        .expect_err("place children on module fixture")
        .to_string();
    assert!(
        err.contains("module-scoped") || err.contains("cannot place"),
        "{err}"
    );
}

#[test]
// req:testing-004
fn fixture_runner_shares_module_and_isolates_space() {
    let source = r#"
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
"#;
    let mut world = World::test_host(parse_program(source)).expect("host");
    world.run_test_space("One").expect("space One");
    world.finish_test_space(5_000).expect("One passes");
    world.run_test_space("Two").expect("space Two");
    let root = world.root_id();
    // Drain without teardown so we can read the completion payload.
    loop {
        world.run_until_idle().unwrap();
        if world.completed(root) {
            break;
        }
        if !world.fire_next_timer().unwrap() {
            break;
        }
    }
    assert_eq!(
        world.completion(root),
        Some(&json!({ "ok": true, "hits": 2.0 })),
        "module-scoped PingDouble must accumulate across spaces"
    );
    world.finish_test_space(5_000).expect("Two passes");
}
