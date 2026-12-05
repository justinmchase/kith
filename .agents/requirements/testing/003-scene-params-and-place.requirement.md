---
id: testing-003
title: Test scenes parse parameters and place instances with name braces
spec_ref: ".agents/specifications/scenes.spec.md#declaration; .agents/specifications/testing.spec.md#declaring-a-test-scene"
---

# Scene Parameters And Place

## Requirement

Preconditions:

- Source declares
  `scene PingReplies(go: DriveGo, ping: Ping) { go { sut = Box() { ping = ping; }; } }`.

Expected behavior:

- The scene MUST project `parameters` with `go`/`DriveGo` and `ping`/`Ping`.
- The root MUST be a place of `go`, not a construction of `DriveGo`.
- `Box()` MUST remain a construction. `ping = ping` MUST bind the parameter.

Postconditions:

- Tests: `tests/grammar.rs`.
