//! Embed compiled Kith program AST into a host Rust crate at build time.
//!
//! This is the **embed** step of **compile → embed → run** for a language
//! built on Kith (Coleslaw, or any other host). It is the same shape as
//! [`uffda_runtime::embed::rust`](https://docs.rs/uffda-runtime/0.11.1/uffda_runtime/embed/fn.rust.html),
//! one layer up: Kith embeds its Uffda grammar; a higher language embeds
//! `.kith` programs.
//!
//! Embed is an optimization beside run-from-source and run-from-precompiled
//! AST. Those dynamic paths stay. The `kith` CLI still parses and runs raw
//! `.kith` files. See the [crate root](crate) and `docs/embedding.md`.
//!
//! # When to use this
//!
//! 1. **Compile:** `kith compile <file.kith>` writes a `.kith.ast` data-codec
//!    record (original program AST on disk). Keep that step.
//! 2. **Embed:** in the host crate's `build.rs`, depend on **`kith-runtime`**
//!    as a build-dependency and call [`rust`]. Cargo does not run Kith's
//!    `build.rs` as your hook.
//! 3. **Run:** `include!` the generated file. Call `native_programs()` for a
//!    [`Program`](crate::ast::Program) constructed without codec decode, or
//!    decode `PROGRAMS` with [`crate::artifact::program_from_artifact`] when
//!    you want the original codec. Then [`crate::interpreter::World`] checks
//!    and runs that value.
//!
//! Do not enable `uffda-runtime`'s `embed-languages` feature. That flag only
//! embeds Uffda's own grammars into the `uffda` CLI.
//!
//! # What the generated Rust contains
//!
//! - **`PROGRAMS`**: original `.kith.ast` text via `include_str!` (logical
//!   `.kith` path → codec).
//! - **`native_programs()`** / **`native_program_N()`**: a
//!   [`Program`](crate::ast::Program) built in Rust. Expression and pattern
//!   trees are `serde_json::Value` nodes, not a codec decode.
//!
//! # What stays dynamic
//!
//! Embedding does not ahead-of-time compile turns into machine code. At
//! runtime the host still checks the program, interprets handlers, matches
//! messages, evaluates expressions, and dispatches actors. Parsing raw
//! `.kith` text stays on the `kith` CLI.
//!
//! # Example (`build.rs`)
//!
//! ```rust,ignore
//! fn main() {
//!     let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
//!         .join("kith_programs.rs");
//!     kith_runtime::embed::rust(kith_runtime::embed::Rust {
//!         artifact_root: "artifacts".into(), // tree of `.kith.ast` from `kith compile`
//!         authored_root: None,
//!         logical_root: "app".into(),
//!         out_file: out,
//!     })
//!     .expect("embed Kith program AST");
//! }
//! ```
//!
//! Then in the host crate: `include!(concat!(env!("OUT_DIR"), "/kith_programs.rs"));`

use crate::artifact::program_from_artifact;
use crate::ast::{
    Attribute, Component, ConstructArg, Contract, Decorator, Export, Field, FieldRule, Handler,
    Import, Instance, Phase, Port, Program, Scene, SceneParameter, State, Statement, Transition,
};
use serde_json::Value as Json;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Inputs for [`rust`]: compiled `.kith.ast` on disk → host Rust source.
///
/// Point [`Self::artifact_root`] at the directory that holds `kith compile`
/// output (files ending in `.kith.ast` only). [`Self::out_file`] is usually
/// `OUT_DIR/kith_programs.rs` for a later `include!`.
pub struct Rust {
    /// Directory tree of `*.kith.ast` files (`kith compile` output).
    pub artifact_root: PathBuf,
    /// When set, every `.kith` under this tree must have a matching artifact
    /// and every artifact must correspond to an authored `.kith`.
    pub authored_root: Option<PathBuf>,
    /// Logical path prefix without a trailing slash, for example `app`.
    pub logical_root: String,
    /// Destination `.rs` path (typically under `OUT_DIR`).
    pub out_file: PathBuf,
}

