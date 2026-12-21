---
id: reflection-003
title: Reflection is a host observation and does not change a run
spec_ref:
  - .agents/specifications/reflection.spec.md#host-only
  - .agents/specifications/reflection.spec.md#observation
  - .agents/specifications/dispatch.spec.md#isolation
---

# Host observation

## Requirement

Preconditions:

- A started ping world is idle. `heard` is `0`.

Expected behavior:

- Reflecting the root, the child, the kind, and the program MUST NOT
  change `heard`, the current state, completion, or prints.
- Reflecting twice with no intervening turn MUST return the same
  instance observation.
- The Kith language MUST NOT gain a reflection keyword, a `kith:reflect`
  module, or a handler callable that reads another instance.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-003`).
