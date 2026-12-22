---
id: reflection-003
title: A parent handler reflects a port child and reads metadata, port, and declared states
spec_ref: .agents/specifications/reflection.spec.md#mechanism; .agents/specifications/reflection.spec.md#snapshot
---

# Parent reflects a child

## Requirement

Preconditions:

- `Ping` owns `Child` by port `child`. `Child` carries `[Tag "worker"]`.
- A handler of `Ping` assigns `(reflect child).kind`,
  `(reflect child).metadata.Tag.name`, `(reflect child).port`, and
  `(at (reflect child).states 0)`, then `send to child @Ping n`.

Expected behavior:

- After `@Ping` `7`, those fields MUST be `"Child"`, `"worker"`, `"child"`,
  and `"Start"`.
- `Child` declares no ports, so `(reflect child).ports` MUST be `[]`.
- `heard` MUST still become `7` when `Pong` arrives.
- `(reflect (child this "child")).kind` MUST name the same child.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-003`).
