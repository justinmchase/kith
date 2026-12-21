use kith::doc::{self, Doc};
use kith::parse::resolve_program;
use kith::World;
use serde_json::{json, Value as Json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn scratch(source: &str) -> PathBuf {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kith-reflect-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kith"), source).unwrap();
    dir
}

fn load(source: &str) -> kith::ast::Program {
    resolve_program(&scratch(source).join("main.kith")).expect("resolve")
}

fn start(source: &str) -> World {
    let mut world = World::start(load(source)).expect("start");
    world.run_until_idle().expect("init");
    world
}

fn ping(world: &mut World, n: f64) {
    world
        .inject_document(doc::array([doc::symbol("Ping"), doc::number(n)]))
        .unwrap();
    world.run_until_idle().unwrap();
}

fn send(world: &mut World, message: Doc) {
    world.inject_document(message).unwrap();
    world.run_until_idle().unwrap();
}

fn fail_send(world: &mut World, message: Doc) -> String {
    world.inject_document(message).unwrap();
    world.run_until_idle().expect_err("turn").message
}

fn completion(world: &World) -> Json {
    world
        .completion(world.root_id())
        .cloned()
        .unwrap_or(Json::Null)
}

const PARENT_REFLECTS_CHILD: &str = r#"
decorator Tag<name: string> = { kind: "tag", name: name };

[Tag "worker"]
component Child {
  start {
    on down @Ping n:number {
      send up @Pong n;
    }
  }
}

component Ping {
  field heard: number = 0;
  field childKind: string = "";
  field childTag: string = "";
  field childPort: string = "";
  field childState: string = "";
  field navKind: string = "";
  field emptyPorts: boolean = false;
  child: Child;

  start {
    on down @Ping n:number {
      childKind -> (reflect child).kind;
      childTag -> (reflect child).metadata.Tag.name;
      childPort -> (reflect child).port;
      childState -> (at (reflect child).states 0);
      navKind -> (reflect (child this "child")).kind;
      emptyPorts -> (eq (length (reflect child).ports) 0);
      send to child @Ping n;
    }
    on up @Pong n:number {
      heard -> n;
      complete { childKind, childTag, childPort, childState, navKind, emptyPorts, heard };
    }
  }
}

export scene Main {
  Ping() {
    child = Child();
  }
}
"#;

const CHILD_REFLECTS_PARENT: &str = r#"
decorator Tag<name: string> = { kind: "tag", name: name };

component Child {
  field parentKind: string = "";
  field parentTag: string = "";
  field parentPort: string = "";
  field parentState: string = "";
  field parentFill: any = null;
  field selfPort: string = "";
  field initKind: string = "";

  start {
    on init {
      initKind -> (reflect parent).kind;
    }
    on down @Ping n:number {
      parentKind -> (reflect parent).kind;
      parentTag -> (reflect parent).metadata.Tag.name;
      parentPort -> (at (reflect parent).ports 0).name;
      parentState -> (at (reflect parent).states 0);
      parentFill -> (reflect parent).port;
      selfPort -> (reflect this).port;
      send up @Seen parentKind parentTag parentPort parentState parentFill selfPort initKind n;
    }
  }
}

[Tag "root"]
component Ping {
  child: Child;

  start {
    on down @Ping n:number {
      send to child @Ping n;
    }
    on up @Seen parentKind:string parentTag:string parentPort:string parentState:string parentFill:any selfPort:string initKind:string n:number {
      complete { parentKind, parentTag, parentPort, parentState, parentFill, selfPort, initKind, n };
    }
  }
}

export scene Main {
  Ping() {
    child = Child();
  }
}
"#;

const THIS_SNAPSHOT: &str = r#"
decorator Tag<name: string> = { kind: "tag", name: name };

component Child {
  start {
    on down @Ping n:number {
      send up @Pong n;
    }
  }
}

[Tag "root"]
component Ping {
  field kindName: string = "";
  field tagKind: string = "";
  field declaredPort: string = "";
  field startName: string = "";
  field heard: number = 0;
  child: Child;

  start {
    on down @Inspect {
      kindName -> (reflect this).kind;
      tagKind -> (reflect this).metadata.Tag.kind;
      declaredPort -> (at (reflect this).ports 0).name;
      startName -> (at (reflect this).states 0);
      send to child @Ping 1;
    }
    on up @Pong n:number {
      heard -> n;
      complete { kindName, tagKind, declaredPort, startName, heard };
    }
  }
}

export scene Main {
  Ping() {
    child = Child();
  }
}
"#;

const NAVIGATE: &str = r#"
component Leaf {
  start {
    on down @Ping n:number {
      send up @Pong n;
    }
  }
}

component Child {
  leaf: Leaf;

  start {
    on down @Ping n:number {
      send to leaf @Ping n;
    }
    on up @Pong n:number {
      send up @Pong n;
    }
  }
}

component Ping {
  field leafKind: string = "";
  field childPortDecl: string = "";
  field childPorts: number = 0;
  field kids: number = 0;
  field childKids: number = 0;
  field leafKids: number = 0;
  field rootParent: any = false;
  child: Child;

  start {
    on down @Inspect {
      leafKind -> (reflect (child child "leaf")).kind;
      childPortDecl -> (at (reflect child).ports 0).name;
      childKids -> (length (children child));
      kids -> (length (children this));
      leafKids -> (length (children (child child "leaf")));
      rootParent -> (parent this);
      complete {
        leafKind, childPortDecl, childKids, kids, leafKids, rootParent,
        childHoldKind: (reflect (at (children this) 0)).kind,
        leafHoldKind: (reflect (at (children child) 0)).kind,
        childHasId: (has (at (children this) 0) "id"),
        leafHasId: (has (at (children child) 0) "id")
      };
    }
  }
}

export scene Main {
  Ping() {
    child = Child() {
      leaf = Leaf();
    };
  }
}
"#;

const SNAPSHOT_OMITS_CHILDREN: &str = r#"
component Leaf {
  start {}
}

component Child {
  field n: number = 0;
  leaf: Leaf;
  start {}
}

component Ping {
  child: Child;
  start {
    on down @Inspect {
      complete (reflect child);
    }
  }
}

export scene Main {
  Ping() {
    child = Child() {
      leaf = Leaf();
    };
  }
}
"#;

const FIELD_HOLD: &str = r#"
component One {
  field back: any = null;
  start {
    on down @Link {
      back -> parent;
      send up @Linked;
    }
  }
}

component Box {
  field one: any = null;
  start {
    on down @See {
      send to one @Link;
    }
    on up @Linked {
      complete {
        heldKind: (reflect one).kind,
        holderKind: (reflect (reflect one).fields.back).kind,
        heldKids: (length (children one)),
        heldPort: (reflect one).port
      };
    }
  }
}

export scene Main {
  Box()
}
"#;

const SCOPED_AND_GOTO: &str = r#"
component Probe {
  field total: number = 0;
  field note: number = 1 {
    in Open write
  }
  field idleHasNote: boolean = true;
  start Idle {
    on down @Peek {
      idleHasNote -> (has (reflect this).fields "note");
      goto Open;
    }
  }
  state Open {
    on down @See {
      complete {
        state: (reflect this).state,
        first: (at (reflect this).states 0),
        second: (at (reflect this).states 1),
        hasNote: (eq (reflect this).fields.note 1),
        idleHasNote
      };
    }
  }
}
export scene Main { Probe() }
"#;

const LIVE_READS: &str = r#"
component Probe {
  field n: number = 0;
  field first: number = 0;
  field second: number = 0;
  start {
    on down @Bump {
      first -> (reflect this).fields.n;
      n -> 1;
      second -> (reflect this).fields.n;
      complete { first, second, n };
    }
  }
}

export scene Main { Probe() }
"#;

const LIVE_READS_LATER: &str = r#"
component Probe {
  field n: number = 0;
  start {
    on down @Bump {
      n -> 1;
      send self @Read;
    }
    on self @Read {
      complete { n: (reflect this).fields.n, state: (reflect this).state };
    }
  }
}

export scene Main { Probe() }
"#;

const ROOT_PARENT: &str = r#"
component Probe {
  start {
    on down @See {
      complete { parentIsNull: (eq parent null), navNull: (eq (parent this) null) };
    }
    on down @Bad {
      complete (reflect parent);
    }
  }
}

export scene Main { Probe() }
"#;

const BAD_REFLECT: &str = r#"
component Probe {
  start {
    on down @Number {
      complete (reflect 1);
    }
    on down @Null {
      complete (reflect null);
    }
    on down @Port {
      complete (child this "missing");
    }
  }
}

export scene Main { Probe() }
"#;

const NO_IMPORT: &str = r#"
component Probe {
  start {
    on down @See {
      complete { kind: (reflect this).kind, imported: false };
    }
  }
}

export scene Main { Probe() }
"#;

const ON_INIT_PARENT: &str = r#"
component Child {
  field initParent: string = "";
  start {
    on init {
      initParent -> (reflect parent).kind;
      send up @Ready initParent;
    }
  }
}

component Ping {
  child: Child;
  start {
    on up @Ready name:string {
      complete { initParent: name };
    }
  }
}

export scene Main {
  Ping() {
    child = Child();
  }
}
"#;

const RESERVED_FIELD: &str = r#"
component Probe {
  field this: number = 0;
  start {}
}
export scene Main { Probe() }
"#;

const RESERVED_PORT: &str = r#"
component Kid { start {} }
component Probe {
  parent: Kid;
  start {}
}
export scene Main {
  Probe() { parent = Kid(); }
}
"#;

const HANDLER_ROUTES: &str = r#"
component Kid {
  start {}
}

component Probe {
  field fromDown: string = "";
  field fromSelf: string = "";
  field fromElse: string = "";
  field parentDown: boolean = false;
  field parentSelf: boolean = false;
  field parentElse: boolean = false;
  field kidDown: string = "";
  field kidSelf: string = "";
  field kidElse: string = "";
  kid: Kid;
  start {
    on down @Down {
      fromDown -> (reflect this).kind;
      parentDown -> (eq parent null);
      kidDown -> (reflect kid).kind;
      send self @Self;
    }
    on self @Self {
      fromSelf -> (reflect this).kind;
      parentSelf -> (eq parent null);
      kidSelf -> (reflect kid).kind;
      send self @Other;
    }
    else {
      fromElse -> (reflect this).kind;
      parentElse -> (eq parent null);
      kidElse -> (reflect kid).kind;
      complete {
        fromDown, fromSelf, fromElse,
        parentDown, parentSelf, parentElse,
        kidDown, kidSelf, kidElse
      };
    }
  }
}

export scene Main {
  Probe() {
    kid = Kid();
  }
}
"#;

const ON_UP_AND_UNQUALIFIED: &str = r#"
component Kid {
  start {
    on down @Ping {
      send up @Pong;
    }
  }
}

component Probe {
  kid: Kid;
  start {
    on down @Go {
      send to kid @Ping;
    }
    on up @Pong {
      complete {
        upKind: (reflect this).kind,
        upParentNull: (eq parent null),
        upKidKind: (reflect kid).kind,
        upKidPort: (reflect kid).port,
        upNavKind: (reflect (child this "kid")).kind
      };
    }
  }
}

export scene Main {
  Probe() {
    kid = Kid();
  }
}
"#;

const UNQUALIFIED: &str = r#"
component Kid {
  start {}
}

component Probe {
  kid: Kid;
  start {
    on @See {
      complete {
        kind: (reflect this).kind,
        parentNull: (eq parent null),
        kidKind: (reflect kid).kind,
        navKind: (reflect (child this "kid")).kind
      };
    }
  }
}

export scene Main {
  Probe() {
    kid = Kid();
  }
}
"#;

const FIELD_INIT_THIS: &str = r#"
component Probe {
  field who: any = this;
  start {}
}
export scene Main { Probe() }
"#;

const SNAPSHOT_CLAIM: &str = r#"
contract Ping {
  start Idle {
    in @Ping -> Idle;
  }
}

decorator Empty = null;

[Empty]
component Kid fulfills Ping {
  start Idle {
    on down @Ping {
      complete;
    }
  }
}

component Probe {
  kid: Kid;
  start {
    on down @See {
      send to kid @Ping;
      send self @Read;
    }
    on self @Read {
      complete {
        fulfills: (reflect kid).fulfills,
        completed: (reflect kid).completed,
        empty: (reflect kid).metadata.Empty,
        hasEmpty: (has (reflect kid).metadata "Empty")
      };
    }
  }
}

export scene Main {
  Probe() {
    kid = Kid();
  }
}
"#;

const NAMED_ONLY: &str = r#"
component Leaf {
  field secret: number = 9;
  start {}
}

component Child {
  leaf: Leaf;
  start {}
}

component Probe {
  child: Child;
  start {
    on down @Walk {
      complete {
        secret: (reflect (child child "leaf")).fields.secret,
        kind: (reflect (child child "leaf")).kind
      };
    }
    on down @ForgeLeaf {
      complete (reflect { kind: (symbol "kith.instance"), id: 3 });
    }
    on down @ForgeChild {
      complete (reflect { kind: (symbol "kith.instance"), id: 2 });
    }
    on down @Hold {
      complete {
        hasId: (has this "id"),
        childHasId: (has child "id"),
        hasSeal: (has this "seal"),
        childHasSeal: (has child "seal")
      };
    }
    on down @Show {
      complete this;
    }
    on down @ReadId {
      complete this.id;
    }
    on down @ReadSeal {
      complete this.seal;
    }
    on down @ForgeSeal {
      complete (reflect {
        kind: (symbol "kith.instance"),
        seal: "d9a0dc1bdfefe2be"
      });
    }
    on down @ForgeThisSeal {
      complete (reflect {
        kind: (symbol "kith.instance"),
        seal: "cde74c414be8b8ac"
      });
    }
  }
}

export scene Main {
  Probe() {
    child = Child() {
      leaf = Leaf();
    };
  }
}
"#;

const UNNAMED_CHILD: &str = r#"
component Kid {
  field secret: number = 4;
  start {}
}

component Probe {
  start {
    on down @Forge {
      complete (reflect { kind: (symbol "kith.instance"), id: 2 });
    }
    on down @ForgeSeal {
      complete (reflect {
        kind: (symbol "kith.instance"),
        seal: "d9a0dc1bdfefe2be"
      });
    }
    on down @Kids {
      complete {
        count: (length (children this)),
        kind: (reflect (at (children this) 0)).kind,
        secret: (reflect (at (children this) 0)).fields.secret,
        unnamedPort: (reflect (at (children this) 0)).port
      };
    }
  }
}

export scene Main { Probe() }
"#;

const BYTE_HOLD: &str = r#"
import "kith:data" Bytes bytes byte_at byte_length bytes_slice;
import "kith:encoding" hex_encode;
import "kith:crypto" sha256_bytes;

component Leaf {
  field secret: number = 9;
  start {}
}

component Child {
  leaf: Leaf;
  start {}
}

component One {
  start {}
}

component Probe {
  field one: any = null;
  field raw: Bytes = (bytes []);
  child: Child;
  start {
    on down @Len {
      complete (byte_length this);
    }
    on down @At {
      complete (byte_at this 0);
    }
    on down @Slice {
      complete (bytes_slice this 0 27);
    }
    on down @LenChild {
      complete (byte_length child);
    }
    on down @AtChild {
      complete (byte_at child 0);
    }
    on down @SliceChild {
      complete (bytes_slice child 0 27);
    }
    on down @LenLeaf {
      complete (byte_length (child child "leaf"));
    }
    on down @SliceLeaf {
      complete (bytes_slice (child child "leaf") 0 27);
    }
    on down @LenField {
      complete (byte_length one);
    }
    on down @SliceField {
      complete (bytes_slice one 0 27);
    }
    on down @ReflectSlice {
      complete (reflect (bytes_slice this 0 27));
    }
    on down @ReflectChildSlice {
      complete (reflect (bytes_slice child 0 27));
    }
    on down @ReflectLeafSlice {
      complete (reflect (bytes_slice (child child "leaf") 0 27));
    }
    on down @ReflectFieldSlice {
      complete (reflect (bytes_slice one 0 27));
    }
    on down @Rebuild {
      complete (reflect (bytes [
        (byte_at this 0) (byte_at this 1) (byte_at this 2)
        (byte_at this 3) (byte_at this 4) (byte_at this 5)
        (byte_at this 6) (byte_at this 7) (byte_at this 8)
        (byte_at this 9) (byte_at this 10) (byte_at this 11)
        (byte_at this 12) (byte_at this 13) (byte_at this 14)
        (byte_at this 15) (byte_at this 16) (byte_at this 17)
        (byte_at this 18) (byte_at this 19) (byte_at this 20)
        (byte_at this 21) (byte_at this 22) (byte_at this 23)
        (byte_at this 24) (byte_at this 25) (byte_at this 26)
      ]));
    }
    on down @Print {
      (print this);
      complete true;
    }
    on down @StoreBytes {
      raw -> this;
      complete true;
    }
    on down @Hex {
      complete (hex_encode this);
    }
    on down @Sha {
      complete (sha256_bytes this);
    }
    on down @Kind {
      complete {
        thisKind: (reflect this).kind,
        childKind: (reflect child).kind,
        leafKind: (reflect (child child "leaf")).kind,
        fieldKind: (reflect one).kind
      };
    }
  }
}

export scene Main {
  Probe() {
    child = Child() {
      leaf = Leaf();
    };
  }
}
"#;

const BYTE_UNNAMED: &str = r#"
import "kith:data" byte_at byte_length bytes_slice;

component Kid {
  field secret: number = 4;
  start {}
}

component Probe {
  start {
    on down @Len {
      complete (byte_length (at (children this) 0));
    }
    on down @At {
      complete (byte_at (at (children this) 0) 0);
    }
    on down @Slice {
      complete (reflect (bytes_slice (at (children this) 0) 0 27));
    }
    on down @Kids {
      complete (reflect (at (children this) 0)).kind;
    }
  }
}

export scene Main { Probe() }
"#;

#[test]
// req:reflection-001 req:reflection-003
fn parent_handler_reflects_child_without_import() {
    let mut world = start(PARENT_REFLECTS_CHILD);
    ping(&mut world, 7.0);
    assert_eq!(
        completion(&world),
        json!({
            "childKind": "Child",
            "childTag": "worker",
            "childPort": "child",
            "childState": "Start",
            "navKind": "Child",
            "emptyPorts": true,
            "heard": 7.0
        })
    );
}

#[test]
// req:reflection-001
fn reflect_needs_no_import_and_rejects_non_instances() {
    let mut world = start(NO_IMPORT);
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({ "kind": "Probe", "imported": false })
    );

    let mut bad = start(BAD_REFLECT);
    let number = fail_send(&mut bad, doc::symbol("Number"));
    assert!(number.contains("instance"), "{number}");

    let mut bad = start(BAD_REFLECT);
    let null = fail_send(&mut bad, doc::symbol("Null"));
    assert!(null.contains("instance"), "{null}");

    let mut bad = start(BAD_REFLECT);
    let port = fail_send(&mut bad, doc::symbol("Port"));
    assert!(port.contains("unknown port"), "{port}");
}

