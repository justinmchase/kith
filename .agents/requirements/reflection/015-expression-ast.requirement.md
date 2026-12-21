---
id: reflection-015
title: Kind reflection keeps handler, field, and pattern AST down to the expression
spec_ref:
  - .agents/specifications/reflection.spec.md#declarations
  - .agents/specifications/components.spec.md#syntax-tree
---

# Expression and AST reflection

## Requirement

Preconditions:

- Kind reflection is taken from a prepared program whose `Ping` field
  `heard` has an init expression, and whose start handler `send to`s
  `@Ping` with payload `n`.

Expected behavior:

- The reflected field MUST include the init expression AST, not only the
  evaluated value.
- The reflected handler MUST include the pattern AST and the body
  statements, including the `sendTo` message expressions.
- Those AST nodes MUST keep Uffda kinds such as `number`, `variable`,
  and invocation or symbol shapes the interpreter already accepts.
- A state-scoped field that is out of scope MUST be absent from live
  instance reflection, while kind reflection still lists the field
  declaration.

Postconditions:

- Tests: `tests/host_reflect.rs` (`req:reflection-015`).
