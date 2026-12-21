//! Built-in `kith:` modules. Rules and functions are an immutable Uffda
//! declaration registered with the resolver. Components are Kith host drivers
//! on top of that declaration.

mod crypto;
mod data;
mod edge;
mod encoding;
mod identity;
mod path;
mod random;
mod rules;
mod store;
mod stream;
mod time;

use crate::ast::{Component, Decorator, Field, Program, State};
use crate::doc::{self, Doc};
use crate::error::Error;
use serde_json::{json, Value as Json};
use std::collections::HashMap;
use uffda_runtime::codec::data::DataDocument;
use uffda_runtime::resolver::Resolver;
use url::Url;

pub(crate) use edge::sanitize_io_reply;
pub use edge::{
    begin_listen, spawn_job, step, stop_listen, Edge, Host, Incoming, IoDone, IoShared, Job,
    ListenOn, Outcome,
};
pub use identity::{random_bytes as id_random, text as id_text};
pub use random::{bernoulli, entropy_seed, normal, random_seed, range, uniform, unit, Generator};
pub(crate) use rules::match_with_rules_holds;
pub use rules::{match_with_rules, uses_rule};
pub use stream::Pipe;
pub use time::{instant_doc, instant_text, parse_instant, process_zone, wall_millis, zone_value};

/// Uffda data-codec records for the built-in module declarations.
const DATA: &str = r#"{imports:[] exports:[{kind:"rule" name:"Bytes"} {kind:"rule" name:"Blob"} {kind:"rule" name:"Buffer"} {kind:"func" name:"bytes"} {kind:"func" name:"byte_at"} {kind:"func" name:"byte_length"} {kind:"func" name:"bytes_concat"} {kind:"func" name:"bytes_slice"} {kind:"func" name:"blob"} {kind:"func" name:"blob_bytes"} {kind:"func" name:"blob_type"} {kind:"func" name:"buffer"} {kind:"func" name:"buffer_slice"} {kind:"func" name:"buffer_bytes"}] rules:[{name:"Bytes" parameters:[] pattern:{kind:"any"}} {name:"Blob" parameters:[] pattern:{kind:"over" keys:{type:{kind:"type" type:"string"} bytes:{kind:"resolve" targetKind:"reference" name:"Bytes" args:[]}}}} {name:"Buffer" parameters:[] pattern:{kind:"over" keys:{bytes:{kind:"resolve" targetKind:"reference" name:"Bytes" args:[]} start:{kind:"type" type:"number"} end:{kind:"type" type:"number"}}}}] funcs:[{name:"bytes" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"byte_at" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"byte_length" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"bytes_concat" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"bytes_slice" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"blob" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"blob_bytes" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"blob_type" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"buffer" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"buffer_slice" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"buffer_bytes" pattern:{kind:"end"} expression:{kind:"value" value:null}}] decorators:[]}
"#;

const STREAM: &str = r#"{imports:[] exports:[{kind:"rule" name:"Chunk"} {kind:"rule" name:"End"}] rules:[{name:"Chunk" parameters:[] pattern:{kind:"equal" value:{kind:"value.literal" value:"Chunk"}}} {name:"End" parameters:[] pattern:{kind:"equal" value:{kind:"value.literal" value:"End"}}}] funcs:[] decorators:[]}
"#;

const TIME: &str = r#"{imports:[] exports:[{kind:"rule" name:"Instant"} {kind:"rule" name:"DateTime"} {kind:"rule" name:"Zone"} {kind:"func" name:"instant"} {kind:"func" name:"instant_text"} {kind:"func" name:"zone"} {kind:"func" name:"date_time"} {kind:"func" name:"instant_at"} {kind:"func" name:"add_seconds"} {kind:"func" name:"diff_seconds"} {kind:"func" name:"offset_seconds"}] rules:[{name:"Instant" parameters:[] pattern:{kind:"type" type:"date"}} {name:"DateTime" parameters:[] pattern:{kind:"over" keys:{year:{kind:"type" type:"number"} month:{kind:"type" type:"number"} day:{kind:"type" type:"number"} hour:{kind:"type" type:"number"} minute:{kind:"type" type:"number"} second:{kind:"type" type:"number"} millisecond:{kind:"type" type:"number"}}}} {name:"Zone" parameters:[] pattern:{kind:"or" patterns:[{kind:"over" keys:{kind:{kind:"equal" value:{kind:"value.literal" value:"utc"}}}} {kind:"over" keys:{kind:{kind:"equal" value:{kind:"value.literal" value:"fixed"}} seconds:{kind:"type" type:"number"}}} {kind:"over" keys:{kind:{kind:"equal" value:{kind:"value.literal" value:"iana"}} id:{kind:"type" type:"string"}}}]}}] funcs:[{name:"instant" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"instant_text" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"zone" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"date_time" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"instant_at" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"add_seconds" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"diff_seconds" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"offset_seconds" pattern:{kind:"end"} expression:{kind:"value" value:null}}] decorators:[]}
"#;