#[test]
// req:reflection-002 req:reflection-004
fn child_handler_reflects_parent_including_init() {
    let mut world = start(CHILD_REFLECTS_PARENT);
    ping(&mut world, 7.0);
    assert_eq!(
        completion(&world),
        json!({
            "parentKind": "Ping",
            "parentTag": "root",
            "parentPort": "child",
            "parentState": "Start",
            "parentFill": null,
            "selfPort": "child",
            "initKind": "Ping",
            "n": 7.0
        })
    );

    let world = start(ON_INIT_PARENT);
    assert_eq!(completion(&world), json!({ "initParent": "Ping" }));
}

#[test]
// req:reflection-002
fn every_handler_route_sees_this() {
    let mut world = start(HANDLER_ROUTES);
    send(&mut world, doc::symbol("Down"));
    assert_eq!(
        completion(&world),
        json!({
            "fromDown": "Probe",
            "fromSelf": "Probe",
            "fromElse": "Probe",
            "parentDown": true,
            "parentSelf": true,
            "parentElse": true,
            "kidDown": "Kid",
            "kidSelf": "Kid",
            "kidElse": "Kid"
        })
    );
}

#[test]
// req:reflection-004
fn root_parent_is_null_and_reflect_parent_fails() {
    let mut world = start(ROOT_PARENT);
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({ "parentIsNull": true, "navNull": true })
    );

    let mut world = start(ROOT_PARENT);
    let err = fail_send(&mut world, doc::symbol("Bad"));
    assert!(err.contains("instance"), "{err}");
}

