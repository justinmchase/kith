---
id: reflection-010
title: A handler reflects only genuine instance values it can name
spec_ref: .agents/specifications/reflection.spec.md#isolation; .agents/specifications/dispatch.spec.md#isolation
---

# Named instances only

## Requirement

Preconditions:

- `Ping` owns `Child` by port `child`, and `Child` owns `Leaf` by port
  `leaf`.
- A parent MAY also hold an unnamed child.
- A handler evaluates `(reflect I)` or a navigation callable.

Expected behavior:

- `(reflect child)` MUST succeed.
- `(reflect (child child "leaf"))` MUST succeed after that one-hop
  navigation.
- A reconstructed `{ kind, id }` object MUST fail with
  `reflect expected an instance`, even when that id is already nameable.
- A reconstructed `{ kind, seal }` object MUST fail with
  `reflect expected an instance`, even when that seal matches a nameable
  instance.
- A hardcoded seal MUST fail with `reflect expected an instance`.
- `(reflect (bytes_slice this 0 n))` MUST fail. A rebuilt byte copy of a
  hold MUST fail. The same rule applies to a port child, a field hold, a
  navigation result, and an unnamed child returned by `(children this)`.
- A byte copy read back from a file, socket, or other host MUST NOT
  reflect or navigate.
- `(reflect I)` of a live instance this turn cannot name through `this`,
  `parent`, a port child, a field hold, or one-hop navigation MUST fail.
- An unnamed child MUST NOT be reflectable by forging its id or a
  hardcoded seal, and MUST NOT be reflectable before `(children this)`
  returns that instance.
- After `(children this)` returns the unnamed child, `(reflect …)` of
  that instance value MUST succeed.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-010`).