/// Failure embedding a Kith program AST into Rust source.
#[derive(Debug)]
pub enum Error {
    /// Filesystem failure while reading artifacts or writing the output file.
    Io(io::Error),
    /// Missing artifacts, a decode failure, or a tree with no `.kith.ast`.
    Message(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Write Rust source that embeds `.kith.ast` codec text and native programs.
///
/// # Why call this from `build.rs`
///
/// The embed transform is a public library API on `kith-runtime`. The host
/// crate lists `kith-runtime` as a build-dependency and invokes this function.
/// Cargo does not run the `kith` package's `build.rs` in place of yours.
///
/// # Preconditions
///
/// - [`Rust::artifact_root`] contains one or more **`.kith.ast`** records from
///   **`kith compile`**. JSON files are rejected.
/// - This does not replace compile-to-disk: keep emitting `.kith.ast`, then embed.
///
/// # Output
///
/// On success, [`Rust::out_file`] contains:
///
/// - `PROGRAMS` — original AST codecs (`include_str!`)
/// - `native_programs()` — native [`Program`](crate::ast::Program) constructors
pub fn rust(request: Rust) -> Result<(), Error> {
    println!("cargo:rerun-if-changed={}", request.artifact_root.display());
    let files = files_with_suffix(&request.artifact_root, ".kith.ast").map_err(|error| {
        Error::Message(format!(
            "Cannot embed compiled programs from {}: {error}. Run `kith compile` first.",
            request.artifact_root.display()
        ))
    })?;
    if files.is_empty() {
        return Err(Error::Message(format!(
            "No compiled `.kith.ast` artifacts under {}. JSON is not an embedding fallback.",
            request.artifact_root.display()
        )));
    }
    for file in &files {
        println!("cargo:rerun-if-changed={}", file.display());
    }

    if let Some(authored_root) = &request.authored_root {
        println!("cargo:rerun-if-changed={}", authored_root.display());
        let authored = files_with_suffix(authored_root, ".kith")?;
        for source in &authored {
            let relative = source.strip_prefix(authored_root).map_err(|_| {
                Error::Message(format!(
                    "authored path {} escapes {}",
                    source.display(),
                    authored_root.display()
                ))
            })?;
            let mut expected = request.artifact_root.join(relative);
            expected.set_extension("kith.ast");
            if !files.contains(&expected) {
                return Err(Error::Message(format!(
                    "Incomplete program artifacts: {} is missing.",
                    expected.display()
                )));
            }
        }
        if files.len() != authored.len() {
            return Err(Error::Message(
                "Compiled artifact tree contains stale entries not present in authored sources"
                    .into(),
            ));
        }
    }

    let logical_root = request.logical_root.trim_end_matches('/');
    let mut programs = Vec::new();
    for file in &files {
        let relative = file
            .strip_prefix(&request.artifact_root)
            .map_err(|_| {
                Error::Message(format!(
                    "artifact {} escapes {}",
                    file.display(),
                    request.artifact_root.display()
                ))
            })?
            .to_str()
            .ok_or_else(|| Error::Message("Non-UTF-8 program artifact path".into()))?
            .replace('\\', "/");
        let stem = relative
            .strip_suffix(".kith.ast")
            .ok_or_else(|| Error::Message("Invalid program artifact extension".into()))?;
        let logical = if logical_root.is_empty() {
            format!("{stem}.kith")
        } else {
            format!("{logical_root}/{stem}.kith")
        };
        let text = fs::read_to_string(file)?;
        let program = program_from_artifact(&text)
            .map_err(|error| Error::Message(format!("{}: {error}", file.display())))?;
        let absolute = file.canonicalize()?;
        let absolute = absolute
            .to_str()
            .ok_or_else(|| Error::Message("Non-UTF-8 artifact path".into()))?
            .replace('\\', "/");
        programs.push(ProgramEmit {
            logical,
            absolute,
            program,
        });
    }

    let mut source = String::new();
    source.push_str("// @generated by kith_runtime::embed::rust — do not edit.\n");
    source.push_str("#[allow(clippy::all, dead_code, unused_imports)]\n");
    source.push_str("/// Original `.kith.ast` codec records (logical path, codec text).\n");
    source.push_str("pub const PROGRAMS: &[(&str, &str)] = &[\n");
    for program in &programs {
        let _ = writeln!(
            source,
            "    ({:?}, include_str!({:?})),",
            program.logical, program.absolute
        );
    }
    source.push_str("];\n\n");

    source.push_str("/// Native [`kith_runtime::ast::Program`] values for each embedded AST.\n");
    source.push_str(
        "pub fn native_programs() -> Vec<(&'static str, kith_runtime::ast::Program)> {\n",
    );
    source.push_str("    vec![\n");
    for (index, program) in programs.iter().enumerate() {
        let _ = writeln!(
            source,
            "        ({:?}, native_program_{index}()),",
            program.logical
        );
    }
    source.push_str("    ]\n}\n\n");

    for (index, program) in programs.iter().enumerate() {
        let _ = writeln!(
            source,
            "fn native_program_{index}() -> kith_runtime::ast::Program {{"
        );
        emit_program(&mut source, &program.program)?;
        source.push_str("}\n\n");
    }

    if let Some(parent) = request.out_file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&request.out_file, source)?;
    Ok(())
}

struct ProgramEmit {
    logical: String,
    absolute: String,
    program: Program,
}

fn emit_program(source: &mut String, program: &Program) -> Result<(), Error> {
    source.push_str("    kith_runtime::ast::Program {\n");
    emit_string_field(source, "kind", &program.kind, 2);
    emit_imports(source, &program.imports);
    emit_exports(source, &program.exports);
    emit_decorators(source, &program.decorators)?;
    emit_contracts(source, &program.contracts)?;
    emit_components(source, &program.components)?;
    emit_scenes(source, &program.scenes)?;
    emit_string_list(source, "functions", &program.functions, 2);
    emit_string_list(source, "rules", &program.rules, 2);
    emit_string_list(source, "host_kinds", &program.host_kinds, 2);
    source.push_str("    }\n");
    Ok(())
}

fn emit_string_field(source: &mut String, name: &str, value: &str, indent: usize) {
    pad(source, indent);
    let _ = writeln!(source, "{name}: {value:?}.to_string(),");
}

fn emit_string_list(source: &mut String, name: &str, values: &[String], indent: usize) {
    pad(source, indent);
    source.push_str(name);
    source.push_str(": vec![");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            source.push_str(", ");
        }
        let _ = write!(source, "{value:?}.to_string()");
    }
    source.push_str("],\n");
}

