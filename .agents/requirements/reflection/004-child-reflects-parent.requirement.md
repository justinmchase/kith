---
id: reflection-004
title: A child handler reflects its parent and reads metadata, declared ports, and declared states
spec_ref: .agents/specifications/reflection.spec.md#mechanism; .agents/specifications/reflection.spec.md#handler-bindings
---

# Child reflects its parent

## Requirement

Preconditions:

- `Child` is the port child of `[Tag "root"]` `Ping`.
- A handler of `Child`, including `on down` and `on init`, reads
  `(reflect parent)`.

Expected behavior:

- On `@Ping`, `parentKind` MUST be `"Ping"`, `parentTag` MUST be `"root"`,
  `parentPort` MUST be `"child"`, and `parentState` MUST be `"Start"`.
- `(reflect parent).port` MUST be `null` because `Ping` is the root.
- `(reflect this).port` on `Child` MUST be `"child"`.
- `on init` MUST see the same `parent`.
- At the root, `parent` MUST be `null`, `(reflect parent)` MUST fail, and
  `(parent this)` MUST be `null`.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-004`).
