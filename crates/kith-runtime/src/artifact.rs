use crate::ast::Program;
use crate::error::Error;

/// Load a `.kith.ast` data-codec record into a [`Program`].
///
/// Accepts the versioned document `kith compile` writes (`program` field) and
/// a bare program record. This is the precompiled-AST run mode. It does not
/// parse `.kith` source.
pub fn program_from_artifact(text: &str) -> Result<Program, Error> {
    let value = crate::codec::decode(text)?;
    let program = value.get("program").cloned().unwrap_or(value);
    serde_json::from_value(program).map_err(|error| Error::new(error.to_string()))
}