#[test]
// req:reflection-005
fn this_snapshot_reads_metadata_ports_and_states() {
    let mut world = start(THIS_SNAPSHOT);
    send(&mut world, doc::symbol("Inspect"));
    assert_eq!(
        completion(&world),
        json!({
            "kindName": "Ping",
            "tagKind": "tag",
            "declaredPort": "child",
            "startName": "Start",
            "heard": 1.0
        })
    );
}

#[test]
// req:reflection-005
fn snapshot_omits_children_and_keeps_live_fields() {
    let mut world = start(SNAPSHOT_OMITS_CHILDREN);
    send(&mut world, doc::symbol("Inspect"));
    let snap = completion(&world);
    assert_eq!(snap["kind"], json!("Child"));
    assert_eq!(snap["state"], json!("Start"));
    assert_eq!(snap["states"], json!(["Start"]));
    assert_eq!(snap["completed"], json!(false));
    assert_eq!(snap["port"], json!("child"));
    assert_eq!(snap["fields"]["n"], json!(0.0));
    assert_eq!(snap["fulfills"], json!([]));
    assert_eq!(snap["metadata"], json!({}));
    assert_eq!(
        snap["ports"],
        json!([{ "name": "leaf", "component": "Leaf" }])
    );
    assert!(snap.get("children").is_none(), "{snap}");
    assert!(snap.get("parent").is_none(), "{snap}");
    assert!(snap.get("id").is_none(), "{snap}");
}