const EMPTY: &str = r#"{imports:[] exports:[] rules:[] funcs:[] decorators:[]}
"#;

const ENCODING: &str = r#"{imports:[] exports:[{kind:"func" name:"utf8_encode"} {kind:"func" name:"utf8_decode"} {kind:"func" name:"base64_encode"} {kind:"func" name:"base64_decode"} {kind:"func" name:"hex_encode"} {kind:"func" name:"hex_decode"}] rules:[] funcs:[{name:"utf8_encode" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"utf8_decode" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"base64_encode" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"base64_decode" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"hex_encode" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"hex_decode" pattern:{kind:"end"} expression:{kind:"value" value:null}}] decorators:[]}
"#;

const PATH: &str = r#"{imports:[] exports:[{kind:"func" name:"join"} {kind:"func" name:"dirname"} {kind:"func" name:"basename"} {kind:"func" name:"extname"} {kind:"func" name:"resolve"}] rules:[] funcs:[{name:"join" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"dirname" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"basename" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"extname" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"resolve" pattern:{kind:"end"} expression:{kind:"value" value:null}}] decorators:[]}
"#;

const CRYPTO: &str = r#"{imports:[] exports:[{kind:"func" name:"hmac_sha256"} {kind:"func" name:"sha256_bytes"}] rules:[] funcs:[{name:"hmac_sha256" pattern:{kind:"end"} expression:{kind:"value" value:null}} {name:"sha256_bytes" pattern:{kind:"end"} expression:{kind:"value" value:null}}] decorators:[]}
"#;

const PROCESS: &str = r#"{imports:[] exports:[{kind:"rule" name:"OptionalValue"} {kind:"rule" name:"RequiredValue"}] rules:[{name:"OptionalValue" parameters:[] pattern:{kind:"or" patterns:[{kind:"type" type:"string"} {kind:"type" type:"null"}]}} {name:"RequiredValue" parameters:[] pattern:{kind:"type" type:"string"}}] funcs:[] decorators:[]}
"#;

/// One step of a mock script. The pattern is a Uffda pattern. The expression
/// is the projection, an array of reply messages.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MockStep {
    pub pattern: Json,
    pub expression: Json,
}

/// Recorded messages and the expectation script still waiting to be consumed.
#[derive(Clone, Debug, PartialEq)]
pub struct MockScript {
    pub contract: String,
    pub steps: Vec<MockStep>,
    pub cursor: usize,
    pub record: Vec<Doc>,
}

