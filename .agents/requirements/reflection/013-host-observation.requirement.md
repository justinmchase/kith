---
id: reflection-013
title: Host observation does not change a run
spec_ref:
  - .agents/specifications/reflection.spec.md#host-observation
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
- The Kith language MUST NOT gain a `kith:reflect` import or a `reflect`
  keyword. Handler callables are `(reflect I)`, `(parent I)`,
  `(child I name)`, and `(children I)`, as `reflection-001` defines.

Postconditions:

- Tests: `tests/host_reflect.rs` (`req:reflection-013`).
