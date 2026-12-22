---
id: reflection-012
title: Kind reflection reports ports, fields, states, handlers, and decorator metadata
spec_ref:
  - .agents/specifications/reflection.spec.md#declarations
  - .agents/specifications/decorators.spec.md#invocation-and-metadata
---

# Kind declaration reflection

## Requirement

Preconditions:

- A module declares `Ping` with field `heard`, port `child`, and a start
  handler, and declares `Child`.
- A second module applies `[Logged]` and `[Tag "net"]` to a component
  `Box`. `World::prepare` has filled metadata.

Expected behavior:

- Kind reflection of `Ping` MUST report field `heard`, port `child` of
  kind `Child`, and the start state's handlers.
- Kind reflection of the decorated `Box` MUST report `Logged` metadata
  `{ kind: "logged" }` and `Tag` metadata `{ kind: "tag", name: "net" }`.
- Program reflection MUST list those components.
- An unknown kind name MUST reflect as absent.

Postconditions:

- Tests: `tests/host_reflect.rs` (`req:reflection-012`).