#[test]
// req:reflection-006
fn navigation_is_one_hop() {
    let mut world = start(NAVIGATE);
    send(&mut world, doc::symbol("Inspect"));
    assert_eq!(
        completion(&world),
        json!({
            "leafKind": "Leaf",
            "childPortDecl": "leaf",
            "childKids": 1.0,
            "kids": 1.0,
            "leafKids": 0.0,
            "rootParent": null,
            "childHoldKind": "Child",
            "leafHoldKind": "Leaf",
            "childHasId": false,
            "leafHasId": false
        })
    );
}

#[test]
// req:reflection-007
fn field_hold_cycle_is_not_expanded() {
    let mut world = start(FIELD_HOLD);
    let root = world.root_id();
    world.hold_field_instance(root, "one", "One").expect("hold");
    world.run_until_idle().unwrap();
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({
            "heldKind": "One",
            "holderKind": "Box",
            "heldKids": 0.0,
            "heldPort": null
        })
    );
}

#[test]
// req:reflection-008
fn check_rejects_this_and_parent_names() {
    let field = World::check(&load(RESERVED_FIELD))
        .expect_err("field this")
        .to_string();
    assert!(field.contains("reserved"), "{field}");
    let port = World::check(&load(RESERVED_PORT))
        .expect_err("port parent")
        .to_string();
    assert!(port.contains("reserved"), "{port}");
}

