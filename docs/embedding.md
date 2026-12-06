# Embedding Kith

Kith is a layer on [Uffda](https://github.com/justinmchase/uffda). A language
above Kith, such as [Coleslaw](https://github.com/justinmchase/coleslaw),
embeds Kith the same way Kith embeds Uffda.

Three run modes all stay available:

| Mode | What runs | Who does it |
| --- | --- | --- |
| Raw source | `.kith` text | `kith` CLI (`parse`, `check`, `run`) |
| Precompiled AST | `.kith.ast` on disk | `kith run` / `kith check`, or `kith_runtime::artifact::program_from_artifact` |
| Fully embedded | AST inside the host binary | `kith_runtime::embed::rust` from the host `build.rs` |

Embed and precompile are optimizations. The CLI still runs directly from raw
source. Check, interpret, host calls, and dispatch stay dynamic on a
`Program`. Do not enable Uffda's Cargo feature `embed-languages`. That feature
only embeds Uffda's own grammars into the `uffda` CLI.

## Grammar layer (this repository)

Kith's grammar is `src/grammar/kith.lang.uff`.

1. **Compile.** The CLI `build.rs` runs the published `uffda` binary:

   ```sh
   uffda compile --config uffda.jsonc src/grammar/kith.lang.uff
   ```

   That writes `.uff.ast` ModuleDeclaration codec records under `bin/ast/`.

2. **Embed.** The same `build.rs` calls `uffda_runtime::embed::rust` (a
   build-dependency on `uffda-runtime` 0.11.1, not `uffda-build`). Generated
   Rust keeps the original AST (`DECLARATIONS` + `include_str!`) and native
   `ModuleDeclaration` constructors (`native_declarations()`).

3. **Run.** The CLI registers those native declarations, compiles the module
   graph, and parses host `.kith` source with `Runtime`.

Uffda git dependencies are tag `0.11.1` and `version = "0.11.1"`.
The `.uff` import map in `uffda.jsonc` stays a semver range of the published
JSR package. That range is not a git dependency; it follows the JSR release,
which can lag the crates.io tag.

## Program layer (for Coleslaw or another host)

`kith-runtime` does not parse `.kith` text. The host compiles with the `kith`
CLI, then embeds the artifact.

```text
.kith  --(kith compile)-->  .kith.ast  --(kith_runtime::embed::rust)-->  host binary
                                                                         |
                                                            World::check / World::live
```

1. **Compile to disk.** `kith compile app.kith` writes `app.kith.ast`, a
   versioned data-codec record whose `program` field is the syntax tree.
   Keep that file. JSON is not a substitute.

2. **Embed from the host `build.rs`.** Depend on `kith-runtime` as a
   build-dependency and call the library. Cargo does not run Kith's
   `build.rs` for you.

   ```rust,ignore
   fn main() {
       let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap())
           .join("kith_programs.rs");
       kith_runtime::embed::rust(kith_runtime::embed::Rust {
           artifact_root: "artifacts".into(), // directory of `.kith.ast`
           authored_root: None,               // or the `.kith` tree, to reject stale artifacts
           logical_root: "app".into(),
           out_file: out,
       })
       .expect("embed Kith program AST");
   }
   ```

   ```rust,ignore
   include!(concat!(env!("OUT_DIR"), "/kith_programs.rs"));
   ```

   Generated Rust contains:

   - `PROGRAMS`: original `.kith.ast` text via `include_str!` (logical
     `.kith` path → codec). Decode with
     `kith_runtime::artifact::program_from_artifact` when you want the
     dynamic codec path.
   - `native_programs()` / `native_program_N()`: a `kith_runtime::ast::Program`
     built in Rust, with no codec decode at the call site. Expression and
     pattern trees are `kith_runtime::serde_json::Value`.

3. **Run.** Pass that `Program` to `kith_runtime::interpreter::World`
   (`World::check`, `World::live`, `World::test_host`). The host ships its
   own binary and UX. It does not wrap `kith` as the end-user tool unless
   it wants the raw-source CLI.

An empty artifact directory, a JSON-only tree, a missing authored `.kith.ast`,
or a stale artifact fails the embed.

## What an agent should not do

- Do not vendor or fork Uffda's matcher, and do not enable `embed-languages`
  to "get the Kith grammar." Compile Kith's `.uff` and call
  `uffda_runtime::embed::rust`, or consume the `kith` binary's embedded grammar.
- Do not skip `kith compile`. The embed hook reads `.kith.ast`; it does not
  parse `.kith` source.
- Do not replace `kith run file.kith` with an embed-only path. Raw source
  stays.

Crate rustdoc on `kith-runtime` (`embed` module and the crate root) states
the same contract for docs.rs.
