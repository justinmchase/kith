---
id: reflection-005
title: "(reflect I) snapshots one instance, including live fields and state, and omits children"
spec_ref: .agents/specifications/reflection.spec.md#snapshot
---

# One-instance snapshot

## Requirement

Preconditions:

- A handler evaluates `(reflect this)` or `(reflect child)` on a live
  instance.

Expected behavior:

- The snapshot MUST include `kind`, current `state`, declared `states`,
  `completed`, `metadata`, in-scope `fields`, `fulfills`, fill `port`, and
  declared `ports`.
- Unnamed `start { }` MUST appear as `"Start"` in `state` and in `states`.
- `states` MUST stay in declaration order after `goto`.
- A state-scoped field that is out of scope MUST be absent from `fields`.
- A field that holds an instance MUST store that instance value, not a
  nested snapshot.
- The snapshot MUST NOT include `children`, a nested child snapshot,
  `parent`, a host handle, mailbox contents, or handler AST.
- `(reflect this)` MUST read this instance's metadata, declared ports, and
  declared states.
- `fulfills` MUST be present. `completed` MUST become `true` after that
  instance completes. A decorator that returns `null` MUST be a present
  metadata key whose value is `null`.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-005`).
