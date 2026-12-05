use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Program {
    pub kind: String,
    #[serde(default)]
    pub imports: Vec<Import>,
    #[serde(default)]
    pub exports: Vec<Export>,
    #[serde(default)]
    pub decorators: Vec<Decorator>,
    #[serde(default)]
    pub contracts: Vec<Contract>,
    #[serde(default)]
    pub components: Vec<Component>,
    #[serde(default)]
    pub scenes: Vec<Scene>,
    /// Pure functions bound from a built-in import.
    #[serde(default)]
    pub functions: Vec<String>,
    /// Pattern rules bound from a built-in import.
    #[serde(default)]
    pub rules: Vec<String>,
    /// Component kinds whose instances are host drivers.
    #[serde(default)]
    pub host_kinds: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Decorator {
    pub kind: String,
    pub name: String,
    /// Uffda pattern for the attribute arguments. End means no arguments.
    pub pattern: Json,
    pub expression: Json,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Attribute {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub args: Vec<Json>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Import {
    pub kind: String,
    #[serde(rename = "moduleUrl")]
    pub module_url: String,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Export {
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Contract {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub phases: Vec<Phase>,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    /// Filled by check: each applied decorator's return value, keyed by name.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub metadata: std::collections::BTreeMap<String, Json>,
}

/// One state of a contract's protocol machine. A claimant's machine must
/// have a state of the same name.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Phase {
    pub kind: String,
    pub name: String,
    pub start: bool,
    #[serde(default)]
    pub transitions: Vec<Transition>,
}

/// `in` is a message the claimant accepts in this phase. `out` is a message
/// it may `send up` in this phase. Either one moves the protocol to `target`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Transition {
    pub kind: String,
    pub pattern: Json,
    pub target: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Component {
    pub kind: String,
    pub name: String,
    /// Contracts this component claims. Empty means it claims none.
    /// The claim is not proof that its handlers cover those contracts.
    #[serde(default)]
    pub fulfills: Vec<String>,
    #[serde(default)]
    pub fields: Vec<Field>,
    #[serde(default)]
    pub ports: Vec<Port>,
    pub states: Vec<State>,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    /// Filled by check: each applied decorator's return value, keyed by name.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub metadata: std::collections::BTreeMap<String, Json>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Field {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub pattern: Option<Json>,
    #[serde(default)]
    pub init: Option<Json>,
    /// Omitted means the field exists in every state, writable, with `pre` and
    /// `post` equal to `pattern`. The first clause opts the field into only
    /// the states those clauses name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Vec<FieldRule>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct FieldRule {
    pub states: Vec<String>,
    #[serde(default)]
    pub write: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre: Option<Json>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<Json>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Port {
    pub kind: String,
    pub component: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneParameter {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub parameters: Vec<SceneParameter>,
    pub root: Instance,
    #[serde(default)]
    pub attributes: Vec<Attribute>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub metadata: std::collections::BTreeMap<String, Json>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ConstructArg {
    pub kind: String,
    pub name: String,
    pub expression: Json,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Instance {
    pub kind: String,
    /// Component kind for `kind: "instance"`. Empty for places and bindings.
    #[serde(default)]
    pub component: String,
    /// Binding name for `kind: "place"` (the parameter being placed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub args: Vec<ConstructArg>,
    #[serde(default)]
    pub children: Vec<Instance>,
    /// When set on an instance node, fill this port from an existing binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<String>,
}

impl Instance {
    pub fn is_place(&self) -> bool {
        self.kind == "place"
    }

    /// Validate a run-scene construction tree (no places or parameter bindings).
    pub fn to_run_instance(&self) -> Result<Instance, String> {
        if self.is_place() {
            let name = self.name.as_deref().unwrap_or("?");
            return Err(format!(
                "run scene cannot place parameter {name}; only test scenes may take parameters"
            ));
        }
        if let Some(binding) = &self.binding {
            return Err(format!(
                "run scene cannot bind parameter {binding}; only test scenes may take parameters"
            ));
        }
        if self.component.is_empty() {
            return Err("run scene root must construct a component".into());
        }
        let mut children = Vec::with_capacity(self.children.len());
        for child in &self.children {
            children.push(child.to_run_instance()?);
        }
        Ok(Instance {
            kind: "instance".into(),
            component: self.component.clone(),
            name: None,
            key: self.key.clone(),
            args: self.args.clone(),
            children,
            binding: None,
        })
    }
}

impl Scene {
    pub fn is_test(&self) -> bool {
        self.metadata.contains_key("Test")
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct State {
    pub kind: String,
    pub name: String,
    pub start: bool,
    /// `false` for unnamed `start { }`: the implicit name `Start` is not a `goto` target.
    #[serde(default = "default_true")]
    pub named: bool,
    #[serde(default)]
    pub handlers: Vec<Handler>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Handler {
    pub kind: String,
    pub pattern: Json,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<Json>,
    #[serde(default)]
    pub route: Vec<String>,
    #[serde(default)]
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind")]
pub enum Statement {
    #[serde(rename = "assign")]
    Assign { field: String, expression: Json },
    #[serde(rename = "sendUp")]
    SendUp {
        message: Json,
        #[serde(default)]
        after: Option<Json>,
    },
    #[serde(rename = "sendTo")]
    SendTo {
        port: String,
        message: Json,
        #[serde(default)]
        after: Option<Json>,
    },
    #[serde(rename = "sendDown")]
    SendDown {
        /// Always null. `send down` does not name a component.
        component: Option<String>,
        message: Json,
        #[serde(default)]
        after: Option<Json>,
    },
    #[serde(rename = "construct")]
    Construct {
        component: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<Json>,
        #[serde(default)]
        children: Vec<Instance>,
    },
    #[serde(rename = "release")]
    Release { filter: Json },
    #[serde(rename = "send")]
    Send {
        message: Json,
        #[serde(default)]
        after: Option<Json>,
    },
    #[serde(rename = "complete")]
    Complete {
        /// Omitted or null means no payload (a pass for `kith test` roots).
        #[serde(default)]
        message: Option<Json>,
    },
    #[serde(rename = "expr")]
    Expr { expression: Json },
    #[serde(rename = "goto")]
    Goto { state: String },
}

pub struct Kind<'a> {
    pub name: &'a str,
    pub fields: &'a [Field],
    pub ports: &'a [Port],
}

impl Program {
    pub fn component(&self, name: &str) -> Option<&Component> {
        self.components
            .iter()
            .find(|component| component.name == name)
    }

    pub fn contract(&self, name: &str) -> Option<&Contract> {
        self.contracts.iter().find(|contract| contract.name == name)
    }

    pub fn decorator(&self, name: &str) -> Option<&Decorator> {
        self.decorators
            .iter()
            .find(|decorator| decorator.name == name)
    }

    pub fn kind(&self, name: &str) -> Option<Kind<'_>> {
        let component = self.component(name)?;
        Some(Kind {
            name: component.name.as_str(),
            fields: &component.fields,
            ports: &component.ports,
        })
    }

    pub fn scene(&self, name: &str) -> Option<&Scene> {
        self.scenes.iter().find(|scene| scene.name == name)
    }

    pub fn exported_names(&self) -> impl Iterator<Item = &str> {
        self.exports.iter().map(|export| export.name.as_str())
    }

    pub fn exported_scenes(&self) -> Vec<&Scene> {
        self.scenes
            .iter()
            .filter(|scene| self.exports.iter().any(|export| export.name == scene.name))
            .collect()
    }

    pub fn unique_exported_scene(&self) -> Result<&Scene, String> {
        let scenes: Vec<_> = self
            .exported_scenes()
            .into_iter()
            .filter(|scene| !scene.is_test())
            .collect();
        match scenes.as_slice() {
            [scene] => Ok(scene),
            [] => Err("program must export exactly one scene".into()),
            _ => Err("program exports more than one scene".into()),
        }
    }

    pub fn test_scenes(&self) -> Vec<&Scene> {
        self.scenes.iter().filter(|scene| scene.is_test()).collect()
    }

    /// Discovery after prepare: Skip out, then Only narrowing, then optional
    /// name and category filters. Order follows source declaration order.
    /// Category filters are OR: a scene matches if it includes any label.
    pub fn select_test_scenes(
        &self,
        name_filter: Option<&str>,
        category_filters: &[String],
    ) -> (Vec<&Scene>, Vec<(&Scene, String)>) {
        let tests: Vec<&Scene> = self.test_scenes();
        let mut skipped = Vec::new();
        let mut selected = Vec::new();
        for scene in &tests {
            if let Some(reason) = skip_reason(scene) {
                skipped.push((*scene, reason));
                continue;
            }
            selected.push(*scene);
        }
        if selected
            .iter()
            .any(|scene| scene.metadata.contains_key("Only"))
        {
            selected.retain(|scene| scene.metadata.contains_key("Only"));
        }
        if let Some(name) = name_filter {
            selected.retain(|scene| scene.name == name);
        }
        if !category_filters.is_empty() {
            let wanted: Vec<String> = category_filters
                .iter()
                .map(|category| normalize_label(category))
                .collect();
            selected.retain(|scene| {
                category_values(scene)
                    .iter()
                    .any(|value| wanted.iter().any(|label| label == value))
            });
        }
        (selected, skipped)
    }
}

/// Default per-space drain deadline when a test scene omits `Timeout`.
pub const DEFAULT_TEST_TIMEOUT_MS: u64 = 5000;

fn skip_reason(scene: &Scene) -> Option<String> {
    let value = scene.metadata.get("Skip")?;
    let reason = value
        .get("reason")
        .and_then(Json::as_str)
        .unwrap_or("skipped")
        .to_string();
    Some(reason)
}

fn category_values(scene: &Scene) -> Vec<String> {
    let Some(value) = scene.metadata.get("Category") else {
        return Vec::new();
    };
    let values = value.get("values").unwrap_or(value);
    match values {
        Json::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(normalize_label))
            .collect(),
        other => other
            .as_str()
            .map(|text| vec![normalize_label(text)])
            .unwrap_or_default(),
    }
}

fn normalize_label(text: &str) -> String {
    let text = text.strip_prefix('@').unwrap_or(text);
    if let Some(inner) = text.strip_prefix("s\"") {
        return inner.trim_end_matches('"').to_string();
    }
    text.to_string()
}

impl Contract {
    pub fn start_phase(&self) -> Option<&Phase> {
        let starts: Vec<_> = self.phases.iter().filter(|phase| phase.start).collect();
        if starts.len() == 1 {
            Some(starts[0])
        } else {
            None
        }
    }

    pub fn phase(&self, name: &str) -> Option<&Phase> {
        self.phases.iter().find(|phase| phase.name == name)
    }
}

impl Component {
    pub fn start_state(&self) -> Option<&State> {
        let starts: Vec<_> = self.states.iter().filter(|state| state.start).collect();
        if starts.len() == 1 {
            Some(starts[0])
        } else {
            None
        }
    }

    pub fn port(&self, name: &str) -> Option<&Port> {
        self.ports.iter().find(|port| port.name == name)
    }
}

pub fn ping_program() -> Program {
    serde_json::from_value(serde_json::json!({
        "kind": "program",
        "imports": [],
        "exports": [
            {"kind": "export", "name": "Child"},
            {"kind": "export", "name": "Ping"},
            {"kind": "export", "name": "Main"}
        ],
        "components": [
            {
                "kind": "component",
                "name": "Child",
                "fields": [],
                "ports": [],
                "states": [{
                    "kind": "state",
                    "name": "Idle",
                    "start": true,
                    "handlers": [{
                        "kind": "handler",
                        "pattern": ping_pattern("Ping"),
                        "body": [{
                            "kind": "sendUp",
                            "message": ping_object("Pong")
                        }]
                    }]
                }]
            },
            {
                "kind": "component",
                "name": "Ping",
                "fields": [{
                    "kind": "field",
                    "name": "heard",
                    "pattern": {"kind": "type", "type": "number"},
                    "init": {"kind": "number", "value": 0}
                }],
                "ports": [{
                    "kind": "port",
                    "component": "Child",
                    "name": "child"
                }],
                "states": [{
                    "kind": "state",
                    "name": "Idle",
                    "start": true,
                    "handlers": [
                        {
                            "kind": "handler",
                            "pattern": ping_pattern("Ping"),
                            "body": [{
                                "kind": "sendTo",
                                "port": "child",
                                "message": ping_object("Ping")
                            }]
                        },
                        {
                            "kind": "handler",
                            "pattern": ping_pattern("Pong"),
                            "body": [{
                                "kind": "assign",
                                "field": "heard",
                                "expression": {"kind": "reference", "name": "n"}
                            }]
                        }
                    ]
                }]
            }
        ],
        "scenes": [{
            "kind": "scene",
            "name": "Main",
            "root": {
                "kind": "instance",
                "component": "Ping",
                "key": null,
                "children": [{
                    "kind": "instance",
                    "component": "Child",
                    "key": "child",
                    "children": []
                }]
            }
        }]
    }))
    .expect("ping program")
}

pub fn ping_pattern(kind: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": "then",
        "patterns": [
            {"kind": "symbol", "name": kind},
            {
                "kind": "variable",
                "name": "n",
                "pattern": {"kind": "type", "type": "number"}
            }
        ]
    })
}

pub fn ping_object(kind: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": "sequence",
        "items": [
            {"kind": "symbol", "name": kind},
            {"kind": "reference", "name": "n"}
        ]
    })
}
