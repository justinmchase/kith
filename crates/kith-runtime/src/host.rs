use crate::doc::{self, Doc};
use crate::error::Error;
use serde_json::Value as Json;
use std::collections::HashMap;
use std::rc::Rc;
use uffda_heap::{Arena, Mutation, Rootable};
use uffda_runtime::codec::data::{DataDocument, DataLimits};
use uffda_runtime::environment::Environment;
use uffda_runtime::evaluate::Evaluation;
use uffda_runtime::expression::Expression;
use uffda_runtime::json;
use uffda_runtime::pattern::{MatchKind, Pattern, PatternMatch};
use uffda_runtime::runtime::RuleExecution;
use uffda_runtime::value::Value;

/// Byte prefix of a stored instance hold. Programs never see these bytes:
/// evaluation materializes a hold as a branded opaque value.
pub(crate) const HOLD_PREFIX: &[u8] = b"\0kith.hold\0";
const HOLD_BRAND: &str = "kith.instance";
const HOLD_TOKEN_PREFIX: &str = "kith.hold.";

/// Live hold tokens for one evaluation or match. A reconstructed object,
/// including `{ kind, seal }`, is not in this table.
#[derive(Clone, Default)]
pub(crate) struct HoldTable {
    by_token: HashMap<String, Doc>,
    by_bytes: HashMap<Vec<u8>, String>,
}

impl HoldTable {
    pub(crate) fn insert(&mut self, token: String, hold: Doc) {
        if let Some(bytes) = doc::as_bytes(&hold) {
            self.by_bytes.insert(bytes, token.clone());
        }
        self.by_token.insert(token, hold);
    }

    pub(crate) fn token_for(&self, doc: &Doc) -> Option<&str> {
        let bytes = doc::as_bytes(doc)?;
        self.by_bytes.get(&bytes).map(String::as_str)
    }

    pub(crate) fn hold_for(&self, token: &str) -> Option<&Doc> {
        self.by_token.get(token)
    }
}

pub(crate) fn hold_bytes(token: &str) -> Doc {
    let mut bytes = HOLD_PREFIX.to_vec();
    bytes.extend_from_slice(token.as_bytes());
    doc::bytes(bytes)
}

pub(crate) fn hold_token(doc: &Doc) -> Option<String> {
    let bytes = doc::as_bytes(doc)?;
    let token = bytes.strip_prefix(HOLD_PREFIX)?;
    String::from_utf8(token.to_vec()).ok()
}

pub(crate) fn is_hold_bytes(doc: &Doc) -> bool {
    hold_token(doc).is_some()
}

/// JSON projection of a hold. The token stays off the program-visible value.
pub(crate) fn redacted_hold() -> Json {
    serde_json::json!({ "kind": "kith.instance" })
}

/// The Kith grammar embeds Uffda expression syntax as JSON. This parses that
/// tree into the native expression AST.
pub fn parse_expression(ast: &Json) -> Result<Expression, Error> {
    json::from_str(&ast.to_string()).map_err(|error| Error::new(error.to_string()))
}

/// The Kith grammar embeds Uffda pattern syntax as JSON. This parses that
/// tree into the native pattern AST.
pub fn parse_pattern(ast: &Json) -> Result<Pattern, Error> {
    json::from_str(&ast.to_string()).map_err(|error| Error::new(error.to_string()))
}

/// External edge: existing callers pass JSON bindings. The evaluation itself
/// runs on data-codec documents.
pub fn evaluate(expression: &Json, bindings: &HashMap<String, Json>) -> Result<Json, Error> {
    let bindings = json_bindings(bindings)?;
    doc::to_json(&evaluate_document(expression, &bindings)?)
}

pub fn evaluate_document(expression: &Json, bindings: &HashMap<String, Doc>) -> Result<Doc, Error> {
    evaluate_document_holds(expression, bindings, None)
}

pub(crate) fn evaluate_document_holds(
    expression: &Json,
    bindings: &HashMap<String, Doc>,
    holds: Option<&HoldTable>,
) -> Result<Doc, Error> {
    let expression = parse_expression(expression)?;
    let captured = bindings.clone();
    let table = holds.cloned();
    let mut evaluation = Evaluation::with_environment(expression, |mc| {
        let values = captured
            .iter()
            .map(|(name, value)| {
                (
                    Rc::<str>::from(name.as_str()),
                    materialize_doc(value, mc, table.as_ref()),
                )
            })
            .collect();
        Environment::new(mc, None, values)
    });
    let result = evaluation
        .finish()
        .map_err(|error| Error::new(error.to_string()))?;
    evaluation
        .read_with_provenance(&result, |value| document_from_value(value, holds))
        .map_err(|error| Error::new(error.to_string()))?
}

