# Testing

This chapter defines how a Kith program declares and runs tests: `[Test]`
scenes, fixtures, the `kith test` command, and pass/fail. Components and ports
are in [components](./components.spec.md). Scenes and parameters are in
[scenes](./scenes.spec.md). Decorators are in
[decorators](./decorators.spec.md). Mocks are in
[contracts](./contracts.spec.md). Terms are in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Test scene**: a scene that carries `Test` metadata. It is a test space: one
  case the runner executes.
- **Fixture**: a component marked with `Fixture` metadata. The test runner
  constructs it according to its `Scope` and supplies it to scenes that
  `[Use]` it.
- **Scope**: the lifetime of a fixture: `@Space` (one instance per test
  scene), `@Module` (one instance per loaded program for that `kith test`
  entry), or `@Run` (one instance per `kith test` process when the CLI
  loads more than one entry).
- **Scene parameter**: a named instance slot on a scene. The test runner binds
  fixture instances to parameters before the scene body runs.
- **Place**: using an existing instance as a node in the scene tree
  (`name { … }`), as opposed to constructing a kind (`Kind()`).

## Axioms

- Discovery MUST use the loaded program's metadata after decorator
  preparation. It MUST NOT scan source text for the string `[Test]`.
- A program is loaded once per `kith test` entry. Each selected test scene
  gets its own space (subgraph) inside that load's host lifetime.
- Fixtures are ordinary components. The unit under test talks to them with
  ports and messages. `[Use]` controls construction and lifetime, not a
  second calling convention.
- Assertions are in-band: handlers match messages, then the root
  `complete`s. The runner does not add a parallel assert language in this
  chapter.
- Scenes are entry roots (app or test space). Apps compose **components**,
  not nested scenes.

## Constraints

### Builtin `kith:test`

- The built-in module `kith:test` MUST export these decorators:

| Decorator | Arguments | Role |
| --- | --- | --- |
| `Test` | none | mark a scene as a test space |
| `Skip` | `reason: string` | skip; report skipped with the reason |
| `Only` | none | if any selected scene has `Only`, run only those |
| `Timeout` | `ms: number` | per-space drain deadline; when omitted the runner MUST use 5000 ms |
| `Category` | one or more values; symbols preferred (`@Unit`) | classify; filter with `--category` |
| `Fixture` | none | mark a component as a fixture |
| `Scope` | one symbol: `@Space`, `@Module`, or `@Run` | fixture lifetime; default `@Space` when `Fixture` is present and `Scope` is omitted |
| `Use` | one or more component names | fixtures this scene takes, left to right |

- Authors MAY declare equivalent decorators in-module. The builtin names are
  the ones `kith test` looks up in metadata by default.
- Category and scope arguments SHOULD be symbols (`[Category @Unit]`,
  `[Scope @Module]`). Strings MUST also be accepted.

### Declaring a test scene

```kith
import "kith:test" Test Skip Only Timeout Category Fixture Scope Use;
import "kith:mock" Mock;

[Fixture]
[Scope @Module]
component PingDouble {
  start {
    on down @Ping host:string {
      send up @Pong host 1;
    }
    on down @Record {
      send up @Record { messages: [] };
    }
  }
}

[Fixture]
[Scope @Space]
component DriveGo {
  sut: Box;
  start {
    on init {
      send to sut @Go "example.com";
    }
    on up @Record { messages } {
      complete { ok: true, messages };
    }
  }
}

[Test]
[Category @Unit]
[Use DriveGo PingDouble]
export scene PingReplies(go: DriveGo, ping: Ping) {
  go {
    sut = Box() {
      ping = ping;
    }
  }
}
```

- A test scene MUST carry `Test` metadata.
- A test scene MAY take parameters. Each parameter is `name: Kind` where
  `Kind` is a component or a contract. Parameters are instances the runner
  supplies.
- The scene body MUST wire those instances explicitly. `name { … }` places
  an existing parameter (or other bound instance) and fills its ports.
  `Kind()` constructs. `ping = ping` binds a port to an instance.
- `kith run` MUST reject a scene that has parameters. Only the test runner
  binds scene parameters in this chapter.

### Fixtures and `[Use]`

- A fixture component MUST carry `Fixture` metadata. `Scope` defaults to
  `@Space` when omitted.
- `[Use A B]` on a test scene MUST list the fixtures the runner supplies for
  that scene, in order. Each name MUST resolve to a `Fixture` component.
- The runner MUST bind each `[Use]`d fixture to a scene parameter whose type
  is that component or a contract that component claims. Binding is by
  compatible kind: a parameter `ping: Ping` MAY bind a fixture that claims
  `Ping`. A parameter `go: DriveGo` MUST bind the `DriveGo` fixture.
- When two parameters could bind the same fixture, check MUST fail unless
  names disambiguate (parameter name equals fixture component name).
