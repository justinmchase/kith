---
id: contracts-004
title: The first matching expectation's projection is the mock's reply
spec_ref: .agents/specifications/contracts.spec.md#the-mock
---

# An expectation's projection is the reply

## Requirement

Preconditions:

- `Mock` is constructed with `contract: Ping` and two expectations, in
  order: `@Ping { host: "example.com" } -> @Pong { host: host, rtt: 1 }`,
  then `@Ping { host: host } -> @Unreachable { host: host }`.

Expected behavior:

- `@Ping { host: "example.com" }` MUST `send up`
  `@Pong { host: "example.com", rtt: 1 }`.
- `@Ping { host: "other.example" }` MUST `send up`
  `@Unreachable { host: "other.example" }`.
- The first matching expectation MUST win.
- Both messages MUST be in the record, in that order, before the reply is
  sent.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/interpreter.rs` (`req:contracts-004`) when `kith:mock` is
  implemented.
