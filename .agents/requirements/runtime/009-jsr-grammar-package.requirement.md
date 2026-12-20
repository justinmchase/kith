---
id: runtime-009
title: The JSR package exports the Kith grammar and ships compiled artifacts
spec_ref: .agents/specifications/runtime.spec.md#packages; .agents/specifications/cli.spec.md#distribution
---

# JSR grammar package

## Requirement

Preconditions:

- The repository is the Kith grammar project with `uffda.jsonc` exporting
  `./src/grammar/kith.lang.uff`.

Expected behavior:

- `deno.jsonc` MUST name `@justinmchase/kith` and export `"."` to `./mod.ts`.
- `publish.include` MUST list `mod.ts`, `uffda.jsonc`, `README.md`, the
  grammar `.uff` source, and `bin`. `publish.exclude` MUST un-ignore `bin`.
- `uffda.jsonc` MUST export `"."` to `./src/grammar/kith.lang.uff` with
  `outDir` `./bin`.
- The Publish workflow MUST compile that grammar with a released `uffda`
  CLI, dry-run `npx jsr publish`, and publish with GitHub OIDC
  (`id-token: write`). It MUST NOT use `JSR_TOKEN`.
- The package MUST NOT publish a JavaScript or TypeScript library API.

Postconditions:

- Tests: `tests/packages.rs` (`req:runtime-009`).
