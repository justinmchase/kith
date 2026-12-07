---
id: runtime-008
title: "embed::rust keeps the original .kith AST and native Program constructors"
spec_ref:
  - .agents/specifications/runtime.spec.md#run-modes
  - .agents/specifications/runtime.spec.md#embedding
  - .agents/specifications/runtime.spec.md#reuse
---

# Embed Kith programs

## Requirement

Preconditions:

- Uffda git dependencies name tag `0.11.2` and `version = "0.11.2"`.
- The Kith grammar is compiled with the released `uffda` CLI and embedded
  with `uffda_runtime::embed::rust`. `embed-languages` is not enabled.
- `kith compile` has written a `.kith.ast` data codec artifact.

Expected behavior:

- The grammar embed MUST keep the original `.uff.ast` text (`DECLARATIONS`,
  `include_str!`) and native `ModuleDeclaration` constructors
  (`native_declarations()`, `DataDocument::from_nodes`). The CLI MUST load
  that grammar through the native constructors and MUST still parse and run
  raw `.kith` source.
- `kith run` of a `.kith` file and `kith run` of the `.kith.ast` compiled
  from that file MUST produce the same result record.
- `kith_runtime::embed::rust` MUST write Rust that keeps the original
  `.kith.ast` text (`PROGRAMS`, `include_str!`) and native `Program`
  constructors (`native_programs()`, `native_program_N()`). Those
  constructors MUST NOT decode the codec. The constructed `Program` MUST
  equal the program loaded from that original codec text.
- An empty artifact directory, a JSON-only tree, a missing authored
  artifact, and a stale artifact MUST fail embedding.
- Workspace manifests MUST NOT depend on `uffda-build` for this embed.

Postconditions:

- Tests: `tests/embed.rs`, `src/embed_tests.rs`, and
  `crates/kith-runtime/src/embed.rs` (`req:runtime-008`).
