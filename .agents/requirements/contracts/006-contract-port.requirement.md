---
id: contracts-006
title: A port typed as a contract accepts any component that claims it
spec_ref: .agents/specifications/contracts.spec.md#ports; .agents/specifications/scenes.spec.md#constraints
---

# A contract port accepts a claim

## Requirement

Preconditions:

- A parent declares `ping: Ping`.
- `NetPing` claims `Ping`. `Clock` claims no contract.
- One scene fills `ping = NetPing()`. Another fills `ping = Clock()`.
  A third fills `ping = Mock(contract: Ping, expects: [])`.

Expected behavior:

- `NetPing` and `Mock` MUST pass check.
- `Clock` MUST fail check because it does not claim `Ping`.
- `Mock(contract: Ping, expects: [])` claims `Ping` only. A construction
  that names two contracts, or omits `contract`, MUST fail check. Two
  contracts are two mocks.
- Check MUST NOT require `NetPing` or the mock's expectations to cover
  `Ping`.
- A port whose kind is the component `NetPing`, filled with a different
  component, MUST still fail check as
  [scenes](../scenes/003-port-kind.requirement.md) requires.

Postconditions:

- Tests for this requirement are not in the tree yet. They belong in
  `tests/interpreter.rs` (`req:contracts-006`) when contract ports are
  implemented.