impl MockScript {
    pub fn new(contract: impl Into<String>, steps: Vec<MockStep>) -> Self {
        Self {
            contract: contract.into(),
            steps,
            cursor: 0,
            record: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Driver {
    Pipe(Pipe),
    Clock,
    Timer,
    Edge(Edge),
    Random(random::Generator),
    Store(store::Store),
    Mock(MockScript),
}

pub fn classify(specifier: &str) -> Result<bool, Error> {
    let Some(name) = specifier.strip_prefix("kith:") else {
        return Ok(false);
    };
    if !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_lowercase()) {
        Ok(true)
    } else {
        Err(Error::new(format!(
            "invalid kith import specifier {specifier}"
        )))
    }
}

pub fn bind(program: &mut Program, specifier: &str, names: &[String]) -> Result<(), Error> {
    let mut resolver = open_resolver()?;
    let url = Url::parse(specifier).map_err(|error| Error::new(error.to_string()))?;
    let declaration = resolver
        .load_declaration(&url)
        .map_err(|_| Error::new(format!("unknown built-in module {specifier}")))?;
    let exports = export_map(&declaration)?;
    for name in names {
        if let Some(kind) = occupied(program, name) {
            return Err(Error::new(format!("{name} collides with a {kind}")));
        }
        if let Some(kind) = exports.get(name) {
            match kind.as_str() {
                "rule" => program.rules.push(name.clone()),
                "func" => program.functions.push(name.clone()),
                other => {
                    return Err(Error::new(format!(
                        "{name} is not a function or rule export ({other})"
                    )))
                }
            }
        } else if component_names(specifier).contains(&name.as_str()) {
            program.components.push(host_component(name));
            program.host_kinds.push(name.clone());
        } else if let Some(decorator) = test_decorator(specifier, name) {
            program.decorators.push(decorator);
        } else {
            return Err(Error::new(format!("{name} is not exported by {specifier}")));
        }
    }
    Ok(())
}

pub fn call(name: &str, args: &[Doc]) -> Result<Doc, Error> {
    if let Some(value) = data::call(name, args)? {
        return Ok(value);
    }
    if let Some(value) = time::call(name, args)? {
        return Ok(value);
    }
    if let Some(value) = encoding::call(name, args)? {
        return Ok(value);
    }
    if let Some(value) = path::call(name, args)? {
        return Ok(value);
    }
    if let Some(value) = crypto::call(name, args)? {
        return Ok(value);
    }
    Err(Error::new(format!("unknown built-in function {name}")))
}

pub fn initial_driver(kind: &str) -> Option<Driver> {
    match kind {
        "Pipe" => Some(Driver::Pipe(Pipe::new())),
        "Clock" => Some(Driver::Clock),
        "Timer" => Some(Driver::Timer),
        "Random" => Some(Driver::Random(random::Generator::new(0))),
        "Store" => Some(Driver::Store(store::Store::new())),
        "Mock" => Some(Driver::Mock(MockScript::new(String::new(), Vec::new()))),
        other => edge::kind_for(other).map(|kind| Driver::Edge(Edge::new(kind))),
    }
}

pub fn drive_pipe(pipe: Pipe, message: &Doc) -> (Pipe, Vec<Doc>) {
    stream::step(pipe, message)
}

pub fn drive_random(generator: random::Generator, message: &Doc) -> (random::Generator, Vec<Doc>) {
    random::drive(generator, message)
}

pub fn drive_store(stored: store::Store, message: &Doc) -> (store::Store, Vec<Doc>) {
    store::step(stored, message)
}

pub fn driver_document(driver: &Driver) -> Doc {
    match driver {
        Driver::Pipe(pipe) => stream::to_document(pipe),
        Driver::Clock => doc::object([("kind", doc::string("clock"))]),
        Driver::Timer => doc::object([("kind", doc::string("timer"))]),
        Driver::Edge(driver) => driver.to_document(),
        Driver::Random(generator) => random::to_document(generator),
        Driver::Store(stored) => store::to_document(stored),
        Driver::Mock(script) => mock_document(script),
    }
}

fn mock_document(script: &MockScript) -> Doc {
    let steps = serde_json::to_string(&script.steps).unwrap_or_else(|_| "[]".to_string());
    doc::object([
        ("kind", doc::string("mock")),
        ("contract", doc::string(&script.contract)),
        ("cursor", doc::number(script.cursor as f64)),
        ("record", doc::array(script.record.iter().cloned())),
        ("steps", doc::string(steps)),
    ])
}

fn mock_from(value: &Doc) -> Option<Driver> {
    let contract = doc::as_str(&doc::get(value, "contract")?)?;
    let cursor = doc::as_u64(&doc::get(value, "cursor").unwrap_or_else(doc::null)).unwrap_or(0);
    let record = doc::items(&doc::get(value, "record").unwrap_or_else(|| doc::array([])))
        .unwrap_or_default();
    let steps = doc::as_str(&doc::get(value, "steps").unwrap_or_else(doc::null))
        .and_then(|text| serde_json::from_str::<Vec<MockStep>>(&text).ok())
        .unwrap_or_default();
    Some(Driver::Mock(MockScript {
        contract,
        steps,
        cursor: cursor as usize,
        record,
    }))
}

pub fn driver_from(value: &Doc) -> Option<Driver> {
    match doc::as_str(&doc::get(value, "kind")?).as_deref() {
        Some("pipe") => stream::from_document(value).map(Driver::Pipe),
        Some("clock") => Some(Driver::Clock),
        Some("timer") => Some(Driver::Timer),
        Some("random") => random::from_document(value).map(Driver::Random),
        Some("store") => store::from_document(value).map(Driver::Store),
        Some("mock") => mock_from(value),
        Some(
            "socket" | "listener" | "http" | "server" | "stdin" | "stdout" | "stderr" | "file"
            | "crypto" | "process",
        ) => edge::Edge::from_document(value).map(Driver::Edge),
        _ => None,
    }
}

pub fn reexport(
    program: &mut Program,
    name: &str,
    functions: &[String],
    rules: &[String],
    host: bool,
) {
    if host && !program.host_kinds.iter().any(|kind| kind == name) {
        program.host_kinds.push(name.to_string());
    }
    if functions.iter().any(|item| item == name)
        && !program.functions.iter().any(|item| item == name)
    {
        program.functions.push(name.to_string());
    }
    if rules.iter().any(|item| item == name) && !program.rules.iter().any(|item| item == name) {
        program.rules.push(name.to_string());
    }
}

fn open_resolver() -> Result<Resolver, Error> {
    let mut resolver = Resolver::from_cwd().map_err(|error| Error::new(error.to_string()))?;
    install(&mut resolver)?;
    Ok(resolver)
}

fn install(resolver: &mut Resolver) -> Result<(), Error> {
    for (specifier, source) in [
        ("kith:data", DATA),
        ("kith:stream", STREAM),
        ("kith:time", TIME),
        ("kith:net", EMPTY),
        ("kith:http", EMPTY),
        ("kith:stdio", EMPTY),
        ("kith:fs", EMPTY),
        ("kith:encoding", ENCODING),
        ("kith:crypto", CRYPTO),
        ("kith:path", PATH),
        ("kith:process", PROCESS),
        ("kith:random", EMPTY),
        ("kith:store", EMPTY),
        ("kith:mock", EMPTY),
        ("kith:test", EMPTY),
    ] {
        let url = Url::parse(specifier).map_err(|error| Error::new(error.to_string()))?;
        resolver.insert_declaration_codec_source(url, source);
    }
    Ok(())
}

fn component_names(specifier: &str) -> &'static [&'static str] {
    match specifier {
        "kith:stream" => &["Pipe"],
        "kith:time" => &["Clock", "Timer"],
        "kith:net" => &["Socket", "Listener"],
        "kith:http" => &["Http", "Server"],
        "kith:stdio" => &["Stdin", "Stdout", "Stderr"],
        "kith:fs" => &["File"],
        "kith:crypto" => &["Crypto"],
        "kith:process" => &["Process"],
        "kith:random" => &["Random"],
        "kith:store" => &["Store"],
        "kith:mock" => &["Mock"],
        _ => &[],
    }
}

fn test_decorator(specifier: &str, name: &str) -> Option<Decorator> {
    if specifier != "kith:test" {
        return None;
    }
    let end = json!({"kind": "end"});
    let any = json!({"kind": "any"});
    let string_type = json!({"kind": "type", "type": "string"});
    let number_type = json!({"kind": "type", "type": "number"});
    let (pattern, expression) = match name {
        "Test" => (end, meta_object(&[("kind", string_expr("test"))])),
        "Only" => (end, meta_object(&[("kind", string_expr("only"))])),
        "Fixture" => (end, meta_object(&[("kind", string_expr("fixture"))])),
        "Skip" => (
            variable_pattern("reason", string_type),
            meta_object(&[
                ("kind", string_expr("skip")),
                ("reason", reference_expr("reason")),
            ]),
        ),
        "Timeout" => (
            variable_pattern("ms", number_type),
            meta_object(&[
                ("kind", string_expr("timeout")),
                ("ms", reference_expr("ms")),
            ]),
        ),
        "Category" => (
            variable_pattern("values", any.clone()),
            meta_object(&[
                ("kind", string_expr("category")),
                ("values", reference_expr("values")),
            ]),
        ),
        "Scope" => (
            variable_pattern("scope", any.clone()),
            meta_object(&[
                ("kind", string_expr("scope")),
                ("scope", reference_expr("scope")),
            ]),
        ),
        "Use" => (
            variable_pattern("names", any),
            meta_object(&[
                ("kind", string_expr("use")),
                ("names", reference_expr("names")),
            ]),
        ),
        _ => return None,
    };
    Some(Decorator {
        kind: "decorator".into(),
        name: name.into(),
        pattern,
        expression,
    })
}

fn variable_pattern(name: &str, pattern: Json) -> Json {
    json!({"kind": "variable", "name": name, "pattern": pattern})
}

fn string_expr(value: &str) -> Json {
    json!({"kind": "string", "values": [value]})
}

fn reference_expr(name: &str) -> Json {
    json!({"kind": "reference", "name": name})
}

fn meta_object(entries: &[(&str, Json)]) -> Json {
    json!({
        "kind": "object",
        "keys": entries.iter().map(|(name, expression)| json!({
            "kind": "objectKey",
            "name": name,
            "expression": expression,
        })).collect::<Vec<_>>()
    })
}

fn host_component(name: &str) -> Component {
    let fields = if name == "Timer" || name == "Random" {
        let field = if name == "Timer" { "interval" } else { "seed" };
        vec![Field {
            kind: "field".into(),
            name: field.into(),
            pattern: Some(serde_json::json!({"kind": "type", "type": "number"})),
            init: None,
            rules: None,
        }]
    } else {
        Vec::new()
    };
    Component {
        kind: "component".into(),
        name: name.to_string(),
        fulfills: Vec::new(),
        fields,
        ports: Vec::new(),
        states: vec![State {
            kind: "state".into(),
            name: "Start".into(),
            start: true,
            named: false,
            handlers: Vec::new(),
        }],
        attributes: Vec::new(),
        metadata: Default::default(),
    }
}

fn occupied(program: &Program, name: &str) -> Option<&'static str> {
    if program.component(name).is_some() {
        Some("component")
    } else if program.contract(name).is_some() {
        Some("contract")
    } else if program.decorator(name).is_some() {
        Some("decorator")
    } else if program.scene(name).is_some() {
        Some("scene")
    } else if program.functions.iter().any(|item| item == name) {
        Some("function")
    } else if program.rules.iter().any(|item| item == name) {
        Some("rule")
    } else {
        None
    }
}

