---
id: reflection-010
title: A handler reflects only instances it can name, and cannot invent one
spec_ref: .agents/specifications/reflection.spec.md#isolation; .agents/specifications/dispatch.spec.md#isolation
---

# Named instances only

## Requirement

Preconditions:

- `Ping` owns `Child` by port `child`, and `Child` owns `Leaf` by port
  `leaf`.
- A handler of `Ping` evaluates `(reflect I)` or a navigation callable.

Expected behavior:

- `(reflect child)` MUST succeed.
- `(reflect (child child "leaf"))` MUST succeed after that one-hop
  navigation.
- A lookalike `{ kind, id }` object whose `id` names `Leaf` MUST fail.
  `Ping` cannot name `Leaf` until it navigates.
- `(reflect I)` of a live instance this turn cannot name through `this`,
  `parent`, a port child, a field hold, or one-hop navigation MUST fail.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-010`).
