---
id: decorators-003
title: Applying a decorator records metadata and does not change runtime behavior
spec_ref: ".agents/specifications/decorators.spec.md#invocation-and-metadata; .agents/specifications/decorators.spec.md#axioms"
---

# Metadata Only

## Requirement

Preconditions:

- A module declares `decorator Logged = { kind: "logged" };` and a component
  `Box` with `[Logged]` that, on `@Go`, assigns a field and completes.
- The same module without `[Logged]` is otherwise identical.

Expected behavior:

- After check, `Box.metadata.Logged` MUST equal `{ kind: "logged" }`.
- Starting and driving either program with `@Go` MUST produce the same field
  values and the same completion.
- Applying the decorator MUST NOT add, remove, or rewrite handlers.

Postconditions:

- Tests: `tests/interpreter.rs`.
