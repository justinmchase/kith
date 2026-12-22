---
id: reflection-007
title: A field-hold cycle is not expanded by reflection or navigation
spec_ref: .agents/specifications/reflection.spec.md#cycles
---

# Field-hold cycle

## Requirement

Preconditions:

- A field holds an instance. That held instance MAY store the holder, or
  another instance, in a field.

Expected behavior:

- `(reflect one)` MUST return only that one instance.
- A field value that is an instance MUST stay an instance value.
- `(reflect one)` MUST NOT recurse into that hold.
- `(parent I)`, `(child I name)`, and `(children I)` MUST NOT follow field
  holds.
- One `(reflect …)` or one navigation call MUST NOT hang.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-007`).
