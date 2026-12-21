---
id: reflection-009
title: Live reflection reads are not cached across turns or within one handler
spec_ref: .agents/specifications/reflection.spec.md#caching
---

# Uncached live reads

## Requirement

Preconditions:

- An instance assigns a field, then a later handler reflects that instance.
- One handler reflects the same instance twice, with an assignment between
  the two calls.

Expected behavior:

- The later `(reflect I)` MUST see the current `state`, `completed`,
  `fields`, and `port`.
- A later handler MUST see a field assigned on an earlier turn.
- Two `(reflect I)` calls in one handler MUST each read the instance at the
  moment of the call.
- `World` MUST NOT keep a tree cache or a live snapshot cache.

Postconditions:

- Tests: `tests/reflect.rs` (`req:reflection-009`).
