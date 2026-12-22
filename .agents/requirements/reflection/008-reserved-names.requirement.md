---
id: reflection-008
title: A field or port must not be named this or parent
spec_ref: .agents/specifications/reflection.spec.md#handler-bindings; .agents/specifications/components.spec.md#routing
---

# Reserved handler names

## Requirement

Preconditions:

- A component declaration names a field or a port `this` or `parent`.

Expected behavior:

- Check MUST fail that declaration.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-008`).