#[test]
// req:reflection-005
fn snapshot_hides_out_of_scope_fields_and_keeps_declared_states() {
    let mut world = start(SCOPED_AND_GOTO);
    send(&mut world, doc::symbol("Peek"));
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({
            "state": "Open",
            "first": "Idle",
            "second": "Open",
            "hasNote": true,
            "idleHasNote": false
        })
    );
}

#[test]
// req:reflection-009
fn live_reads_are_not_cached_inside_one_handler() {
    let mut world = start(LIVE_READS);
    send(&mut world, doc::symbol("Bump"));
    assert_eq!(
        completion(&world),
        json!({ "first": 0.0, "second": 1.0, "n": 1.0 })
    );
}

#[test]
// req:reflection-009
fn later_handler_sees_current_fields() {
    let mut world = start(LIVE_READS_LATER);
    send(&mut world, doc::symbol("Bump"));
    assert_eq!(completion(&world), json!({ "n": 1.0, "state": "Start" }));
}

#[test]
// req:reflection-002
fn on_up_and_unqualified_on_bind_instances() {
    let mut world = start(ON_UP_AND_UNQUALIFIED);
    send(&mut world, doc::symbol("Go"));
    assert_eq!(
        completion(&world),
        json!({
            "upKind": "Probe",
            "upParentNull": true,
            "upKidKind": "Kid",
            "upKidPort": "kid",
            "upNavKind": "Kid"
        })
    );

    let mut world = start(UNQUALIFIED);
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({
            "kind": "Probe",
            "parentNull": true,
            "kidKind": "Kid",
            "navKind": "Kid"
        })
    );
}

#[test]
// req:reflection-002
fn field_init_does_not_bind_handler_this() {
    let err = match World::start(load(FIELD_INIT_THIS)) {
        Ok(_) => panic!("field init bound handler this"),
        Err(error) => error.to_string(),
    };
    assert!(!err.contains("kith.instance"), "{err}");
}

#[test]
// req:reflection-005
fn snapshot_reads_fulfills_completed_and_null_metadata() {
    let mut world = start(SNAPSHOT_CLAIM);
    send(&mut world, doc::symbol("See"));
    assert_eq!(
        completion(&world),
        json!({
            "fulfills": ["Ping"],
            "completed": true,
            "empty": null,
            "hasEmpty": true
        })
    );
}

