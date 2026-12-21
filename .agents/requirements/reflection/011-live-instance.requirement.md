---
id: reflection-011
title: A live instance reflects kind, state, in-scope fields, ports, and metadata
spec_ref:
  - .agents/specifications/reflection.spec.md#live-instances
  - .agents/specifications/reflection.spec.md#host-observation
---

# Live instance reflection

## Requirement

Preconditions:

- A prepared program's exported scene constructs `Ping` with field `heard`
  and port `child` filled by `Child`, as the normative ping program in
  [components](../../specifications/components.spec.md#declaration).
- `World` has started that program. Init has been offered.

Expected behavior:

- Reflecting the root MUST report kind `Ping`, the start state name, field
  `heard` with its current value, and port `child` filled by the `Child`
  instance.
- Reflecting that child MUST report kind `Child` and parent equal to the
  root handle.
- After `@Ping` and `7` are injected and the world is idle, reflecting the
  root MUST report `heard` equal to `7`.
- An unknown handle MUST reflect as absent.
- When the kind carries decorator metadata, instance reflection MUST
  include that metadata.

Postconditions:

- Tests: `tests/host_reflect.rs` (`req:reflection-011`).