/// Evaluate `expression` and return the live hold token only when the result
/// is a genuine branded instance value. A byte copy of a hold has no brand.
pub(crate) fn evaluate_hold_token(
    expression: &Json,
    bindings: &HashMap<String, Doc>,
    holds: &HoldTable,
) -> Result<Option<String>, Error> {
    let expression = parse_expression(expression)?;
    let captured = bindings.clone();
    let table = holds.clone();
    let mut evaluation = Evaluation::with_environment(expression, |mc| {
        let values = captured
            .iter()
            .map(|(name, value)| {
                (
                    Rc::<str>::from(name.as_str()),
                    materialize_doc(value, mc, Some(&table)),
                )
            })
            .collect();
        Environment::new(mc, None, values)
    });
    let result = evaluation
        .finish()
        .map_err(|error| Error::new(error.to_string()))?;
    evaluation
        .read_with_provenance(&result, |value| {
            Ok(branded_hold_token(value).filter(|token| holds.hold_for(token).is_some()))
        })
        .map_err(|error| Error::new(error.to_string()))?
}

pub(crate) fn reject_hold(name: &str, value: &Doc) -> Result<(), Error> {
    if is_hold_bytes(value) {
        Err(Error::new(format!("{name} expected bytes")))
    } else {
        Ok(())
    }
}

/// External edge: existing callers pass a JSON message. Matching runs on a
/// data-codec document.
pub fn match_message(
    pattern: &Json,
    message: &Json,
) -> Result<Option<HashMap<String, Json>>, Error> {
    let matched = match_document(pattern, &doc::from_json(message)?)?;
    match matched {
        None => Ok(None),
        Some(bindings) => Ok(Some(json_map(bindings)?)),
    }
}

/// `@Name` in a handler is `{ kind: "symbol", name }`. Uffda's equal pattern
/// does not match a symbol, so the name is checked here and the node is
/// rewritten to `{ kind: "type", type: "symbol" }` before `parse_pattern`.
pub fn uffda_pattern(pattern: &Json) -> Json {
    let mut pattern = pattern.clone();
    rewrite_symbol_patterns(&mut pattern);
    pattern
}

fn rewrite_symbol_patterns(value: &mut Json) {
    if value.get("kind").and_then(Json::as_str) == Some("symbol") {
        *value = serde_json::json!({"kind": "type", "type": "symbol"});
        return;
    }
    match value {
        Json::Array(items) => {
            for item in items {
                rewrite_symbol_patterns(item);
            }
        }
        Json::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            for key in keys {
                if let Some(child) = map.get_mut(&key) {
                    rewrite_symbol_patterns(child);
                }
            }
        }
        _ => {}
    }
}

/// A `{ kind: "symbol", name }` prefix matches only that registry symbol.
/// Patterns with no symbol prefix agree with any message.
pub fn symbol_names_match(pattern: &Json, message: &Doc) -> bool {
    symbol_names_agree(pattern, message)
}

fn symbol_names_agree(pattern: &Json, message: &Doc) -> bool {
    let Some(kind) = pattern.get("kind").and_then(Json::as_str) else {
        return true;
    };
    match kind {
        "symbol" => {
            pattern.get("name").and_then(Json::as_str) == doc::as_symbol(message).as_deref()
        }
        "then" => {
            let Some(patterns) = pattern.get("patterns").and_then(Json::as_array) else {
                return true;
            };
            let Some(items) = doc::items(message) else {
                return false;
            };
            if items.len() != patterns.len() {
                return false;
            }
            patterns
                .iter()
                .zip(items.iter())
                .all(|(pattern, item)| symbol_names_agree(pattern, item))
        }
        "over" => pattern
            .get("keys")
            .and_then(Json::as_object)
            .map(|keys| {
                keys.iter().all(|(name, child)| {
                    doc::get(message, name)
                        .map(|value| symbol_names_agree(child, &value))
                        .unwrap_or(true)
                })
            })
            .unwrap_or(true),
        "variable" => pattern
            .get("pattern")
            .map(|inner| symbol_names_agree(inner, message))
            .unwrap_or(true),
        "and" => pattern
            .get("patterns")
            .and_then(Json::as_array)
            .map(|items| items.iter().all(|item| symbol_names_agree(item, message)))
            .unwrap_or(true),
        _ => true,
    }
}

pub fn match_document(
    pattern: &Json,
    message: &Doc,
) -> Result<Option<HashMap<String, Doc>>, Error> {
    match_document_holds(pattern, message, None)
}

