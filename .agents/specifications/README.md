# Kith specification

The normative contract for Kith, as a set of focused chapters. Each chapter
states what the system guarantees; requirements in
[`../requirements/`](../requirements/README.md) refine chapters into testable
statements.

Kith sits on [Uffda](https://github.com/justinmchase/uffda), the lowest layer.
Higher-level languages sit on Kith.
[Coleslaw](https://github.com/justinmchase/coleslaw) is one such language,
not the only one. Uffda supplies grammars, patterns, and expressions. Kith
supplies components, scenes, and the actor dispatcher. A language built on
Kith MUST use these primitives rather than redefining them.

## Chapters

- [Overview](./overview.spec.md): what Kith is for, what it is not, its
  principles, and how it sits on Uffda.
- [Glossary](./glossary.spec.md): the vocabulary every other chapter, and the
  language's keywords, use.
- [Components](./components.spec.md): kinds, fields, ports, state machines,
  `send to` / `send down` / `send up`, the declaration syntax, and the syntax
  tree.
- [Contracts](./contracts.spec.md): message protocols, the fulfillment claim,
  the runtime check, and the built-in `Mock`.
- [Decorators](./decorators.spec.md): decorator declarations and `[Name]`
  attributes on components, contracts, and scenes.
- [Reflection](./reflection.spec.md): `(reflect I)` snapshots one live
  instance. `(parent I)`, `(child I name)`, and `(children I)` walk one
  hop. Handler bindings `this`, `parent`, and port names. Host `World`
  observation MAY remain as tooling.
- [Scenes](./scenes.spec.md): the instance tree, port fills, scene parameters,
  placing instances, Uffda-shaped import/export, and `jsr:` program packages.
- [Testing](./testing.spec.md): `[Test]` scenes, fixtures, `kith test`, and
  pass/fail.
- [Dispatch](./dispatch.spec.md): the runtime that treats components and
  transitions as actors and parallelizes independent work.
- [Runtime](./runtime.spec.md): the split between Uffda's matcher and Kith's
  actor interpreter, how the `kith` binary consumes crates.io, the JSR
  grammar package, and how a higher language embeds `.kith` AST.
- [CLI](./cli.spec.md): `parse`, `check`, `compile`, and `run`.
- [Timers](./timers.spec.md): delayed sends (`send after`); time from a clock
  the checker can replace. The Timer component arms that clock.
- [Built-ins](./builtins.spec.md): the `kith:` prefix and the data, stream,
  and time modules. `Clock` there is the wall read. `Timer` is the interval
  child. The dispatcher clock stays in Timers.
- [Random](./random.spec.md): numeric draws beside `(rand Lo Hi)`, and the
  seeded `Random` component. `Crypto` stays random bytes.
- [Persistence](./persistence.spec.md): the `Store` child. Current documents
  by key, saved only when the loaded version is still current.
- [Edges](./edges.spec.md): net, http, stdio, fs, encoding, crypto, path,
  and process.

## Planned chapters

These are not written yet. They are listed so that new chapters fit the intended
shape.

- `supervision`: what happens when an actor fails, and how a parent restarts or
  stops its children.
- `machines`: whether component state-machine rules should be their own chapter.
  How a relocated actor resumes stays open. [Persistence](./persistence.spec.md)
  is the document store, not that resume rule.
