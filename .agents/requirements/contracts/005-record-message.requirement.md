---
id: contracts-005
title: "@Record replies with the recorded messages and is not itself recorded"
spec_ref: .agents/specifications/contracts.spec.md#the-mock
---

# Record is answered by a message

## Requirement

Preconditions:

- A mock has accepted `@Ping { host: "example.com" }` and has not replied,
  or has replied from an expectation.
- The parent `send to`s the mock `@Record`.

Expected behavior:

- The mock MUST `send up`
  `@Record { messages: [ @Ping { host: "example.com" } ] }` when that was
  the only accepted message.
- `@Record` MUST NOT be appended to the record.
- The reply MUST NOT fail the contract check for `Ping`.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/interpreter.rs` (`req:contracts-005`) when `kith:mock` is
  implemented.
