---
id: contracts-001
title: Claiming a contract does not prove the component covers it
spec_ref: .agents/specifications/contracts.spec.md#claiming-a-contract
---

# A claim is not coverage

## Requirement

Preconditions:

- A module exports `contract Ping` with inbound `@Ping { host: string }`
  and outbound `@Pong { host: string, rtt: number }`.
- `component NetPing fulfills Ping` has a start state and no handler for
  `@Ping`.

Expected behavior:

- The program MUST parse and check.
- Check MUST NOT fail because no handler covers `@Ping`, and MUST NOT fail
  because `@Pong` is never sent.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/grammar.rs` and `tests/interpreter.rs` (`req:contracts-001`) when
  the claim is implemented.
