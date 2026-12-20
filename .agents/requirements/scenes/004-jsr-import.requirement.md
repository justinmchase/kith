---
id: scenes-004
title: jsr kith imports load a package export and take named exports
spec_ref: .agents/specifications/scenes.spec.md#import-and-export
---

# JSR program imports

## Requirement

Preconditions:

- A `.kith` file imports `jsr:@scope/name` or `jsr:@scope/name/export`.
- The package version publishes `kith.jsonc` whose `exports` map that name
  to a `.kith` file.

Expected behavior:

- `kith check` and `kith run` MUST fetch that package from JSR, parse the
  exported `.kith` file, and bind the named exports.
- A relative import inside the fetched file MUST load another `.kith` file
  from the same package version.
- A missing export, a missing `kith.jsonc`, or an export that is not a
  `.kith` file MUST fail.
- A module name starting with `@` MUST rewrite through the entry project's
  `kith.jsonc` `imports` map. An unmapped module name MUST fail.
- `kith parse` MUST NOT fetch the package.
- Uffda's `JsrPackages` loader MUST NOT be the resolver of these `.kith`
  imports.

Postconditions:

- Tests: `tests/jsr.rs` (`req:scenes-004`).