pub(crate) fn match_document_holds(
    pattern: &Json,
    message: &Doc,
    holds: Option<&HoldTable>,
) -> Result<Option<HashMap<String, Doc>>, Error> {
    if !symbol_names_match(pattern, message) {
        return Ok(None);
    }
    let pattern = parse_pattern(&uffda_pattern(pattern))?;
    let iterable = match &pattern {
        Pattern::Then { patterns } => {
            let Some(values) = doc::items(message) else {
                return Ok(None);
            };
            if values.len() != patterns.len() {
                return Ok(None);
            }
            true
        }
        _ => false,
    };
    let names = binding_names(&pattern);
    let message = message.clone();
    let mut arena: Arena<Rootable![RuleExecution<'_>]> = Arena::new(|mc| {
        let input = if iterable {
            doc::items(&message)
                .unwrap_or_default()
                .iter()
                .map(|item| materialize_doc(item, mc, holds))
                .collect()
        } else {
            vec![materialize_doc(&message, mc, holds)]
        };
        RuleExecution::for_pattern(mc, pattern, input)
    });
    loop {
        let done = arena
            .mutate_root(|mc, execution| execution.step(mc))
            .map_err(|error| Error::new(error.to_string()))?;
        if done {
            break;
        }
    }
    arena.mutate(|_, execution| {
        let matched = execution
            .result()
            .ok_or_else(|| Error::new("missing match"))?;
        if matched.kind != MatchKind::Ok {
            return Ok(None);
        }
        let mut bindings = HashMap::new();
        for name in names {
            if let Some(value) = binding_value(&matched, &name) {
                bindings.insert(name, document_from_value(value, holds)?);
            }
        }
        Ok(Some(bindings))
    })
}

/// Match a stored field as one scalar value. Uffda Maybe (`number?`) that
/// skips a present non-null value is not a match: optional means null or T.
/// External edge: existing callers pass JSON.
pub fn match_field(pattern: &Json, value: &Json) -> Result<bool, Error> {
    match_field_document(pattern, &doc::from_json(value)?)
}

pub fn match_field_document(pattern: &Json, value: &Doc) -> Result<bool, Error> {
    if !symbol_names_match(pattern, value) {
        return Ok(false);
    }
    let pattern = parse_pattern(&uffda_pattern(pattern))?;
    let value = value.clone();
    let mut arena: Arena<Rootable![RuleExecution<'_>]> = Arena::new(|mc| {
        RuleExecution::for_pattern(mc, pattern, vec![materialize_doc(&value, mc, None)])
    });
    loop {
        let done = arena
            .mutate_root(|mc, execution| execution.step(mc))
            .map_err(|error| Error::new(error.to_string()))?;
        if done {
            break;
        }
    }
    let is_null = doc::is_null(&value);
    arena.mutate(|_, execution| {
        let matched = execution
            .result()
            .ok_or_else(|| Error::new("missing match"))?;
        if matched.kind != MatchKind::Ok {
            return Ok(false);
        }
        let consumed = matched.end > matched.start;
        Ok(consumed || is_null)
    })
}

pub(crate) fn materialize_doc<'gc>(
    doc: &Doc,
    mc: &Mutation<'gc>,
    holds: Option<&HoldTable>,
) -> Value<'gc> {
    if let Some(table) = holds {
        if let Some(token) = table.token_for(doc) {
            return Value::Null
                .with_brand(mc, HOLD_BRAND)
                .with_brand(mc, format!("{HOLD_TOKEN_PREFIX}{token}"));
        }
    }
    if let Some(items) = doc::items(doc) {
        return Value::array(
            mc,
            items
                .iter()
                .map(|item| materialize_doc(item, mc, holds))
                .collect(),
        );
    }
    if let Some(entries) = doc::entries(doc) {
        return Value::association(
            mc,
            entries
                .into_iter()
                .map(|(key, value)| {
                    (
                        doc::string(key).materialize(mc),
                        materialize_doc(&value, mc, holds),
                    )
                })
                .collect(),
        );
    }
    doc.materialize(mc)
}

