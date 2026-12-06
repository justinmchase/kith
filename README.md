# Kith

A runtime layer on [Uffda](https://github.com/justinmchase/uffda) for
components, scenes, and message dispatch.
[Coleslaw](https://github.com/justinmchase/coleslaw) is a language on top of
Kith; other Uffda languages may use it too.

Kith is kith, not kin: composition (has-a), not inheritance (is-a). A scene
builds the instance tree; components talk only by messages and change state
only through matched transitions. The dispatcher runs components and in-flight
transitions as actors.

The contract lives in [`.agents/specifications/`](./.agents/specifications/README.md).
This repository also ships a `kith` CLI that parses `.kith` source, checks it,
and runs component programs on `uffda-runtime`.

## Stack

```text
Uffda     grammars, patterns, expressions, matching
  ↓
Kith      component, scene, actor dispatch
  ↓
Coleslaw  business applications (aggregates, managers, …)
```

Source files use `.kith`. The grammar is a Uffda language. The `kith` build
compiles it with the released `uffda` CLI (`uffda compile` writes `.uff.ast`)
and embeds that AST with `uffda_runtime::embed::rust`. The binary links
`uffda-runtime` for parse, match, and expression eval. Components, scenes,
and actor dispatch stay in Kith. Uffda's `embed-languages` feature stays
off: it only embeds Uffda's own grammars into the `uffda` CLI.

Three run modes stay available. The CLI runs raw `.kith` source and
precompiled `.kith.ast`. A higher language can also embed `.kith.ast` at
build time with `kith_runtime::embed::rust`. Embed is an optimization; the
dynamic APIs stay. See [docs/embedding.md](./docs/embedding.md).

```sh
kith parse app.kith
kith check app.kith
kith compile app.kith
kith run app.kith --message '[s"Ping" 7]'
```

## Install

GitHub Releases ship the `kith` binary. A language links [`kith-runtime`](https://crates.io/crates/kith-runtime)
from crates.io; it does not shell out to this binary.

```sh
curl -fsSL https://github.com/justinmchase/kith/releases/latest/download/install.sh | bash
kith --version
```
