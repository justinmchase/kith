# kith-runtime

Library crate for [Kith](https://github.com/justinmchase/kith): check and run a
`Program` (instance tree, mailboxes, turns, host boundary, and `kith:` modules).

Operators install the `kith` CLI from GitHub Releases. Languages link this crate
from crates.io; they do not shell out to the binary to check or run a `Program`.

```toml
kith-runtime = "0.1.2"
```

## Embedding `.kith` AST

Three run modes stay available: raw `.kith` source (the `kith` CLI), a
precompiled `.kith.ast` (`artifact::program_from_artifact`), and a fully
embedded program. Embed is an optimization.

A higher language compiles with `kith compile`, then calls `embed::rust` from
its own `build.rs` (this crate as a build-dependency). Generated Rust keeps
the original `.kith.ast` (`PROGRAMS`, `include_str!`) and native `Program`
constructors (`native_programs()`). Do not enable Uffda's `embed-languages`
feature. See the crate rustdoc and the repository guide `docs/embedding.md`.
