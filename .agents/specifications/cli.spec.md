# CLI

This chapter defines the `kith` command-line interface: the operator surface
for parsing, checking, compiling, and running Kith programs. How those commands
use Uffda is defined in [runtime](./runtime.spec.md). Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Purpose

`kith` is a CLI in the same family as `uffda`: a distributable binary that
parses a language, emits artifacts, and runs them. It is not a wrapper that
invokes the `uffda` binary for `.kith` files. It links `uffda-runtime` and
embeds Kith's compiled grammar.

## Commands

The executable name MUST be `kith`. The initial surface MUST be:

| Command   | Does |
| --------- | ---- |
| `parse`   | Print the syntax tree of a `.kith` source file. |
| `check`   | Resolve and check a program without constructing actors or running turns. |
| `compile` | Write a versioned program artifact and print its path. |
| `run`     | Execute a source file or a compiled artifact. |
| `test`    | Load a program, discover `[Test]` scenes by metadata, run each space. |
| `--version` | Print the CLI package version and exit 0. |

- Invalid input and runtime failures MUST produce diagnostics and a nonzero
  exit.
- `parse` and `check` MUST NOT construct component actors or send messages.
- `compile` MUST be reproducible from the same sources and grammar artifacts.
- `run` MUST execute only compiled trees: if given source, it compiles first
  (in memory or to the artifact path) and then interprets. `run` and
  `check` MUST accept raw `.kith` source and a `.kith.ast` artifact.
  Embedding a program into another binary is an optimization in
  [runtime](./runtime.spec.md#run-modes). It does not remove either CLI mode.
- `run` MUST start the unique exported scene of the program, offer
  construction init, then drain. `--message` is optional: a root that
  `send self`s from `on init` begins without an inject. `parse` prints
  one file's syntax tree as a Uffda data codec record and MUST NOT resolve
  imports.   `check` and `compile` MUST resolve relative and `jsr:` `.kith` imports before
  checking. `compile` MUST write a `.kith.ast` data codec artifact. `run` MUST
  print a data codec record of the root component's fields, or of its
  completion when the root has `complete`d. Writes to the
  program's `stdout` stream (`(writeLine stdout V)`, `(print V)`) MUST go
  to process stderr as data codec records so process stdout stays the run
  result. That is a stream binding, not a keyword. Constructing `Stdout`
  from `kith:stdio` takes over process stdout: pushed bytes are the process
  stdout, and `kith run` MUST NOT also write the result record. `print`
  stays on process stderr. `@Exit code` on `kith:process` sets the process
  status after the turn and MUST NOT print a reply. Arguments after the
  program path, and after `kith run`'s own flags, are the frozen argv.
  `--message` is JSON when the text is JSON: an object, a string, or an
  array of send arguments. When the text is not JSON, it is a data codec
  record, so a symbol argument is `s"Name"`.
  `kith run examples/ping.kith --message '[s"Ping" 7]'` injects the symbol
  `Ping` and `7`. `run` MUST drain mailboxes and
  advance pending `send after` timers ([timers](./timers.spec.md)).
- `test` MUST follow [testing](./testing.spec.md): load once, reflect
  `Test` metadata, filter, run each space. Usage is
  `kith test <file> [Name] [--category Category]…`. `kith test app.kith`
  runs every non-skipped test scene. `kith test app.kith Name` runs one
  scene. Each `--category` keeps scenes whose `Category` metadata includes
  that label (any match). Exit 0 when every selected scene passed or was
  skipped; nonzero if any failed.

## Distribution

The executable is a GitHub Release asset, the same shape as the `uffda`
CLI. It is not the crates.io package a higher-level language depends on.
That library is `kith-runtime`, defined in [runtime](./runtime.spec.md#packages).

- A release tag is the SemVer in the CLI package version, with no leading
  `v`.
- A push to the default branch drafts the next release. The draft tag is the
  next SemVer after the latest published stable release. `major` or `minor`
  labels on pull requests merged since that release select the bump;
  otherwise the bump is `patch`. Publishing the draft creates the git tag.
  Attaching the CLI assets leaves that draft unpublished.
- Each release MUST attach `kith-{version}-{target}` for the host targets
  below, `SHA256SUMS`, and `install.sh`. Windows assets use a `.exe` suffix.
- Targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
  `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`,
  `x86_64-apple-darwin`, `aarch64-apple-darwin`.
- `install.sh` installs the Linux asset for the host architecture after
  checking `SHA256SUMS`.
- The grammar embedded in that binary MUST have been compiled by a released
  `uffda` CLI during the release build, then embedded with
  `uffda_runtime::embed::rust` as [runtime](./runtime.spec.md#reuse)
  specifies. That embed keeps the original grammar AST and the native
  declaration constructors. It MUST NOT enable Uffda's `embed-languages`
  feature.
- Publishing that release MUST also publish `@justinmchase/kith` to JSR, as
  [runtime](./runtime.spec.md#packages) defines. The JSR package is the
  grammar and its compiled artifacts, not the CLI binary.

## Deferred commands

These MAY be added later. They are not required of the first executable slice.

- `fmt`
- `lsp`
- `mcp`
- Multi-file / directory `test` discovery beyond one entry and its imports.

The grammar and source locations MUST stay suitable for formatting and a
language server.

## Project file

- A Kith application project MUST be able to name itself without an
  `uffda.jsonc` at its root. The project file is `kith.jsonc` and the
  lockfile is `kith.lock`, with Uffda's project shape (`imports`, `exports`,
  `languages`, `outDir`). `imports` maps module names to `jsr:` specifiers.
  A published program package MUST ship `kith.jsonc` whose `exports` map
  names to `.kith` files.
- The grammar crate inside this repository MAY use `uffda.jsonc` so the
  released `uffda` CLI can compile `.uff` sources during the `kith` build.
- `--config <path>` MUST select a project file regardless of its name.

## Open questions

- **Selecting among several exported non-`Test` scenes** from the CLI
  (`kith run --scene`), if a later slice allows more than one app entry.
- **Exit codes** for `parse` / `check` / `compile` / `run` aligned with
  Uffda (usage/execution 2, bad project 3) vs a Kith-specific table. `test`
  exit codes are fixed in [testing](./testing.spec.md#running-a-space-and-passfail).
- **Stdin / `-e` / `--json`.** Parse, compile, and run already use the data
  codec. JSON output flags MAY follow Uffda later.
