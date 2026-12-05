---
id: contracts-002
title: A send up from a claimant must match an outbound pattern of its phase
spec_ref: .agents/specifications/contracts.spec.md#runtime-verification
---

# A reply must match the current phase

## Requirement

Preconditions:

- `NetPing` claims `Ping`, as [contracts-001](./001-claim-implements-states.requirement.md)
  defines, and implements its states.
- The parent sends `@Ping "example.com"`.

Expected behavior:

- The inbound `@Ping` MUST move the protocol to `Working` before the handler
  runs. The handler's `goto Working` MUST end the turn in `Working`.
- In `Working`, a `send up` of `@Pong "example.com" 1` MUST succeed, and a
  `goto Reported` MUST end that turn in `Reported`. A `send up` of `@Done`
  from the same state MUST fail the turn, even though `@Done` is a message
  of `Ping`, because it is not legal in `Working`.
- In `Reported`, a `send up` of `@Done "example.com"` followed by
  `goto Idle` MUST succeed.
- A `send up` of `@Nope` MUST fail the turn. The diagnostic MUST name
  `NetPing`, `Ping`, and the phase.
- A handler that sends `@Pong` correctly and ends in `Idle` MUST fail the
  turn. The diagnostic MUST name `NetPing`, `Idle`, `Ping`, and `Reported`.
- A message from the parent that matches no `in` of the phase MUST still be
  delivered to a handler that matches it. The protocol MUST NOT move. A handler
  that moves the machine for such a message MUST fail the turn.

Postconditions:

- Tests: `tests/interpreter.rs` (`req:contracts-002`).
