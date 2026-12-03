---
id: contracts-002
title: A send up from a claimed contract must match an outbound pattern
spec_ref: .agents/specifications/contracts.spec.md#runtime-verification
---

# A reply must match a claimed contract

## Requirement

Preconditions:

- `NetPing` claims `Ping`, whose outbound patterns are
  `@Pong { host: string, rtt: number }` and
  `@Unreachable { host: string }`.
- A handler in `NetPing` `send up`s `@Nope`.

Expected behavior:

- Check MUST NOT reject the component merely because it claims `Ping`.
- When that handler sends `@Nope`, the runtime MUST fail the send.
- The diagnostic MUST name `NetPing` and `Ping`.
- A `send up` of `@Pong { host: "example.com", rtt: 1 }` MUST succeed.
- A mock expectation whose projection is `[ [@Nope] ]` MUST pass check.
  The failure MUST wait until that projection is sent.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/interpreter.rs` (`req:contracts-002`) when the runtime check is
  implemented.
