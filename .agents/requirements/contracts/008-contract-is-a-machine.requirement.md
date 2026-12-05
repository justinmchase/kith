---
id: contracts-008
title: A contract is a well-formed machine
spec_ref: .agents/specifications/contracts.spec.md#declaring-a-contract
---

# A contract declares a start and valid moves

## Requirement

Preconditions:

- Programs declare contracts in source.

Expected behavior:

- A contract with a `start` phase and `state` phases MUST parse. Its
  `in` and `out` lines MUST parse with a target phase, and each line's pattern
  MUST be the Uffda Then it was written as: `@Ping host: string` is the
  symbol `Ping` then a capture of `host`.
- A contract with a `start` phase and no transitions MUST fail check.
- A transition whose target is not a phase of that contract MUST fail check.
  The diagnostic MUST name the contract and the target.
- Two phases with the same name MUST fail check.
- A contract that declares no `start` MUST NOT parse.

Postconditions:

- Tests: `tests/grammar.rs` (`req:contracts-008`).