#[test]
// req:reflection-010
fn reflect_rejects_invented_and_unnamed_instances() {
    let mut world = start(NAMED_ONLY);
    send(&mut world, doc::symbol("Walk"));
    assert_eq!(completion(&world), json!({ "secret": 9.0, "kind": "Leaf" }));

    let mut world = start(NAMED_ONLY);
    let forged = fail_send(&mut world, doc::symbol("ForgeLeaf"));
    assert_eq!(forged, "reflect expected an instance");

    let mut world = start(NAMED_ONLY);
    let named = fail_send(&mut world, doc::symbol("ForgeChild"));
    assert_eq!(named, "reflect expected an instance");

    let mut world = start(NAMED_ONLY);
    send(&mut world, doc::symbol("Hold"));
    assert_eq!(
        completion(&world),
        json!({
            "hasId": false,
            "childHasId": false,
            "hasSeal": false,
            "childHasSeal": false
        })
    );

    let mut world = start(NAMED_ONLY);
    let sealed = fail_send(&mut world, doc::symbol("ForgeSeal"));
    assert_eq!(sealed, "reflect expected an instance");

    let mut world = start(NAMED_ONLY);
    let hardcoded = fail_send(&mut world, doc::symbol("ForgeThisSeal"));
    assert_eq!(hardcoded, "reflect expected an instance");
}

#[test]
// req:reflection-001
fn completing_this_does_not_expose_a_runtime_id() {
    let mut world = start(NAMED_ONLY);
    send(&mut world, doc::symbol("Hold"));
    assert_eq!(
        completion(&world),
        json!({
            "hasId": false,
            "childHasId": false,
            "hasSeal": false,
            "childHasSeal": false
        })
    );

    let mut world = start(NAMED_ONLY);
    send(&mut world, doc::symbol("Show"));
    let held = completion(&world);
    assert_eq!(held, json!({ "kind": "kith.instance" }));
    assert!(held.get("id").is_none(), "{held}");
    assert!(held.get("seal").is_none(), "{held}");
    assert_ne!(held.get("id"), Some(&json!(1.0)), "{held}");

    let mut world = start(NAMED_ONLY);
    let id = fail_send(&mut world, doc::symbol("ReadId"));
    assert_ne!(id, "1");
    assert!(!id.is_empty(), "{id}");

    let mut world = start(NAMED_ONLY);
    let seal = fail_send(&mut world, doc::symbol("ReadSeal"));
    assert_ne!(seal, "d9a0dc1bdfefe2be");
    assert!(!seal.is_empty(), "{seal}");
}

#[test]
// req:reflection-010 req:reflection-002
fn unnamed_child_is_reachable_only_through_children() {
    let mut world = start(UNNAMED_CHILD);
    let root = world.root_id();
    world
        .hold_dynamic_child(
            root,
            &kith::ast::Instance {
                kind: "instance".into(),
                component: "Kid".into(),
                name: None,
                key: None,
                args: Vec::new(),
                children: Vec::new(),
                binding: None,
            },
        )
        .expect("unnamed child");
    world.run_until_idle().unwrap();

    let forged = fail_send(&mut world, doc::symbol("Forge"));
    assert_eq!(forged, "reflect expected an instance");

    let sealed = fail_send(&mut world, doc::symbol("ForgeSeal"));
    assert_eq!(sealed, "reflect expected an instance");

    send(&mut world, doc::symbol("Kids"));
    assert_eq!(
        completion(&world),
        json!({
            "count": 1.0,
            "kind": "Kid",
            "secret": 4.0,
            "unnamedPort": null
        })
    );
}

#[test]
// req:reflection-001 req:reflection-010 req:builtins-002 req:edges-005 req:edges-006
fn byte_operations_cannot_read_or_rebuild_a_hold() {
    let mut world = start(BYTE_HOLD);
    let root = world.root_id();
    world.hold_field_instance(root, "one", "One").expect("hold");
    world.run_until_idle().unwrap();

    send(&mut world, doc::symbol("Kind"));
    assert_eq!(
        completion(&world),
        json!({
            "thisKind": "Probe",
            "childKind": "Child",
            "leafKind": "Leaf",
            "fieldKind": "One"
        })
    );

    let mut world = start(BYTE_HOLD);
    let root = world.root_id();
    world.hold_field_instance(root, "one", "One").expect("hold");
    world.run_until_idle().unwrap();
    send(&mut world, doc::symbol("Print"));
    assert_eq!(completion(&world), json!(true));
    let printed = world.prints();
    assert_eq!(printed.len(), 1, "{printed:?}");
    assert_eq!(
        printed[0].get("kind").and_then(Json::as_str),
        Some("s\"kith.instance\"")
    );
    let printed_text = format!("{printed:?}");
    assert!(!printed_text.contains("kith.hold"), "{printed_text}");
    assert!(printed[0].get("id").is_none(), "{printed_text}");
    assert!(printed[0].get("seal").is_none(), "{printed_text}");

    for message in [
        "Len",
        "At",
        "Slice",
        "LenChild",
        "AtChild",
        "SliceChild",
        "LenLeaf",
        "SliceLeaf",
        "LenField",
        "SliceField",
        "ReflectSlice",
        "ReflectChildSlice",
        "ReflectLeafSlice",
        "ReflectFieldSlice",
        "Rebuild",
        "StoreBytes",
        "Hex",
        "Sha",
    ] {
        let mut world = start(BYTE_HOLD);
        let root = world.root_id();
        world.hold_field_instance(root, "one", "One").expect("hold");
        world.run_until_idle().unwrap();
        let err = fail_send(&mut world, doc::symbol(message));
        assert!(!err.is_empty(), "{message}: {err}");
        assert_ne!(err, "27", "{message}: {err}");
    }
}

