//! Host reflection of a prepared program and a running instance tree.
//!
//! Observation only: these functions do not send, assign, or run a turn.

use crate::ast::{
    Attribute, Component, Contract, Decorator, Field, FieldRule, Handler, Phase, Program, Scene,
    SceneParameter, Statement,
};
use crate::dispatch::ActorId;
use crate::interpreter::{field_in_state, InstanceState, World};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// Declaration reflection of a prepared program.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgramReflection {
    pub decorators: Vec<DecoratorReflection>,
    pub contracts: Vec<ContractReflection>,
    pub components: Vec<KindReflection>,
    pub scenes: Vec<SceneReflection>,
}

/// One decorator declaration, including parameter pattern and body AST.
#[derive(Clone, Debug, PartialEq)]
pub struct DecoratorReflection {
    pub name: String,
    pub pattern: Json,
    pub expression: Json,
}

/// One contract declaration, including phase transition patterns.
#[derive(Clone, Debug, PartialEq)]
pub struct ContractReflection {
    pub name: String,
    pub phases: Vec<PhaseReflection>,
    pub attributes: Vec<AttributeReflection>,
    pub metadata: BTreeMap<String, Json>,
}

/// One contract phase.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseReflection {
    pub name: String,
    pub start: bool,
    pub transitions: Vec<PhaseTransitionReflection>,
}

/// One `in` or `out` transition of a contract phase.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseTransitionReflection {
    pub kind: String,
    pub pattern: Json,
    pub target: String,
}

/// One component kind, down to field, handler, and expression AST.
#[derive(Clone, Debug, PartialEq)]
pub struct KindReflection {
    pub name: String,
    pub fulfills: Vec<String>,
    pub fields: Vec<FieldDeclReflection>,
    pub ports: Vec<PortDeclReflection>,
    pub states: Vec<StateReflection>,
    pub attributes: Vec<AttributeReflection>,
    pub metadata: BTreeMap<String, Json>,
}

/// One declared field, including pattern and init AST.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldDeclReflection {
    pub name: String,
    pub pattern: Option<Json>,
    pub init: Option<Json>,
    pub rules: Option<Vec<FieldRule>>,
}

/// One declared port.
#[derive(Clone, Debug, PartialEq)]
pub struct PortDeclReflection {
    pub name: String,
    pub component: String,
}

/// One declared state and its handlers.
#[derive(Clone, Debug, PartialEq)]
pub struct StateReflection {
    pub name: String,
    pub start: bool,
    pub named: bool,
    pub handlers: Vec<HandlerReflection>,
}

/// One handler, including pattern AST and body statements.
#[derive(Clone, Debug, PartialEq)]
pub struct HandlerReflection {
    pub pattern: Json,
    pub item: Option<Json>,
    pub route: Vec<String>,
    pub body: Vec<Statement>,
}

/// One applied attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeReflection {
    pub name: String,
    pub args: Vec<Json>,
}

/// One scene declaration.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneReflection {
    pub name: String,
    pub parameters: Vec<SceneParameter>,
    pub root: crate::ast::Instance,
    pub attributes: Vec<AttributeReflection>,
    pub metadata: BTreeMap<String, Json>,
}

/// One live instance.
#[derive(Clone, Debug, PartialEq)]
pub struct InstanceReflection {
    pub id: ActorId,
    pub kind: String,
    pub parent: Option<ActorId>,
    pub state: String,
    pub completed: bool,
    pub completion: Option<Json>,
    pub fields: Vec<LiveFieldReflection>,
    pub ports: Vec<LivePortReflection>,
    pub children: Vec<ChildReflection>,
    pub metadata: BTreeMap<String, Json>,
    pub fulfills: Vec<String>,
}

/// One in-scope field and its current value.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveFieldReflection {
    pub name: String,
    pub value: Json,
}

/// One declared port and the child that fills it, if any.
#[derive(Clone, Debug, PartialEq)]
pub struct LivePortReflection {
    pub name: String,
    pub component: String,
    pub child: Option<ActorId>,
}

/// One child in the has-a tree, nested to the leaves.
#[derive(Clone, Debug, PartialEq)]
pub struct ChildReflection {
    pub id: ActorId,
    pub kind: String,
    pub port: Option<String>,
    pub key: Json,
    pub children: Vec<ChildReflection>,
}

/// Reflect every declaration on a prepared program.
pub fn reflect_program(program: &Program) -> ProgramReflection {
    ProgramReflection {
        decorators: program.decorators.iter().map(reflect_decorator).collect(),
        contracts: program.contracts.iter().map(reflect_contract).collect(),
        components: program.components.iter().map(reflect_component).collect(),
        scenes: program.scenes.iter().map(reflect_scene).collect(),
    }
}

/// Reflect one component kind. Unknown names return `None`.
pub fn reflect_kind(program: &Program, name: &str) -> Option<KindReflection> {
    program.component(name).map(reflect_component)
}

/// Reflect one live instance. Unknown or destroyed handles return `None`.
pub fn reflect_instance(world: &World, id: ActorId) -> Option<InstanceReflection> {
    let instance = world.instance_state(id)?;
    Some(instance_reflection(world, id, instance))
}

/// Reflect the live tree from the current root.
pub fn reflect_tree(world: &World) -> Option<InstanceReflection> {
    reflect_instance(world, world.root_id())
}

impl World {
    /// Reflect every declaration on this world's prepared program.
    pub fn reflect_program(&self) -> ProgramReflection {
        reflect_program(self.prepared_program())
    }

