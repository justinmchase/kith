# Kith

A runtime layer on [Uffda](https://github.com/justinmchase/uffda) for
components, scenes, and message dispatch. Kith is designed as a runtime
for embedding in any higher-level layer.
[Coleslaw](https://github.com/justinmchase/coleslaw) is one such layer,
not the only one.

Kith is kith, not kin: composition (has-a), not inheritance (is-a). A scene
builds the instance tree; components talk only by messages and change state
only through matched transitions. The dispatcher runs components and in-flight
transitions as actors.

The contract lives in [`.agents/specifications/`](./.agents/specifications/README.md).
This repository also ships a `kith` CLI that parses `.kith` source, checks it,
and runs component programs on `uffda-runtime`.

## Stack

Uffda is the lowest layer. Kith sits on Uffda as the embeddable runtime.
Higher-level languages sit on Kith.
[Coleslaw](https://github.com/justinmchase/coleslaw) is one of those
languages, not the only one. The cutaway is that stack. Each joint is an
embed: the layer above embeds the layer below.

```text
   ╭───────────────┴───────────────┴──────────╮
   │          higher-level languages          │
   │  ┌────────────┐      ┌────────────────┐  │
   │  │  Coleslaw  │      │  another layer │  │
   │  └────────────┘      └────────────────┘  │
   ╰───────────────┬───────────────┬──────────╯
                   │    embeds     │
   ╭───────────────┴───────────────┴──────────╮
   │  Kith                                    │
   │  embeddable runtime                      │
   │  components · scenes · actor dispatch    │
   ╰───────────────┬───────────────┬──────────╯
                   │    embeds     │
   ╭───────────────┴───────────────┴──────────╮
   │  Uffda                                   │
   │  grammars · patterns · expressions       │
   │  · matching                              │
   ╰──────────────────────────────────────────╯
                   lowest layer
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

## Example

`Child` in [`examples/ping.kith`](./examples/ping.kith) handles one message
and replies. A `Ping` comes down; `Child` sends `Pong` back up.

```kith
component Child {
  start {
    on down @Ping n:number {
      send up @Pong n;
    }
  }
}
```

## Install

GitHub Releases ship the `kith` binary. A language links [`kith-runtime`](https://crates.io/crates/kith-runtime)
from crates.io; it does not shell out to this binary.

JSR publishes the grammar package `@justinmchase/kith`: `uffda.jsonc`,
`src/grammar/kith.lang.uff`, and compiled `./bin` artifacts. Another Uffda
language imports it as `jsr:@justinmchase/kith`. That package is not a
JavaScript library. `.kith` programs import other `.kith` packages with
`jsr:` specifiers; those packages export `.kith` files from `kith.jsonc`.

```sh
curl -fsSL https://github.com/justinmchase/kith/releases/latest/download/install.sh | bash
kith --version
```
