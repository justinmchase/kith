---
id: decorators-002
title: Attributes attach to components and contracts and resolve to decorators
spec_ref: ".agents/specifications/decorators.spec.md#applying-an-attribute; .agents/specifications/decorators.spec.md#syntax-tree"
---

# Attributes On Components And Contracts

## Requirement

Preconditions:

- A module declares `decorator Logged = { kind: "logged" };` and
  `decorator Tag<name: string> = { kind: "tag", name: name };`.

Expected behavior:

- `[Logged] component Box { start { on any {} } }` MUST project
  `attributes: [{ kind: "attribute", name: "Logged", args: [] }]` on `Box`.
- `[Tag "net"] contract Ping { start Idle { in @Ping host: string -> Idle; } }`
  MUST project `attributes: [{ kind: "attribute", name: "Tag", args: [<"net">] }]`
  on `Ping`.
- Stacked `[Logged][Tag "net"]` on one component MUST preserve that order in
  `attributes`.
- Scenes MUST NOT accept an attribute list in this requirement.

Postconditions:

- Tests: `tests/grammar.rs`.