    /// Reflect one component kind on this world's prepared program.
    pub fn reflect_kind(&self, name: &str) -> Option<KindReflection> {
        reflect_kind(self.prepared_program(), name)
    }

    /// Reflect one live instance.
    pub fn reflect_instance(&self, id: ActorId) -> Option<InstanceReflection> {
        reflect_instance(self, id)
    }

    /// Reflect the live tree from the current root.
    pub fn reflect_tree(&self) -> Option<InstanceReflection> {
        reflect_tree(self)
    }
}

fn reflect_decorator(decorator: &Decorator) -> DecoratorReflection {
    DecoratorReflection {
        name: decorator.name.clone(),
        pattern: decorator.pattern.clone(),
        expression: decorator.expression.clone(),
    }
}

fn reflect_contract(contract: &Contract) -> ContractReflection {
    ContractReflection {
        name: contract.name.clone(),
        phases: contract.phases.iter().map(reflect_phase).collect(),
        attributes: contract.attributes.iter().map(reflect_attribute).collect(),
        metadata: contract.metadata.clone(),
    }
}

fn reflect_phase(phase: &Phase) -> PhaseReflection {
    PhaseReflection {
        name: phase.name.clone(),
        start: phase.start,
        transitions: phase
            .transitions
            .iter()
            .map(|transition| PhaseTransitionReflection {
                kind: transition.kind.clone(),
                pattern: transition.pattern.clone(),
                target: transition.target.clone(),
            })
            .collect(),
    }
}

fn reflect_component(component: &Component) -> KindReflection {
    KindReflection {
        name: component.name.clone(),
        fulfills: component.fulfills.clone(),
        fields: component.fields.iter().map(reflect_field).collect(),
        ports: component
            .ports
            .iter()
            .map(|port| PortDeclReflection {
                name: port.name.clone(),
                component: port.component.clone(),
            })
            .collect(),
        states: component
            .states
            .iter()
            .map(|state| StateReflection {
                name: state.name.clone(),
                start: state.start,
                named: state.named,
                handlers: state.handlers.iter().map(reflect_handler).collect(),
            })
            .collect(),
        attributes: component.attributes.iter().map(reflect_attribute).collect(),
        metadata: component.metadata.clone(),
    }
}

fn reflect_field(field: &Field) -> FieldDeclReflection {
    FieldDeclReflection {
        name: field.name.clone(),
        pattern: field.pattern.clone(),
        init: field.init.clone(),
        rules: field.rules.clone(),
    }
}

fn reflect_handler(handler: &Handler) -> HandlerReflection {
    HandlerReflection {
        pattern: handler.pattern.clone(),
        item: handler.item.clone(),
        route: handler.route.clone(),
        body: handler.body.clone(),
    }
}

fn reflect_attribute(attribute: &Attribute) -> AttributeReflection {
    AttributeReflection {
        name: attribute.name.clone(),
        args: attribute.args.clone(),
    }
}

fn reflect_scene(scene: &Scene) -> SceneReflection {
    SceneReflection {
        name: scene.name.clone(),
        parameters: scene.parameters.clone(),
        root: scene.root.clone(),
        attributes: scene.attributes.iter().map(reflect_attribute).collect(),
        metadata: scene.metadata.clone(),
    }
}

fn instance_reflection(world: &World, id: ActorId, instance: &InstanceState) -> InstanceReflection {
    let program = world.prepared_program();
    let component = program.component(&instance.kind);
    let fields = live_fields(component, instance);
    let ports = live_ports(component, instance);
    InstanceReflection {
        id,
        kind: instance.kind.clone(),
        parent: instance.parent,
        state: instance.state.clone(),
        completed: instance.completed,
        completion: instance.completion_json.clone(),
        fields,
        ports,
        children: child_tree(world, instance),
        metadata: component
            .map(|component| component.metadata.clone())
            .unwrap_or_default(),
        fulfills: component
            .map(|component| component.fulfills.clone())
            .unwrap_or_default(),
    }
}

fn live_fields(
    component: Option<&Component>,
    instance: &InstanceState,
) -> Vec<LiveFieldReflection> {
    let Some(component) = component else {
        return instance
            .field_json
            .iter()
            .map(|(name, value)| LiveFieldReflection {
                name: name.clone(),
                value: value.clone(),
            })
            .collect();
    };
    component
        .fields
        .iter()
        .filter(|field| field_in_state(field, &instance.state))
        .map(|field| LiveFieldReflection {
            name: field.name.clone(),
            value: instance
                .field_json
                .get(&field.name)
                .cloned()
                .unwrap_or(Json::Null),
        })
        .collect()
}

fn live_ports(component: Option<&Component>, instance: &InstanceState) -> Vec<LivePortReflection> {
    let Some(component) = component else {
        return Vec::new();
    };
    component
        .ports
        .iter()
        .map(|port| LivePortReflection {
            name: port.name.clone(),
            component: port.component.clone(),
            child: instance
                .children
                .iter()
                .find(|child| child.key.as_deref() == Some(port.name.as_str()))
                .map(|child| child.id),
        })
        .collect()
}

fn child_tree(world: &World, instance: &InstanceState) -> Vec<ChildReflection> {
    instance
        .children
        .iter()
        .map(|child| {
            let nested = world
                .instance_state(child.id)
                .map(|state| child_tree(world, state))
                .unwrap_or_default();
            ChildReflection {
                id: child.id,
                kind: child.component.clone(),
                port: child.key.clone(),
                key: crate::doc::to_json(&child.held_key).unwrap_or(Json::Null),
                children: nested,
            }
        })
        .collect()
}
