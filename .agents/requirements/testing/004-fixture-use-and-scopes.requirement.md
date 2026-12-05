---
id: testing-004
title: Use lists fixtures; Scope Module shares and Scope Space isolates
spec_ref: ".agents/specifications/testing.spec.md#fixtures-and-use; .agents/specifications/testing.spec.md#fixture-lifecycle"
---

# Fixture Use And Scopes

## Requirement

Preconditions:

- `PingDouble` is `[Fixture][Scope @Module]`, `DriveGo` is
  `[Fixture][Scope @Space]`, and two `[Test][Use DriveGo PingDouble]` scenes
  each take parameters `go: DriveGo` and `ping: Ping`.

Expected behavior:

- Check MUST require each `Use` name to be a fixture and each parameter to
  bind exactly one Use entry.
- When both tests run, they MUST share one `PingDouble` instance and MUST
  each get a distinct `DriveGo` instance.
- Placing children on the module-scoped `ping` parameter (`ping { … }`)
  MUST fail check.

Postconditions:

- Tests: `tests/interpreter.rs` (full runner behavior MAY land in a follow-up
  if the CLI slice is still thin; check rules MUST land with this requirement).
