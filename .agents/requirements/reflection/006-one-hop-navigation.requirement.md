---
id: reflection-006
title: Navigation is one hop and returns instance values, not a nested tree
spec_ref: .agents/specifications/reflection.spec.md#navigation
---

# One-hop navigation

## Requirement

Preconditions:

- `Ping` owns `Child` by port `child`, and `Child` owns `Leaf` by port
  `leaf`.

Expected behavior:

- `(reflect (child child "leaf")).kind` MUST be `"Leaf"`.
- `(at (reflect child).ports 0).name` MUST be `"leaf"`.
- `(reflect child)` MUST NOT include the `Leaf` instance.
- `(children child)` MUST be the array of `Child`'s direct children, here
  one `Leaf` instance. `(children this)` on `Ping` MUST be one `Child`
  instance.
- Each navigation result MUST be an instance value. `(reflect …)` of that
  value MUST succeed. The value MUST NOT be a nested snapshot.
- Neither call MUST return `Leaf` nested under `Child`.
- `(child I name)` MUST fail when `name` is not a port of `I`.
- `(children I)` on a leaf MUST be `[]`.
- `(parent I)` MUST return the parent instance, or `null` at the root.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-006`).
