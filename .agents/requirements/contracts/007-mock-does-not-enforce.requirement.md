---
id: contracts-007
title: A mock sends what its script says and does not enforce the contract
spec_ref: .agents/specifications/contracts.spec.md#the-mock
---

# A mock records and does not enforce

## Requirement

Preconditions:

- `Mock` is constructed with `contract: Ping` and an expectation
  `@Ping host: string -> [ [@Done, host], [@Nope] ]`.
- The mock declares no states.
- A parent sends `@Ping "example.com"`.

Expected behavior:

- The program MUST pass check. The mock MUST NOT be required to implement
  `Idle`, `Working`, or `Reported`.
- The mock MUST `send up` `[@Done, "example.com"]` and `[@Nope]`, in that
  order. Neither send MUST fail, although `@Done` is not legal after
  `@Ping` and `@Nope` is not in `Ping` at all.
- The mock MUST still append the inbound message to its record.

Postconditions:

- Tests: `tests/interpreter.rs` (`req:contracts-007`).