#[test]
// req:reflection-001 req:reflection-010
fn unnamed_child_bytes_cannot_rebuild_a_hold() {
    let mut world = start(BYTE_UNNAMED);
    let root = world.root_id();
    world
        .hold_dynamic_child(
            root,
            &kith::ast::Instance {
                kind: "instance".into(),
                component: "Kid".into(),
                name: None,
                key: None,
                args: Vec::new(),
                children: Vec::new(),
                binding: None,
            },
        )
        .expect("unnamed child");
    world.run_until_idle().unwrap();

    send(&mut world, doc::symbol("Kids"));
    assert_eq!(completion(&world), json!("Kid"));

    let mut world = start(BYTE_UNNAMED);
    let root = world.root_id();
    world
        .hold_dynamic_child(
            root,
            &kith::ast::Instance {
                kind: "instance".into(),
                component: "Kid".into(),
                name: None,
                key: None,
                args: Vec::new(),
                children: Vec::new(),
                binding: None,
            },
        )
        .expect("unnamed child");
    world.run_until_idle().unwrap();
    let len = fail_send(&mut world, doc::symbol("Len"));
    assert!(!len.is_empty(), "{len}");
    assert_ne!(len, "27", "{len}");

    let mut world = start(BYTE_UNNAMED);
    let root = world.root_id();
    world
        .hold_dynamic_child(
            root,
            &kith::ast::Instance {
                kind: "instance".into(),
                component: "Kid".into(),
                name: None,
                key: None,
                args: Vec::new(),
                children: Vec::new(),
                binding: None,
            },
        )
        .expect("unnamed child");
    world.run_until_idle().unwrap();
    let at = fail_send(&mut world, doc::symbol("At"));
    assert!(!at.is_empty(), "{at}");

    let mut world = start(BYTE_UNNAMED);
    let root = world.root_id();
    world
        .hold_dynamic_child(
            root,
            &kith::ast::Instance {
                kind: "instance".into(),
                component: "Kid".into(),
                name: None,
                key: None,
                args: Vec::new(),
                children: Vec::new(),
                binding: None,
            },
        )
        .expect("unnamed child");
    world.run_until_idle().unwrap();
    let slice = fail_send(&mut world, doc::symbol("Slice"));
    assert!(!slice.is_empty(), "{slice}");
}

const IO_HOLD: &str = r#"
import "kith:fs" File;
import "kith:stdio" Stdin Stdout Stderr;
import "kith:net" Socket Listener;
import "kith:http" Http Server;

component Leaf {
  start {}
}

component Child {
  leaf: Leaf;
  file: File;
  start {
    on down @PushParent path:string {
      send to file "Open" path "write";
    }
    on up "Opened" {
      send to file "Push" parent;
    }
    on up "Error" reason:string {
      send up reason;
    }
  }
}

component One {
  start {}
}

component Kid {
  field secret: number = 4;
  start {}
}

component Probe {
  field one: any = null;
  field path: string = "";
  field payload: any = null;
  child: Child;
  file: File;
  input: Stdin;
  out: Stdout;
  err: Stderr;
  sock: Socket;
  listen: Listener;
  http: Http;
  server: Server;
  start {
    on down @Kind {
      complete {
        thisKind: (reflect this).kind,
        childKind: (reflect child).kind,
        navKind: (reflect (child this "child")).kind,
        leafKind: (reflect (child child "leaf")).kind,
        fieldKind: (reflect one).kind,
        unnamedKind: (reflect (at (children this) (sub (length (children this)) 1))).kind
      };
    }
    on down @FileChild path:string {
      path -> path;
      payload -> child;
      send to file "Open" path "write";
    }
    on down @FileNav path:string {
      path -> path;
      payload -> (child this "child");
      send to file "Open" path "write";
    }
    on down @FileField path:string {
      path -> path;
      payload -> one;
      send to file "Open" path "write";
    }
    on down @FileUnnamed path:string {
      path -> path;
      payload -> (at (children this) (sub (length (children this)) 1));
      send to file "Open" path "write";
    }
    on down @ReadCopy path:string {
      path -> path;
      send self @BeginRead;
      goto Reading;
    }
    on down @Out {
      send to out "Push" child;
    }
    on down @Err {
      send to err "Push" child;
    }
    on down @Sock {
      send to sock "Push" child;
    }
    on down @Listen {
      send to listen "Push" "c1" child;
    }
    on down @Http {
      send to http @Push child;
    }
    on down @Server {
      send to server @Push "r1" child;
    }
    on down @AskParent path:string {
      send to child @PushParent path;
    }
    on down @StdinCopy {
      send to input "Pull";
    }
    on up "Opened" {
      send to file "Push" payload;
    }
    on up "Pushed" {
      complete "wrote";
    }
    on up "Error" reason:string {
      complete reason;
    }
    on up "Error" id:string reason:string {
      complete reason;
    }
    on up @Error reason:string {
      complete reason;
    }
    on up @Error id:string reason:string {
      complete reason;
    }
    on up "Chunk" value:any {
      complete (reflect value).kind;
    }
    on up reason:string {
      complete reason;
    }
  }
  state Reading {
    on self @BeginRead {
      send to file "Open" path "read";
    }
    on up "Opened" {
      send to file "Pull";
    }
    on up "Chunk" value:any {
      complete {
        reflected: (reflect value).kind,
        parentKind: (reflect (parent value)).kind,
        leafKind: (reflect (child value "leaf")).kind
      };
    }
    on up "Error" reason:string {
      complete reason;
    }
  }
}

