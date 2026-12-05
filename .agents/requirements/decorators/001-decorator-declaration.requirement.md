---
id: decorators-001
title: A decorator declaration parses with its own keyword and optional parameters
spec_ref: ".agents/specifications/decorators.spec.md#declaring-a-decorator; .agents/specifications/decorators.spec.md#syntax-tree"
---

# Decorator Declaration

## Requirement

Preconditions:

- A Kith source document is parsed by the Kith grammar.

Expected behavior:

- `decorator Name = Expression;` MUST parse as a top-level declaration with
  `kind: "decorator"`, `name`, `pattern` equal to End (`{ kind: "end" }`), and
  `expression`.
- `decorator Name<p: Pattern> = Expression;` MUST parse with `pattern` equal to
  the written parameter pattern.
- `export decorator Name = Expression;` MUST add `Name` to the program's
  exports and include the decorator in `decorators`.
- A bare `export Name;` MUST export a previously declared decorator the same
  way it exports a component or contract.

Postconditions:

- Tests: `tests/grammar.rs`.
