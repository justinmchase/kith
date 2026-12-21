---
id: reflection-001
title: "(reflect I), (parent I), (child I name), and (children I) are global host callables with no import"
spec_ref: .agents/specifications/reflection.spec.md#host-callables; .agents/specifications/runtime.spec.md#host-callables
---

# Global reflection callables

## Requirement

Preconditions:

- A `.kith` handler evaluates `(reflect I)`, `(parent I)`, `(child I name)`,
  or `(children I)`. The program does not import those names.

Expected behavior:

- Each callable MUST be a same-turn host callable, the same class as `(id)`.
- The program MUST NOT need a `kith:reflect` import, a `reflect` keyword, or
  a `reflect child` statement.
- `(reflect 1)` MUST fail. `(reflect null)` MUST fail.
- `(reflect I)` MUST NOT mint or return a program-visible identity.
- Completing `this` MUST NOT include a runtime id or a `seal`. `this.id`
  MUST NOT be that id. `this.seal` MUST be unreadable. `(has this "seal")`
  MUST be false.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-001`).
