---
id: decorators-004
title: Unknown, duplicate, and colliding decorator names fail check
spec_ref: ".agents/specifications/decorators.spec.md#declaring-a-decorator; .agents/specifications/decorators.spec.md#applying-an-attribute"
---

# Unknown And Duplicate Decorators

## Requirement

Preconditions:

- A module that exports a scene and at least one component.

Expected behavior:

- `[Missing] component Box { start { on any {} } }` MUST fail check because
  `Missing` is not a decorator.
- Two `[Logged]` attributes on one component, when `Logged` is declared, MUST
  fail check.
- A decorator named the same as a component in the same module MUST fail
  check.
- A component named the same as a decorator in the same module MUST fail
  check.

Postconditions:

- Tests: `tests/interpreter.rs`.
