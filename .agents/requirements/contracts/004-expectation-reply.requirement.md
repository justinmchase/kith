---
id: contracts-004
title: Each inbound message consumes one expectation and sends its replies
spec_ref: .agents/specifications/contracts.spec.md#the-mock
---

# An expectation's projection is the replies

## Requirement

Preconditions:

- `Mock` is constructed with `contract: Ping` and this script, in order:
  - `@Ping { host: string } -> []`
  - `@Ping { host: string } -> [ [@Pong, { host: host, rtt: 1 }], [@Done, { host: host }] ]`
  - `@Ping { host: string } -> [ [@Pong, { host: host, rtt: 2 }] ]`
- `Ping` includes outbound `@Done { host: string }`, so the second reply is
  a message the contract allows.
- The parent sends `@Ping { host: "example.com" }` three times.

Expected behavior:

- The projection MUST be an expression. A bare `@Pong { host: host, rtt: 1 }`
  beside the arrow is not one.
- The first message MUST send nothing and MUST consume the first step.
- The second message MUST `send up` `[@Pong, { host: "example.com", rtt: 1 }]`
  and then `[@Done, { host: "example.com" }]`, in that order, and MUST
  consume the second step.
- The third message MUST `send up`
  `[@Pong, { host: "example.com", rtt: 2 }]`.
- A message that does not match the unconsumed step MUST NOT consume it
  and MUST NOT `send up`.
- All three messages MUST be in the record, in that order.
- A fourth `@Ping { host: "example.com" }` MUST send nothing. It MUST NOT
  replay the first step. It MUST be appended to the record. The send MUST
  NOT fail.

Postconditions:

- Tests: `tests/interpreter.rs` (`req:contracts-004`).
