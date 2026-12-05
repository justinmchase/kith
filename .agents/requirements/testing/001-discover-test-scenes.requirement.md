---
id: testing-001
title: kith test discovers scenes by Test metadata after prepare
spec_ref: ".agents/specifications/testing.spec.md#discovery-and-filtering; .agents/specifications/testing.spec.md#axioms"
---

# Discover Test Scenes

## Requirement

Preconditions:

- A module declares `decorator Test = { kind: "test" };` (or imports it from
  `kith:test`), one `[Test]` scene `PingReplies`, and one undecorated exported
  scene `Main`.

Expected behavior:

- After prepare, `PingReplies.metadata` MUST contain `Test`.
- Discovery MUST select `PingReplies` and MUST NOT select `Main`.
- Discovery MUST NOT depend on scanning the source string for `[Test]`.

Postconditions:

- Tests: `tests/grammar.rs`, `tests/interpreter.rs` (and later the `test` CLI).
