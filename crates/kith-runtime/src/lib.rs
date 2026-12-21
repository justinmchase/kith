//! Kith runtime: components, scenes, and message dispatch on Uffda.
//!
//! # Building a language on Kith
//!
//! Three run modes are supported: **from source**, **from precompiled AST**,
//! and **fully embedded**. Precompile and embed are optimizations. Every API
//! stays dynamic, and the `kith` CLI still runs directly from raw `.kith`
//! source (the way Node runs JavaScript).
//!
//! Languages are layers. Kith embeds its Uffda grammar with
//! `uffda_runtime::embed::rust` after `uffda compile` writes `.uff.ast`.
//! A higher language (Coleslaw, or a host) repeats that shape for `.kith`:
//!
//! 1. **Compile** — `kith compile` writes a `.kith.ast` data-codec record.
//!    Keep that file. [`artifact::program_from_artifact`] loads it at runtime.
//! 2. **Embed** — from the host `build.rs`, depend on this crate and call
//!    [`embed::rust`]. Cargo does not run Kith's `build.rs` as that hook.
//!    Generated Rust keeps the original AST (`PROGRAMS`, `include_str!`) and
//!    native [`ast::Program`] constructors (`native_programs()`).
//! 3. **Run** — [`interpreter::World`] checks and runs the `Program`. Parsing
//!    raw `.kith` text stays on the `kith` CLI, which links this crate.
//!
//! Do not enable Uffda's `embed-languages` feature. It only embeds Uffda's
//! own grammars into the `uffda` CLI. It does not embed Kith or your language.
//!
//! Expression and pattern trees inside a `Program` are `serde_json::Value`.
//! This crate re-exports that dependency so generated embed code can name
//! `kith_runtime::serde_json` without a second direct dependency.
//!
//! The repository guide `docs/embedding.md` is the same flow for an agent
//! reading the Kith repo rather than docs.rs. Start at [`embed`] for the
//! build-hook contract.

pub mod artifact;
pub mod ast;
pub mod builtin;
pub mod codec;
pub mod dispatch;
pub mod doc;
pub mod embed;
pub mod error;
pub mod host;
pub mod interpreter;
pub mod json_util;
pub mod reflect;

pub use ast::{ping_program, Program};
pub use dispatch::{ActorId, Dispatcher, Message};
pub use error::Error;
pub use interpreter::World;
pub use reflect::{
    reflect_instance, reflect_kind, reflect_program, reflect_tree, InstanceReflection,
    KindReflection, ProgramReflection,
};
pub use serde_json;
