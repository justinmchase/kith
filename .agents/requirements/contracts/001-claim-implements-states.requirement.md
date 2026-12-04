---
id: contracts-001
title: A component that claims a contract implements its states
spec_ref: .agents/specifications/contracts.spec.md#claiming-a-contract
---

# A claimant implements the machine

## Requirement

Preconditions:

- A module exports `contract Ping` with phases `Idle` (start), `Working`, and
  `Reported`. `Idle` accepts `@Ping host: string` and moves to `Working`.
  `Working` sends `@Pong host: string rtt: number` and moves to `Reported`,
  or sends `@Unreachable host: string` and moves to `Idle`. `Reported` sends
  `@Done host: string` and moves to `Idle`.
- Several `NetPing` declarations claim `Ping` with `fulfills Ping`.

Expected behavior:

- A `NetPing` with states `Idle`, `Working`, and `Reported`, whose handlers
  contain `goto Working` in `Idle`, `goto Reported` and `goto Idle` in
  `Working`, and `goto Idle` in `Reported`, MUST parse and check.
- A `NetPing` with no `Working` state MUST fail check. The diagnostic MUST
  name `NetPing`, `Working`, and `Ping`.
- A `NetPing` with a state the contract does not name MUST fail check.
- A `NetPing` whose start state is not `Idle` MUST fail check.
- A `NetPing` whose `Idle` state has no `goto Working` MUST fail check. The
  diagnostic MUST name `NetPing`, `Idle`, `Working`, and `Ping`.
- A `NetPing` that claims a contract that does not exist MUST fail check.
- A component that claims two contracts MUST fail check.
- Check MUST NOT fail a claimant because a handler's pattern does not look
  like a contract message. That is the runtime's check.

Postconditions:

- Tests: `tests/grammar.rs` and `tests/interpreter.rs` (`req:contracts-001`).
