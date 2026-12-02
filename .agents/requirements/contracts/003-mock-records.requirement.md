---
id: contracts-003
title: A mock records an unexpected message and does not fail the send
spec_ref: .agents/specifications/contracts.spec.md#the-mock
---

# A mock records and does not fail

## Requirement

Preconditions:

- `Mock` is constructed with `contract: Ping` and `expects` empty.
- A parent `send to`s that mock `@Ping { host: "example.com" }`.

Expected behavior:

- The send MUST NOT fail.
- The mock MUST NOT `send up` a reply.
- The message MUST be the mock's record, in that position.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/interpreter.rs` (`req:contracts-003`) when `kith:mock` is
  implemented.