fn export_map(
    declaration: &uffda_runtime::resolver::ModuleDeclaration,
) -> Result<HashMap<String, String>, Error> {
    let mut exports = HashMap::new();
    for export in &declaration.exports {
        let name = document_string(export, "name")?;
        let kind = document_string(export, "kind")?;
        exports.insert(name, kind);
    }
    Ok(exports)
}

fn document_string(document: &DataDocument, key: &str) -> Result<String, Error> {
    document
        .field(key)
        .map_err(|error| Error::new(error.to_string()))?
        .and_then(|value| value.string_value())
        .ok_or_else(|| Error::new(format!("built-in declaration missing {key}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::rc::Rc;

    #[test]
    // req:builtins-001
    fn kith_urls_are_registered_cached_and_not_fetched_or_locked() {
        let root =
            std::env::temp_dir().join(format!("kith-builtin-resolver-{}", std::process::id()));
        let out = root.join("bin");
        std::fs::create_dir_all(&out).unwrap();
        let mut resolver = Resolver::new(root.clone(), out).unwrap();
        install(&mut resolver).unwrap();
        let url = Url::parse("kith:data").unwrap();
        let first = resolver.load_declaration(&url).unwrap();
        let second = resolver.load_declaration(&url).unwrap();
        assert!(Rc::ptr_eq(&first, &second));
        assert!(resolver.load_path(&url).is_err());
        assert!(resolver
            .load_declaration(&Url::parse("kith:net").unwrap())
            .is_ok());
        assert!(resolver
            .load_declaration(&Url::parse("kith:test").unwrap())
            .is_ok());
        assert!(resolver
            .load_declaration(&Url::parse("kith:dns").unwrap())
            .is_err());
        let mut rewritten = BTreeMap::new();
        rewritten.insert("@scope/name".into(), "kith:data".into());
        assert!(resolver.set_import_map(rewritten).is_err());
        let names = export_map(&first).unwrap();
        assert_eq!(names.get("Bytes").map(String::as_str), Some("rule"));
        assert_eq!(names.get("bytes").map(String::as_str), Some("func"));
        assert!(!names.contains_key("Pipe"));
        let mut imports = BTreeMap::new();
        imports.insert(
            "@justinmchase/uffda".into(),
            "jsr:@justinmchase/uffda@^0.11.0".into(),
        );
        resolver.set_import_map(imports).unwrap();
        let mapped = resolver.load_declaration(&url).unwrap();
        assert_eq!(
            export_map(&mapped)
                .unwrap()
                .get("Bytes")
                .map(String::as_str),
            Some("rule")
        );
        assert!(
            !directory_has_lock(&root),
            "built-in resolution must not write a lockfile"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    fn directory_has_lock(root: &PathBuf) -> bool {
        let mut pending = vec![root.clone()];
        while let Some(dir) = pending.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else if path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name == "kith.lock" || name == "uffda.lock")
                {
                    return true;
                }
            }
        }
        false
    }
}
