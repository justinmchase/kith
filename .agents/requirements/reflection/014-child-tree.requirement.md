---
id: reflection-014
title: The child tree includes port children and unnamed children
spec_ref:
  - .agents/specifications/reflection.spec.md#live-instances
  - .agents/specifications/scenes.spec.md#definitions
---

# Child tree reflection

## Requirement

Preconditions:

- A parent declares port `child` filled by `Child` and also constructs an
  unnamed `Other` child.

Expected behavior:

- Reflecting the parent MUST list both children.
- The port child MUST report port name `child`.
- The unnamed child MUST report no port name.
- The nested child tree from the root MUST include both descendants.

Postconditions:

- Tests: `tests/host_reflect.rs` (`req:reflection-014`).
