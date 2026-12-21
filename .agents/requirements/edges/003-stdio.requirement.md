---
id: edges-003
title: "kith:stdio is the process byte streams"
spec_ref: .agents/specifications/edges.spec.md#stdio
---

# Stdio

## Requirement

Preconditions:

- A program imports `Stdin`, `Stdout`, and `Stderr` from `kith:stdio`.

Expected behavior:

- `Stdin` `"Pull"` MUST reply `"Chunk" bytes` or `"End"`. A `"Chunk"` whose
  bytes are a hold copy MUST reply `"Error" "bytes"` and MUST NOT deliver
  a reflectable instance.
- `Stdout` and `Stderr` `"Push" bytes` MUST reply `"Pushed"`. `"Close"` MUST
  reply `"Closed"`.
- `"Push"` of an instance hold MUST reply `"Error" "bytes"` and MUST NOT
  write the hold's runtime token.
- Constructing `Stdout` MUST suppress the `kith run` result record. `print`
  MUST still write codec text to process stderr.
- A second `"Pull"` on `Stdin` while one is in flight MUST reply
  `"Error" "busy"`.

Postconditions:

- Tests: `tests/edges.rs` and `tests/reflect.rs` (`req:edges-003`).
