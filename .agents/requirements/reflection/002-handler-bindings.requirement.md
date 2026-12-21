---
id: reflection-002
title: Every handler binds this, parent, and each port name as instance values
spec_ref: .agents/specifications/reflection.spec.md#handler-bindings; .agents/specifications/components.spec.md#handler-expressions
---

# Handler instance bindings

## Requirement

Preconditions:

- A component instance runs `on init`, `on down`, `on up`, `on self`,
  unqualified `on`, or `else`.

Expected behavior:

- Every one of those handlers MUST bind `this` as this instance, `parent` as
  the parent instance or `null` at the root, and each declared port name as
  the child that fills that port.
- A child filling a port, an unnamed child, and a root MUST all see
  `parent`.
- Handler `parent` MUST be the same instance as `(parent this)`. Port name
  `child` MUST be the same instance as `(child this "child")`.
- Field init and decorator bodies MUST NOT gain these bindings. Decorator
  `this` stays the decorated declaration.
- `on up` and unqualified `on` MUST bind the same names as `on down`.
- `on down`, `on self`, and `else` MUST bind `parent` and each declared
  port name, not only `this`.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-002`).