fn emit_imports(source: &mut String, imports: &[Import]) {
    pad(source, 2);
    source.push_str("imports: vec![");
    if imports.is_empty() {
        source.push_str("],\n");
        return;
    }
    source.push('\n');
    for import in imports {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Import {\n");
        emit_string_field(source, "kind", &import.kind, 4);
        emit_string_field(source, "module_url", &import.module_url, 4);
        emit_string_list(source, "names", &import.names, 4);
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
}

fn emit_exports(source: &mut String, exports: &[Export]) {
    pad(source, 2);
    source.push_str("exports: vec![");
    if exports.is_empty() {
        source.push_str("],\n");
        return;
    }
    source.push('\n');
    for export in exports {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Export {\n");
        emit_string_field(source, "kind", &export.kind, 4);
        emit_string_field(source, "name", &export.name, 4);
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
}

fn emit_decorators(source: &mut String, decorators: &[Decorator]) -> Result<(), Error> {
    pad(source, 2);
    source.push_str("decorators: vec![");
    if decorators.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for decorator in decorators {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Decorator {\n");
        emit_string_field(source, "kind", &decorator.kind, 4);
        emit_string_field(source, "name", &decorator.name, 4);
        pad(source, 4);
        source.push_str("pattern: ");
        emit_json(source, &decorator.pattern)?;
        source.push_str(",\n");
        pad(source, 4);
        source.push_str("expression: ");
        emit_json(source, &decorator.expression)?;
        source.push_str(",\n");
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
    Ok(())
}

fn emit_contracts(source: &mut String, contracts: &[Contract]) -> Result<(), Error> {
    pad(source, 2);
    source.push_str("contracts: vec![");
    if contracts.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for contract in contracts {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Contract {\n");
        emit_string_field(source, "kind", &contract.kind, 4);
        emit_string_field(source, "name", &contract.name, 4);
        emit_phases(source, &contract.phases)?;
        emit_attributes(source, "attributes", &contract.attributes, 4)?;
        emit_metadata(source, &contract.metadata, 4)?;
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
    Ok(())
}

fn emit_phases(source: &mut String, phases: &[Phase]) -> Result<(), Error> {
    pad(source, 4);
    source.push_str("phases: vec![");
    if phases.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for phase in phases {
        pad(source, 5);
        source.push_str("kith_runtime::ast::Phase {\n");
        emit_string_field(source, "kind", &phase.kind, 6);
        emit_string_field(source, "name", &phase.name, 6);
        pad(source, 6);
        let _ = writeln!(source, "start: {},", phase.start);
        emit_transitions(source, &phase.transitions)?;
        pad(source, 5);
        source.push_str("},\n");
    }
    pad(source, 4);
    source.push_str("],\n");
    Ok(())
}

fn emit_transitions(source: &mut String, transitions: &[Transition]) -> Result<(), Error> {
    pad(source, 6);
    source.push_str("transitions: vec![");
    if transitions.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for transition in transitions {
        pad(source, 7);
        source.push_str("kith_runtime::ast::Transition {\n");
        emit_string_field(source, "kind", &transition.kind, 8);
        pad(source, 8);
        source.push_str("pattern: ");
        emit_json(source, &transition.pattern)?;
        source.push_str(",\n");
        emit_string_field(source, "target", &transition.target, 8);
        pad(source, 7);
        source.push_str("},\n");
    }
    pad(source, 6);
    source.push_str("],\n");
    Ok(())
}

fn emit_components(source: &mut String, components: &[Component]) -> Result<(), Error> {
    pad(source, 2);
    source.push_str("components: vec![");
    if components.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for component in components {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Component {\n");
        emit_string_field(source, "kind", &component.kind, 4);
        emit_string_field(source, "name", &component.name, 4);
        emit_string_list(source, "fulfills", &component.fulfills, 4);
        emit_fields(source, &component.fields)?;
        emit_ports(source, &component.ports);
        emit_states(source, &component.states)?;
        emit_attributes(source, "attributes", &component.attributes, 4)?;
        emit_metadata(source, &component.metadata, 4)?;
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
    Ok(())
}

fn emit_fields(source: &mut String, fields: &[Field]) -> Result<(), Error> {
    pad(source, 4);
    source.push_str("fields: vec![");
    if fields.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for field in fields {
        pad(source, 5);
        source.push_str("kith_runtime::ast::Field {\n");
        emit_string_field(source, "kind", &field.kind, 6);
        emit_string_field(source, "name", &field.name, 6);
        emit_option_json(source, "pattern", field.pattern.as_ref(), 6)?;
        emit_option_json(source, "init", field.init.as_ref(), 6)?;
        emit_option_rules(source, field.rules.as_deref(), 6)?;
        pad(source, 5);
        source.push_str("},\n");
    }
    pad(source, 4);
    source.push_str("],\n");
    Ok(())
}

fn emit_option_rules(
    source: &mut String,
    rules: Option<&[FieldRule]>,
    indent: usize,
) -> Result<(), Error> {
    pad(source, indent);
    source.push_str("rules: ");
    let Some(rules) = rules else {
        source.push_str("None,\n");
        return Ok(());
    };
    source.push_str("Some(vec![");
    if rules.is_empty() {
        source.push_str("]),\n");
        return Ok(());
    }
    source.push('\n');
    for rule in rules {
        pad(source, indent + 1);
        source.push_str("kith_runtime::ast::FieldRule {\n");
        emit_string_list(source, "states", &rule.states, indent + 2);
        pad(source, indent + 2);
        let _ = writeln!(source, "write: {},", rule.write);
        emit_option_json(source, "pre", rule.pre.as_ref(), indent + 2)?;
        emit_option_json(source, "post", rule.post.as_ref(), indent + 2)?;
        pad(source, indent + 1);
        source.push_str("},\n");
    }
    pad(source, indent);
    source.push_str("]),\n");
    Ok(())
}

fn emit_ports(source: &mut String, ports: &[Port]) {
    pad(source, 4);
    source.push_str("ports: vec![");
    if ports.is_empty() {
        source.push_str("],\n");
        return;
    }
    source.push('\n');
    for port in ports {
        pad(source, 5);
        source.push_str("kith_runtime::ast::Port {\n");
        emit_string_field(source, "kind", &port.kind, 6);
        emit_string_field(source, "component", &port.component, 6);
        emit_string_field(source, "name", &port.name, 6);
        pad(source, 5);
        source.push_str("},\n");
    }
    pad(source, 4);
    source.push_str("],\n");
}

fn emit_states(source: &mut String, states: &[State]) -> Result<(), Error> {
    pad(source, 4);
    source.push_str("states: vec![\n");
    for state in states {
        pad(source, 5);
        source.push_str("kith_runtime::ast::State {\n");
        emit_string_field(source, "kind", &state.kind, 6);
        emit_string_field(source, "name", &state.name, 6);
        pad(source, 6);
        let _ = writeln!(source, "start: {},", state.start);
        pad(source, 6);
        let _ = writeln!(source, "named: {},", state.named);
        emit_handlers(source, &state.handlers)?;
        pad(source, 5);
        source.push_str("},\n");
    }
    pad(source, 4);
    source.push_str("],\n");
    Ok(())
}

fn emit_handlers(source: &mut String, handlers: &[Handler]) -> Result<(), Error> {
    pad(source, 6);
    source.push_str("handlers: vec![");
    if handlers.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for handler in handlers {
        pad(source, 7);
        source.push_str("kith_runtime::ast::Handler {\n");
        emit_string_field(source, "kind", &handler.kind, 8);
        pad(source, 8);
        source.push_str("pattern: ");
        emit_json(source, &handler.pattern)?;
        source.push_str(",\n");
        emit_option_json(source, "item", handler.item.as_ref(), 8)?;
        emit_string_list(source, "route", &handler.route, 8);
        pad(source, 8);
        source.push_str("body: vec![");
        if handler.body.is_empty() {
            source.push_str("],\n");
        } else {
            source.push('\n');
            for statement in &handler.body {
                pad(source, 9);
                emit_statement(source, statement)?;
                source.push_str(",\n");
            }
            pad(source, 8);
            source.push_str("],\n");
        }
        pad(source, 7);
        source.push_str("},\n");
    }
    pad(source, 6);
    source.push_str("],\n");
    Ok(())
}

fn emit_statement(source: &mut String, statement: &Statement) -> Result<(), Error> {
    match statement {
        Statement::Assign { field, expression } => {
            source.push_str("kith_runtime::ast::Statement::Assign { field: ");
            let _ = write!(source, "{field:?}.to_string(), expression: ");
            emit_json(source, expression)?;
            source.push_str(" }");
        }
        Statement::SendUp { message, after } => {
            source.push_str("kith_runtime::ast::Statement::SendUp { message: ");
            emit_json(source, message)?;
            source.push_str(", after: ");
            emit_option_json_inline(source, after.as_ref())?;
            source.push_str(" }");
        }
        Statement::SendTo {
            port,
            message,
            after,
        } => {
            source.push_str("kith_runtime::ast::Statement::SendTo { port: ");
            let _ = write!(source, "{port:?}.to_string(), message: ");
            emit_json(source, message)?;
            source.push_str(", after: ");
            emit_option_json_inline(source, after.as_ref())?;
            source.push_str(" }");
        }
        Statement::SendDown {
            component,
            message,
            after,
        } => {
            source.push_str("kith_runtime::ast::Statement::SendDown { component: ");
            match component {
                Some(name) => {
                    let _ = write!(source, "Some({name:?}.to_string())");
                }
                None => source.push_str("None"),
            }
            source.push_str(", message: ");
            emit_json(source, message)?;
            source.push_str(", after: ");
            emit_option_json_inline(source, after.as_ref())?;
            source.push_str(" }");
        }
        Statement::Construct {
            component,
            key,
            children,
        } => {
            source.push_str("kith_runtime::ast::Statement::Construct { component: ");
            let _ = write!(source, "{component:?}.to_string(), key: ");
            emit_option_json_inline(source, key.as_ref())?;
            source.push_str(", children: ");
            emit_instances_inline(source, children)?;
            source.push_str(" }");
        }
        Statement::Release { filter } => {
            source.push_str("kith_runtime::ast::Statement::Release { filter: ");
            emit_json(source, filter)?;
            source.push_str(" }");
        }
        Statement::Send { message, after } => {
            source.push_str("kith_runtime::ast::Statement::Send { message: ");
            emit_json(source, message)?;
            source.push_str(", after: ");
            emit_option_json_inline(source, after.as_ref())?;
            source.push_str(" }");
        }
        Statement::Complete { message } => {
            source.push_str("kith_runtime::ast::Statement::Complete { message: ");
            emit_option_json_inline(source, message.as_ref())?;
            source.push_str(" }");
        }
        Statement::Expr { expression } => {
            source.push_str("kith_runtime::ast::Statement::Expr { expression: ");
            emit_json(source, expression)?;
            source.push_str(" }");
        }
        Statement::Goto { state } => {
            let _ = write!(
                source,
                "kith_runtime::ast::Statement::Goto {{ state: {state:?}.to_string() }}"
            );
        }
    }
    Ok(())
}

fn emit_scenes(source: &mut String, scenes: &[Scene]) -> Result<(), Error> {
    pad(source, 2);
    source.push_str("scenes: vec![");
    if scenes.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for scene in scenes {
        pad(source, 3);
        source.push_str("kith_runtime::ast::Scene {\n");
        emit_string_field(source, "kind", &scene.kind, 4);
        emit_string_field(source, "name", &scene.name, 4);
        emit_parameters(source, &scene.parameters);
        pad(source, 4);
        source.push_str("root: ");
        emit_instance(source, &scene.root)?;
        source.push_str(",\n");
        emit_attributes(source, "attributes", &scene.attributes, 4)?;
        emit_metadata(source, &scene.metadata, 4)?;
        pad(source, 3);
        source.push_str("},\n");
    }
    pad(source, 2);
    source.push_str("],\n");
    Ok(())
}

fn emit_parameters(source: &mut String, parameters: &[SceneParameter]) {
    pad(source, 4);
    source.push_str("parameters: vec![");
    if parameters.is_empty() {
        source.push_str("],\n");
        return;
    }
    source.push('\n');
    for parameter in parameters {
        pad(source, 5);
        source.push_str("kith_runtime::ast::SceneParameter {\n");
        emit_string_field(source, "name", &parameter.name, 6);
        emit_string_field(source, "type_name", &parameter.type_name, 6);
        pad(source, 5);
        source.push_str("},\n");
    }
    pad(source, 4);
    source.push_str("],\n");
}

fn emit_instances_inline(source: &mut String, instances: &[Instance]) -> Result<(), Error> {
    source.push_str("vec![");
    for (index, instance) in instances.iter().enumerate() {
        if index > 0 {
            source.push_str(", ");
        }
        emit_instance(source, instance)?;
    }
    source.push(']');
    Ok(())
}

fn emit_instance(source: &mut String, instance: &Instance) -> Result<(), Error> {
    source.push_str("kith_runtime::ast::Instance { kind: ");
    let _ = write!(source, "{:?}.to_string(), component: ", instance.kind);
    let _ = write!(source, "{:?}.to_string(), name: ", instance.component);
    match &instance.name {
        Some(name) => {
            let _ = write!(source, "Some({name:?}.to_string())");
        }
        None => source.push_str("None"),
    }
    source.push_str(", key: ");
    match &instance.key {
        Some(key) => {
            let _ = write!(source, "Some({key:?}.to_string())");
        }
        None => source.push_str("None"),
    }
    source.push_str(", args: ");
    emit_construct_args(source, &instance.args)?;
    source.push_str(", children: ");
    emit_instances_inline(source, &instance.children)?;
    source.push_str(", binding: ");
    match &instance.binding {
        Some(binding) => {
            let _ = write!(source, "Some({binding:?}.to_string())");
        }
        None => source.push_str("None"),
    }
    source.push_str(" }");
    Ok(())
}

fn emit_construct_args(source: &mut String, args: &[ConstructArg]) -> Result<(), Error> {
    source.push_str("vec![");
    for (index, arg) in args.iter().enumerate() {
        if index > 0 {
            source.push_str(", ");
        }
        source.push_str("kith_runtime::ast::ConstructArg { kind: ");
        let _ = write!(source, "{:?}.to_string(), name: ", arg.kind);
        let _ = write!(source, "{:?}.to_string(), expression: ", arg.name);
        emit_json(source, &arg.expression)?;
        source.push_str(" }");
    }
    source.push(']');
    Ok(())
}

fn emit_attributes(
    source: &mut String,
    name: &str,
    attributes: &[Attribute],
    indent: usize,
) -> Result<(), Error> {
    pad(source, indent);
    let _ = write!(source, "{name}: vec![");
    if attributes.is_empty() {
        source.push_str("],\n");
        return Ok(());
    }
    source.push('\n');
    for attribute in attributes {
        pad(source, indent + 1);
        source.push_str("kith_runtime::ast::Attribute {\n");
        emit_string_field(source, "kind", &attribute.kind, indent + 2);
        emit_string_field(source, "name", &attribute.name, indent + 2);
        pad(source, indent + 2);
        source.push_str("args: vec![");
        for (index, arg) in attribute.args.iter().enumerate() {
            if index > 0 {
                source.push_str(", ");
            }
            emit_json(source, arg)?;
        }
        source.push_str("],\n");
        pad(source, indent + 1);
        source.push_str("},\n");
    }
    pad(source, indent);
    source.push_str("],\n");
    Ok(())
}

fn emit_metadata(
    source: &mut String,
    metadata: &std::collections::BTreeMap<String, Json>,
    indent: usize,
) -> Result<(), Error> {
    pad(source, indent);
    if metadata.is_empty() {
        source.push_str("metadata: std::collections::BTreeMap::new(),\n");
        return Ok(());
    }
    source.push_str("metadata: std::collections::BTreeMap::from([\n");
    for (key, value) in metadata {
        pad(source, indent + 1);
        let _ = write!(source, "({key:?}.to_string(), ");
        emit_json(source, value)?;
        source.push_str("),\n");
    }
    pad(source, indent);
    source.push_str("]),\n");
    Ok(())
}

fn emit_option_json(
    source: &mut String,
    name: &str,
    value: Option<&Json>,
    indent: usize,
) -> Result<(), Error> {
    pad(source, indent);
    let _ = write!(source, "{name}: ");
    emit_option_json_inline(source, value)?;
    source.push_str(",\n");
    Ok(())
}

fn emit_option_json_inline(source: &mut String, value: Option<&Json>) -> Result<(), Error> {
    match value {
        Some(value) => {
            source.push_str("Some(");
            emit_json(source, value)?;
            source.push(')');
        }
        None => source.push_str("None"),
    }
    Ok(())
}

fn emit_json(source: &mut String, value: &Json) -> Result<(), Error> {
    match value {
        Json::Null => source.push_str("kith_runtime::serde_json::Value::Null"),
        Json::Bool(value) => {
            let _ = write!(source, "kith_runtime::serde_json::Value::Bool({value})");
        }
        Json::Number(number) => {
            if number.is_i64() {
                let value = number
                    .as_i64()
                    .ok_or_else(|| Error::Message("embedded i64 number".into()))?;
                let _ = write!(
                    source,
                    "kith_runtime::serde_json::Value::Number({value}.into())"
                );
            } else if number.is_u64() {
                let value = number
                    .as_u64()
                    .ok_or_else(|| Error::Message("embedded u64 number".into()))?;
                let _ = write!(
                    source,
                    "kith_runtime::serde_json::Value::Number({value}.into())"
                );
            } else {
                let value = number
                    .as_f64()
                    .ok_or_else(|| Error::Message("embedded f64 number".into()))?;
                let _ = write!(
                    source,
                    "kith_runtime::serde_json::Value::Number(kith_runtime::serde_json::Number::from_f64({value:?}).expect(\"embedded number\"))"
                );
            }
        }
        Json::String(value) => {
            let _ = write!(
                source,
                "kith_runtime::serde_json::Value::String({value:?}.to_string())"
            );
        }
        Json::Array(items) => {
            source.push_str("kith_runtime::serde_json::Value::Array(vec![");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    source.push_str(", ");
                }
                emit_json(source, item)?;
            }
            source.push_str("])");
        }
        Json::Object(map) => {
            source.push_str(
                "kith_runtime::serde_json::Value::Object({ let mut object = kith_runtime::serde_json::Map::new();",
            );
            for (key, value) in map {
                let _ = write!(source, "object.insert({key:?}.to_string(), ");
                emit_json(source, value)?;
                source.push_str(");");
            }
            source.push_str("object})");
        }
    }
    Ok(())
}

fn pad(source: &mut String, indent: usize) {
    for _ in 0..indent {
        source.push_str("    ");
    }
}

fn files_with_suffix(directory: &Path, suffix: &str) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() && entry.file_name().to_string_lossy().ends_with(suffix) {
                // `.kith` must not also select `.kith.ast` when the suffix is `.kith`.
                if suffix == ".kith" {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.ends_with(".kith.ast") {
                        continue;
                    }
                }
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::ping_program;
    use crate::codec::encode;

    fn artifact_text() -> String {
        encode(&serde_json::json!({
            "version": "0.1.2",
            "program": ping_program(),
        }))
        .expect("encode ping artifact")
    }

    #[test]
    // req:runtime-008
    fn req_runtime_008_embed_rust_includes_ast_and_native_constructors() {
        let root = std::env::temp_dir().join(format!(
            "kith-embed-rust-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let artifacts = root.join("ast");
        fs::create_dir_all(&artifacts).unwrap();
        let codec = artifact_text();
        fs::write(artifacts.join("ping.kith.ast"), &codec).unwrap();
        let out = root.join("embedded.rs");
        rust(Rust {
            artifact_root: artifacts,
            authored_root: None,
            logical_root: "examples".into(),
            out_file: out.clone(),
        })
        .unwrap();
        let generated = fs::read_to_string(&out).unwrap();
        assert!(
            generated.contains("pub const PROGRAMS"),
            "original AST table missing"
        );
        assert!(
            generated.contains("include_str!"),
            "original AST codec must stay embedded"
        );
        assert!(
            generated.contains("examples/ping.kith"),
            "logical path missing: {generated}"
        );
        assert!(
            generated.contains("fn native_programs()"),
            "native program table missing"
        );
        assert!(
            generated.contains("fn native_program_0()"),
            "native constructor missing"
        );
        assert!(
            generated.contains("kith_runtime::ast::Program"),
            "Program constructor missing"
        );
        assert!(
            !generated.contains("program_from_artifact"),
            "native constructor must not decode the codec"
        );
        assert!(
            !generated.contains("codec::decode"),
            "native constructor must not decode the codec"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    // req:runtime-008
    fn req_runtime_008_embed_rust_rejects_empty_and_json_only_trees() {
        let root = std::env::temp_dir().join(format!(
            "kith-embed-empty-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        let err = rust(Rust {
            artifact_root: root.clone(),
            authored_root: None,
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains(".kith.ast"), "{err}");
        fs::write(root.join("ping.kith.ast.json"), "{}").unwrap();
        let err = rust(Rust {
            artifact_root: root.clone(),
            authored_root: None,
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains(".kith.ast"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    // req:runtime-008
    fn req_runtime_008_embed_rust_rejects_incomplete_authored_tree() {
        let root = std::env::temp_dir().join(format!(
            "kith-embed-authored-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        let artifacts = root.join("ast");
        let authored = root.join("src");
        fs::create_dir_all(&artifacts).unwrap();
        fs::create_dir_all(&authored).unwrap();
        fs::write(authored.join("ping.kith"), "export scene Main { }\n").unwrap();
        fs::write(artifacts.join("other.kith.ast"), artifact_text()).unwrap();
        let err = rust(Rust {
            artifact_root: artifacts.clone(),
            authored_root: Some(authored.clone()),
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains("missing"), "{err}");

        fs::write(artifacts.join("ping.kith.ast"), artifact_text()).unwrap();
        fs::write(artifacts.join("stale.kith.ast"), artifact_text()).unwrap();
        let err = rust(Rust {
            artifact_root: artifacts,
            authored_root: Some(authored),
            logical_root: String::new(),
            out_file: root.join("out.rs"),
        })
        .unwrap_err()
        .to_string();
        assert!(err.contains("stale"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }
}
