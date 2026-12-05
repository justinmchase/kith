---
id: testing-002
title: Unique run scene ignores Test scenes; parameterized Main fails run check
spec_ref: ".agents/specifications/scenes.spec.md#constraints; .agents/specifications/testing.spec.md#declaring-a-test-scene"
---

# Unique Run Scene Ignores Tests

## Requirement

Preconditions:

- A program exports `Main` with no parameters and no `Test` metadata, and
  exports two `[Test]` scenes.

Expected behavior:

- `World::check` / `kith check` MUST accept the program (one non-`Test`
  exported scene).
- A program that exports two non-`Test` scenes MUST still fail check.
- A non-`Test` scene with parameters MUST fail check for run.

Postconditions:

- Tests: `tests/interpreter.rs`.