pub(crate) fn document_from_value(
    value: Value<'_>,
    holds: Option<&HoldTable>,
) -> Result<Doc, Error> {
    if let Some(table) = holds {
        if let Some(token) = branded_hold_token(value) {
            if let Some(hold) = table.hold_for(&token) {
                return Ok(hold.clone());
            }
        }
    }
    match value.raw() {
        Value::Array(items) => {
            let items = items.borrow();
            let mut docs = Vec::with_capacity(items.len());
            for item in items.iter().copied() {
                docs.push(document_from_value(item, holds)?);
            }
            Ok(doc::array(docs))
        }
        Value::Object(object) => {
            let object = object.borrow();
            let mut entries = Vec::new();
            for (key, child) in object.entries() {
                let Some(name) = key.as_string().and_then(|text| text.to_utf8().ok()) else {
                    return DataDocument::from_value(value.raw(), DataLimits::default())
                        .map_err(|error| Error::new(error.to_string()));
                };
                entries.push((name, document_from_value(*child, holds)?));
            }
            Ok(doc::object(entries))
        }
        Value::Set(items) => {
            let items = items.borrow();
            let mut docs = Vec::with_capacity(items.len());
            for item in items.iter().copied() {
                docs.push(document_from_value(item, holds)?);
            }
            Ok(doc::set(docs))
        }
        _ => {
            let document = DataDocument::from_value(value.raw(), DataLimits::default())
                .map_err(|error| Error::new(error.to_string()))?;
            Ok(taint_unbranded_hold(document, holds))
        }
    }
}

/// Unbranded bytes that copy a live hold are not instance values. Drop the
/// token so a later materialize cannot brand the copy.
fn taint_unbranded_hold(document: Doc, holds: Option<&HoldTable>) -> Doc {
    let Some(table) = holds else {
        return document;
    };
    if table.token_for(&document).is_some() {
        doc::bytes(Vec::new())
    } else {
        document
    }
}

fn branded_hold_token(value: Value<'_>) -> Option<String> {
    if matches!(value, Value::Located(_)) {
        return branded_hold_token(value.raw());
    }
    let Value::Branded(branded) = value else {
        return None;
    };
    if !branded.symbols.iter().any(|symbol| symbol == HOLD_BRAND) {
        return None;
    }
    branded.symbols.iter().find_map(|symbol| {
        let text = symbol.to_utf8().ok()?;
        text.strip_prefix(HOLD_TOKEN_PREFIX).map(str::to_string)
    })
}

fn json_bindings(bindings: &HashMap<String, Json>) -> Result<HashMap<String, Doc>, Error> {
    bindings
        .iter()
        .map(|(name, value)| Ok((name.clone(), doc::from_json(value)?)))
        .collect()
}

fn json_map(bindings: HashMap<String, Doc>) -> Result<HashMap<String, Json>, Error> {
    bindings
        .into_iter()
        .map(|(name, value)| Ok((name, doc::to_json(&value)?)))
        .collect()
}

fn binding_value<'a>(
    matched: &PatternMatch<'a>,
    name: &str,
) -> Option<uffda_runtime::value::Value<'a>> {
    if let Some(value) = matched.environment.get(name) {
        return Some(value);
    }
    matched
        .children
        .as_slice()
        .iter()
        .find_map(|child| binding_value(child, name))
}

fn binding_names(pattern: &Pattern) -> Vec<String> {
    let mut names = Vec::new();
    collect_names(pattern, &mut names);
    names
}

fn collect_names(pattern: &Pattern, names: &mut Vec<String>) {
    match pattern {
        Pattern::Variable { name, pattern } => {
            names.push(name.clone());
            collect_names(pattern, names);
        }
        Pattern::And { patterns }
        | Pattern::Then { patterns }
        | Pattern::Or { patterns }
        | Pattern::Pipeline { steps: patterns } => {
            for pattern in patterns {
                collect_names(pattern, names);
            }
        }
        Pattern::Maybe { pattern }
        | Pattern::Not { pattern }
        | Pattern::Lookahead { pattern }
        | Pattern::Skip { pattern }
        | Pattern::Into { pattern }
        | Pattern::Except { pattern }
        | Pattern::Quantifier { pattern, .. }
        | Pattern::Projection { pattern, .. }
        | Pattern::Recover { pattern, .. } => collect_names(pattern, names),
        Pattern::Over { keys, rest } => {
            if let Some(keys) = keys {
                for (_, pattern) in keys {
                    collect_names(pattern, names);
                }
            }
            if let Some(rest) = rest {
                for clause in rest {
                    if let uffda_runtime::pattern::OverRestClause::Pattern { key, value, .. } =
                        clause
                    {
                        collect_names(key, names);
                        collect_names(value, names);
                    }
                }
            }
        }
        Pattern::Switch {
            default: Some(default),
            ..
        } => collect_names(default, names),
        Pattern::Resolve { args, .. } => {
            for pattern in args {
                collect_names(pattern, names);
            }
        }
        _ => {}
    }
}