- Every `[Use]`d fixture MUST bind exactly one parameter. Every parameter
  MUST be bound by exactly one `[Use]`d fixture.

### Fixture lifecycle

- **Load once**: parse, resolve, prepare decorators, check. Reflect
  `program.scenes` for `Test` metadata.
- **Host lifetime**: one host World (or equivalent) per loaded entry for the
  duration of that entry's tests.
- **`@Module`**: construct and init once before the first selected test that
  uses the fixture. Reuse that instance for later tests in the same load.
  A test scene MUST NOT place children onto a live `@Module` instance
  (`ping { … }` MUST fail check). It MAY only bind it into a port
  (`ping = ping`).
- **`@Space`**: for each selected test scene, construct the fixture without
  init, run the scene body (port fills / children), then offer init to **all**
  of the space's new instances in one wave — including space-scoped fixtures
  that were only bound into a port and never placed as a root — then run the
  case. Tear down space-scoped instances when the case ends. A port-fill-only
  `@Space` fixture MUST NOT receive init before the scene body runs.
- **`@Run`**: like `@Module`, but shared across every entry in one `kith test`
  process once the CLI loads more than one entry. Until multi-entry discovery
  lands, a single-entry `kith test` MUST treat `@Run` as `@Module`.

### Discovery and filtering

Given a loaded, prepared program:

1. Collect scenes with `Test` metadata.
2. Scenes with `Skip` are not run; report them as skipped with the reason.
3. If any remaining scene has `Only`, keep only those.
4. Apply an optional name filter and an optional category filter.
5. For each remaining scene, in stable source order, run one space.

- This chapter's CLI shape is one entry file (and its imports):
  `kith test <file> [Name] [--category Category]…`.
- `kith test path` MUST load `path` as that entry.
- `kith test path Name` MUST keep only the test scene named `Name`.
- `--category` MAY appear more than once. Each value is a category label;
  `@Unit`, `Unit`, and the symbol text form MUST match the same label after
  normalizing away a leading `@` or an `s"…"` encoding. A scene is kept when
  its `Category` metadata includes **any** of the requested labels.
- Directory / multi-file `kith test` discovery is deferred; see
  [cli](./cli.spec.md#deferred-commands).
- Exported non-`Test` scenes MUST still be exactly zero or one for
  `kith check` / `kith run`. Many `[Test]` scenes MUST be allowed beside
  that one `Main`. `kith test` MUST NOT run `Main` unless it carries
  `Test` (authors MUST NOT do that).

### Running a space and pass/fail

- After the space's tree is built and inited, the runner MUST drain
  mailboxes and timers until the root `complete`s, a turn fails, or the
  scene's `Timeout` (or the 5000 ms default) elapses.
- **Pass**: the root `complete`s (`complete;`, `complete null;`, or
  `complete { … }`). A missing or null completion payload MUST count as
  pass. An object payload MUST count as pass unless its `ok` field is
  exactly `false`.
- **Fail**: a runtime or check error during the space; `complete` with
  `{ ok: false, … }`; or timeout.
- Setup that needs messages MUST live in a driver fixture's `on init` or in
  the root's handlers. This chapter does not define a `[Send …]` attribute.
- The runner MUST print a per-scene result (pass, fail, or skipped). The
  process MUST exit 0 when every selected scene passed or was skipped, and
  MUST exit nonzero if any scene failed.

### Assertions

- A test asserts by ordinary matching: `on up` patterns, `@Record` against a
  mock, then `complete { ok: true, … }` or `complete { ok: false, reason }`.
- The runner MUST NOT snapshot fields as the pass criterion unless a later
  chapter says so.

## Syntax tree

Additions beside [scenes](./scenes.spec.md#syntax-tree) and
[decorators](./decorators.spec.md#syntax-tree):

- Scene: `parameters: [{ name: string, type: string }]`, `attributes`,
  `metadata` (after prepare).
- Root or child MAY be a **place**: `{ kind: "place", name: string,
  children: [Instance | Place] }` — the named binding is an existing
  instance; the block fills its ports.
- Constructed nodes stay `{ kind: "instance", component, key, args,
  children }`.

## Deferred

These MAY land later. They are not required of this chapter.

- Directory / multi-file `kith test` discovery and true process-wide `@Run`
  sharing across those entries.
- A `[Send …]` attribute that injects into the root after init.

## Why this design

- **Reflect, don't grep.** Decorators already produce metadata. The test
  runner is a consumer of that metadata, like any other extension.
- **Load once, space per case.** Shared `@Module` fixtures need a host that
  outlives one case; `@Space` fixtures need isolation. One load, subgraph
  per test, keeps both.
- **Parameters make the runner visible.** Magic port stuffing hid the graph.
  Scene params plus `name { }` / `ping = ping` keep composition explicit.
- **Messages assert.** A second expect language would fight Kith's rule that
  messages cause behavior. `complete { ok }` is enough for the runner.