export scene Main {
  Probe() {
    child = Child() {
      leaf = Leaf();
      file = File();
    };
    file = File();
    input = Stdin();
    out = Stdout();
    err = Stderr();
    sock = Socket();
    listen = Listener();
    http = Http();
    server = Server();
  }
}
"#;

fn unnamed_kid() -> kith::ast::Instance {
    kith::ast::Instance {
        kind: "instance".into(),
        component: "Kid".into(),
        name: None,
        key: None,
        args: Vec::new(),
        children: Vec::new(),
        binding: None,
    }
}

fn start_io_hold() -> World {
    let mut world = start(IO_HOLD);
    let root = world.root_id();
    world.hold_field_instance(root, "one", "One").expect("hold");
    world
        .hold_dynamic_child(root, &unnamed_kid())
        .expect("unnamed child");
    world.run_until_idle().unwrap();
    world
}

fn live_hold_bytes(world: &World, id: kith::ActorId) -> Vec<u8> {
    let snap = doc::decode(&world.snapshot().unwrap()).expect("snapshot");
    let instances = doc::items(&doc::get(&snap, "instances").expect("instances")).expect("list");
    let seal = instances
        .iter()
        .find(|instance| doc::as_u64(&doc::get(instance, "id").unwrap()) == Some(id.0))
        .and_then(|instance| doc::as_str(&doc::get(instance, "seal").unwrap()))
        .expect("seal");
    let mut bytes = b"\0kith.hold\0".to_vec();
    bytes.extend_from_slice(seal.as_bytes());
    bytes
}

fn assert_no_hold_token(path: &std::path::Path) {
    if path.exists() {
        let written = std::fs::read(path).unwrap();
        assert!(
            !written
                .windows(b"kith.hold".len())
                .any(|window| window == b"kith.hold"),
            "{written:?}"
        );
    }
}

#[test]
// req:reflection-001 req:reflection-010 req:edges-001 req:edges-002 req:edges-003 req:edges-004
fn host_io_cannot_push_or_rehydrate_a_hold() {
    let mut world = start_io_hold();
    send(&mut world, doc::symbol("Kind"));
    assert_eq!(
        completion(&world),
        json!({
            "thisKind": "Probe",
            "childKind": "Child",
            "navKind": "Child",
            "leafKind": "Leaf",
            "fieldKind": "One",
            "unnamedKind": "Kid"
        })
    );

    let dir = scratch(IO_HOLD);
    let path = dir.join("hold.bin");
    let path_text = path.to_str().unwrap().to_string();

    for message in ["FileChild", "FileNav", "FileField", "FileUnnamed"] {
        let mut world = start_io_hold();
        send(
            &mut world,
            doc::array([doc::symbol(message), doc::string(&path_text)]),
        );
        assert_eq!(completion(&world), json!("bytes"), "{message}");
        assert_no_hold_token(&path);
    }

    for message in ["Out", "Err", "Sock", "Listen", "Http", "Server"] {
        let mut world = start_io_hold();
        send(&mut world, doc::symbol(message));
        assert_eq!(completion(&world), json!("bytes"), "{message}");
    }

    let parent_path = dir.join("parent.bin");
    let parent_text = parent_path.to_str().unwrap().to_string();
    let mut world = start_io_hold();
    send(
        &mut world,
        doc::array([doc::symbol("AskParent"), doc::string(&parent_text)]),
    );
    assert_eq!(completion(&world), json!("bytes"));
    assert_no_hold_token(&parent_path);

    let mut world = start_io_hold();
    let child = world.child(world.root_id(), "child").expect("child");
    std::fs::write(&path, live_hold_bytes(&world, child)).unwrap();
    send(
        &mut world,
        doc::array([doc::symbol("ReadCopy"), doc::string(&path_text)]),
    );
    assert_eq!(completion(&world), json!("bytes"));

    let mut world = start_io_hold();
    let child = world.child(world.root_id(), "child").expect("child");
    let copy = live_hold_bytes(&world, child);
    let file = world.child(world.root_id(), "file").expect("file");
    world.script_driver(
        file,
        vec![
            vec![doc::string("Opened")],
            vec![doc::array([doc::string("Chunk"), doc::bytes(copy)])],
        ],
    );
    send(
        &mut world,
        doc::array([doc::symbol("ReadCopy"), doc::string(&path_text)]),
    );
    assert_eq!(completion(&world), json!("bytes"));

    let mut world = start_io_hold();
    let child = world.child(world.root_id(), "child").expect("child");
    let copy = live_hold_bytes(&world, child);
    let input = world.child(world.root_id(), "input").expect("stdin");
    world.script_driver(
        input,
        vec![vec![doc::array([doc::string("Chunk"), doc::bytes(copy)])]],
    );
    send(&mut world, doc::symbol("StdinCopy"));
    assert_eq!(completion(&world), json!("bytes"));
}
