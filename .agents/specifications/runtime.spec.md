# Runtime

This chapter defines how Kith's runtime sits on Uffda's: what it reuses,
what it implements itself, and why components are not
Uffda runtime types. Dispatch semantics are in [dispatch](./dispatch.spec.md).
The operator surface is in [CLI](./cli.spec.md). Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Uffda runtime**: the published `uffda-runtime` crate. It parses with Uffda
  languages, matches patterns, evaluates expressions, resolves `.uff` modules,
  and holds values.
- **Kith runtime**: this language's interpreter. It owns the instance tree,
  mailboxes, routing, and actor turns.
- **Grammar pipeline**: Kith's language, authored as `.uff`, compiled by the
  Uffda CLI to `.uff.ast` artifacts, and embedded in the `kith` binary with
  `uffda_runtime::embed::rust`.
- **Program pipeline**: `.kith` modules parsed by that grammar, with relative
  imports resolved, checked, and interpreted from the unique exported scene.
  A higher language MAY embed the compiled `.kith.ast` with
  `kith_runtime::embed::rust`.

## Axioms

- Uffda does not know what a component, scene, actor, or mailbox is.
- Matching a message and evaluating an expression are Uffda's work. Scheduling
  those matches as turns of actors is Kith's work.
- A Kith program is not a Uffda module declaration. Lowering `.kith` source
  with Uffda's `UffdaRuntimeCompiler` is not how programs run.
- Host-language native functions inside expressions MUST NOT be how sends,
  spawns, or `goto` happen. Those are transition statements the Kith runtime
  performs after a match. Host I/O is an intercepted invocation, not a
  Kith keyword.

## Constraints

### Reuse

- Every Uffda git dependency MUST name release tag `0.11.2` and crates.io
  `version = "0.11.2"`. The pin MUST be that tag. It MUST NOT be a commit
  hash, a branch name, or `@main`. Kith MUST NOT fork or vendor Uffda's
  matcher, evaluator, or value heap.
- `kith-runtime` MUST depend on `uffda-runtime` and `uffda-heap` that way.
  The `kith` package MUST depend on `uffda-runtime` that way, both as a
  normal dependency and as a build-dependency. `cargo publish` keeps the
  version and drops the git key; a workspace build still resolves the tag.
- Grammar sources MUST import Uffda's published tokenizer, pattern, and
  expression grammars rather than copying them. The released `uffda` CLI
  resolves that import as a semver range and does not resolve a git
  commit, so the grammar import stays on the released JSR package. Kith's
  grammar recognizes `@Name` and projects `{ kind: "symbol", name }`. The
  pinned runtime evaluates that node as the registry symbol `Name`, the
  same value as `s"Name"`, `@symbol"Name"`, and `(symbol "Name")`.
- Compiling those `.uff` grammar sources MUST use a released `uffda` CLI
  at that same tag. The GitHub Action
  `justinmchase/uffda/.github/actions/uffda-setup` stays on that tag.
  The CLI package's `build.rs` MUST call `uffda_runtime::embed::rust` on
  the `.uff.ast` tree that `uffda compile` wrote. The generated Rust MUST
  keep the original AST (`DECLARATIONS`, via `include_str!`) and native
  `ModuleDeclaration` constructors (`native_declarations()`). The running
  CLI MUST load the grammar through those native constructors. The package
  MUST NOT enable Uffda's `embed-languages` feature and MUST NOT embed the
  grammar with `uffda-build`. That feature only embeds Uffda's own grammars
  into the `uffda` CLI. The library crate MUST NOT embed the Kith grammar.

### Do not extend Uffda for actors

- Kith MUST NOT require Uffda to add component, actor, mailbox, or
  cluster types to its runtime.
- Kith MUST NOT encode dispatch as a Uffda pattern over a message stream, or
  as a host future inside expression evaluation. Mailboxes and schedules are
  not pattern input.
- When Uffda is missing a capability that is still matching or values (for
  example closed object patterns), that change belongs in Uffda. When it is
  missing a capability that is instances and turns, that change belongs in
  Kith.

### Two artifacts

- Grammar artifacts are Uffda ModuleDeclarations (`.uff.ast`). They are build
  inputs of the `kith` binary.
- Program artifacts are Kith syntax trees (and later checked IR) encoded as
  Uffda data codec records with the **`.kith.ast`** extension. They are
  outputs of `kith compile`. They MUST NOT be Uffda module declarations, and
  they MUST NOT be JSON.

## Packages

Higher-level languages link a library. Operators install a binary. Those are
different packages, on the same split Uffda uses: libraries on crates.io, the
product CLI on GitHub Releases.

The repository is a Cargo workspace. crates.io publish MUST be the library
crates below. That publish MUST leave `publish = false` on the CLI package.
The combined package MUST NOT be published to crates.io. The crate name `kith`
is taken on crates.io by an unrelated project.

| Package | Ships as | A language uses it to |
| --- | --- | --- |
| `kith-runtime` | crates.io | check and run a `Program`: the instance tree, mailboxes, turns, host boundary, and the `kith:` modules |
| `kith` | GitHub Release assets `kith-{version}-{target}` | parse `.kith` source. It embeds the grammar and depends on `kith-runtime` |
| `@justinmchase/kith` | JSR | import the Kith grammar as `jsr:@justinmchase/kith`. Uffda's resolver loads that `.uff` export and its compiled artifact |

`kith-runtime` holds `ast`, `artifact`, `embed`, `doc`, `codec`, `dispatch`,
`host`, `interpreter`, `reflect`, and `builtin`. It depends on `uffda-runtime` and
`uffda-heap` at the release tag and matching crates.io version in
[Reuse](#reuse). It accepts a `Program` value. Parsing `.kith` text and
embedding `kith.lang.uff` stay in the CLI package. `embed::rust` is the
build hook a higher language calls; it does not embed the Kith grammar.

The CLI package holds `main`, argument parsing, `parse` / `compile`, and the
grammar build. `kith --version` prints that package version. Parsing `.kith`
text stays in that package. `kith-runtime` accepts a `Program`, including one
loaded from `.kith.ast` text.

The JSR package MUST be a grammar package, the same split Uffda uses after
its Rust cutover. It MUST NOT be a JavaScript or TypeScript library.
`deno.jsonc` MUST declare the TypeScript export `"."` → `./mod.ts`. That
module MUST export string constants that name the Rust CLI, crates.io
`kith-runtime`, and the grammar artifacts. Language exports MUST live in
`uffda.jsonc`: `"."` maps to `./src/grammar/kith.lang.uff`, and `outDir` is
`./bin`. The package MUST include `uffda.jsonc`, that `.uff` source, and the
compiled `bin/` tree so a consumer's `jsr:@justinmchase/kith` import resolves
through Uffda's `JsrPackages`. Publish MUST use GitHub Actions OIDC and
`npx jsr publish`. It MUST NOT use a `JSR_TOKEN`. The first publish of a
version MUST happen when that GitHub Release is published.

These stay inside `kith-runtime` until a later host needs a narrower link:

- A separate build crate. Program embedding is `kith_runtime::embed::rust`,
  called from the higher language's own `build.rs`.
- A codec crate. `doc` is a thin helper over Uffda's data codec.
- A builtins crate. The `kith:` modules are part of the runtime a language
  reuses. Splitting them waits until a host replaces one driver without
  linking the others.

## Run modes

Kith MUST support three ways to run a program. Precompile and embed are
optimizations. They MUST NOT remove the dynamic path.

- **Raw source.** The `kith` CLI MUST parse and run a `.kith` file directly.
  It MUST NOT require a precompiled artifact or a host embed.
- **Precompiled AST.** `kith compile` writes a `.kith.ast` data codec
  artifact. `kith run` and `kith check` MUST accept that artifact.
  `kith-runtime` MUST load the same artifact text into a `Program`.
- **Fully embedded.** A higher language's `build.rs` MAY call
  `kith_runtime::embed::rust` so the host binary contains the program.
  Check, interpret, host calls, and dispatch MUST stay available on that
  `Program` at runtime.

The CLI MUST keep running from raw source after embedding is available.
Dynamic parse, artifact load, check, and run APIs MUST stay available.

## Embedding

A language above Kith embeds `.kith` the way Kith embeds `.uff`.

- `kith compile` MUST write `.kith.ast` on disk before any embed. Embedding
  reads those files. It MUST NOT replace compile-to-disk.
- `kith_runtime::embed::rust` MUST be a public function a consumer calls
  from its own `build.rs`. The consumer depends on `kith-runtime` as a
  build-dependency. Cargo does not run the `kith` package `build.rs` as
  that hook. The inputs are the artifact directory, an optional authored
  `.kith` directory, a logical path prefix, and the output `.rs` path.
- The generated Rust MUST include both of these:
  - the original `.kith.ast` codec text (`PROGRAMS`, via `include_str!`),
    keyed by the logical `.kith` path
  - native `Program` constructors (`native_programs()` and
    `native_program_N()`) that do not decode that codec at the call site
- An empty artifact directory, or a directory that contains only JSON
  files, MUST fail. JSON is not an embedding fallback.
- When an authored directory is set, every `.kith` file MUST have a
  matching `.kith.ast`, and the artifact tree MUST NOT contain entries
  that have no authored source.
- The hook MUST NOT embed Uffda grammars and MUST NOT require
  `embed-languages`.

## Mechanism

```text
.uff grammars  --uffda compile-->  .uff.ast  --uffda_runtime::embed::rust-->  kith binary
.kith source   --kith parse/run->  syntax tree          (raw source; CLI default)
               --kith compile--->  .kith.ast            (precompiled AST)
               --kith_runtime::embed::rust-->  original AST + native Program
               --kith run--------> Kith runtime
                                      |  match message:  uffda-runtime Pattern
                                      |  eval expression: uffda-runtime Evaluation
                                      |  values:          uffda-runtime Value
                                      |  turns, mailboxes, tree, cluster: Kith
```

- `kith parse` loads the embedded Kith language, runs it as a Uffda language
  rule on the source text, and emits the syntax tree as one compact Uffda
  data codec record.
- `kith run` walks the unique exported scene: it constructs instances, enqueues messages, and
  for each turn calls Uffda to match `on` patterns and evaluate expressions in
  the body. Sends, spawns, joins, and same-turn stream writes are recorded as
  Kith effects and handed to the dispatcher or the bound stream.
- Import of one `.kith` file from another is Kith's module graph. Relative
  specifiers and `jsr:` package specifiers are resolved by Kith. Uffda's
  resolver remains the resolver of the grammar (`*.uff` / `jsr:`). Uffda's
  package loader supplies compiled `.uff` modules only, so a `.kith`
  package import MUST NOT go through it.

## Why this design

- **Uffda is a matcher, not an actor system.** Its public API already runs
  languages, matches structured values, evaluates expressions, and lets a
  consumer embed its own compiled grammars. That is the whole grammar and
  "did this message match" layer. Adding `Component` to that crate would couple
  Uffda's release train to clustering and mailboxes, and every Uffda language
  would inherit types it does not want.
- **Statements for the machine, invocations for the host.** If `send up` were
  a native expression, the dispatcher would be hidden in host calls. Walking
  the transition AST keeps matching and scheduling at the layers the
  [overview](./overview.spec.md#principles) names. Host I/O is still an
  expression: `(writeLine stdout x)` is a callee, not a keyword.
- **Own CLI, library Uffda.** Uffda's CLI `compile` lowers Uffda modules
  only; `parse --lang` selects Uffda, pattern, or expression, not an arbitrary
  project language. A `kith` binary that links `uffda-runtime` is the
  supported consumer shape, the same path as Uffda's in-tree consumer crate.
- **Languages are layers.** Kith consumes `uffda_runtime::embed::rust` for
  its grammar, then exposes the same compile-to-disk plus build-hook shape
  for `.kith` so Coleslaw (or another host) can embed Kith without forking
  it. Embed does not replace running from source.

### Host callables

Kith MAY intercept a named invocation while evaluating an expression AST.
The callee decides whether the result is this turn or a later message.

**Same-turn.** `(rand Lo Hi)` is a number in that range from World RNG,
inclusive when both bounds are integers. Snapshot MUST include the RNG so
restore is determined. `(random)`, `(uniform Lo Hi)`, `(bernoulli p)`, and
`(normal mean deviation)` draw on that same stream, as
[random](./random.spec.md#numeric-draws) defines. `(write stream V…)`,
`(writeLine stream V…)`, and `(print V…)` write to a stream capability and
return `undefined` this turn. `(print V…)` is `(writeLine stdout V…)`. World
binds `stdin`, `stdout`, and `stderr` in handler scope. They are not Uffda
globals. `(reflect I)`, `(parent I)`, `(child I name)`, and `(children I)`
are same-turn host callables, the same class as `(id)`. They are not Uffda
globals and not imports. [Reflection](./reflection.spec.md) defines them.
An unknown callee MUST fail evaluation.

### Identity

`(id)` is a same-turn host callable. It is not a Uffda global and not an
import. Each evaluation MUST return a new id. Constructing a component,
offering init, or running a handler that does not evaluate `(id)` MUST NOT
mint one.

The result is 32 lowercase hexadecimal digits, the text of 16 bytes, the
same width as a UUID. The layout is big-endian:

- Bytes 0–7 are the dispatcher clock in milliseconds.
- Bytes 8–11 are the increment for that timestamp.
- Bytes 12–15 are four random bytes.

The timestamp is the dispatcher clock in milliseconds, already stored as
`now`. `(id)` MUST NOT read the wall clock. A normal runtime
(`kith run`, `World::live`) starts that clock at the current wall time, so
an id sorts with real time and does not reuse a timestamp from a process
that started earlier or later. A test MAY start the dispatcher at 0
(`World::start`). A production run does not start at time 0.

The increment is the count of ids already returned at that same timestamp.
It starts at 0. A later timestamp MUST start again at 0. The hexadecimal
text MUST sort by timestamp, then by increment. On a test that starts the
dispatcher at 0 and leaves World RNG at its initial state, the first id is
`0000000000000000000000003c88596c` and the second is
`0000000000000000000000015e8885db`. An id at dispatcher time 1 ms on that
same test start is `0000000000000001000000003c88596c` and MUST sort after
both.

The random bytes are the low 32 bits of one World RNG step, the same step
`(rand Lo Hi)` takes. The call advances that generator by one step. It
MUST NOT advance the `Crypto` byte stream. A failed call MUST NOT mint and
MUST NOT advance World RNG. A normal runtime MUST seed World RNG from
entropy, so two processes that share a millisecond do not share those
bytes. A test MAY leave the generator at its initial state. Together the
timestamp, the increment, and those random bytes MUST make the id globally
unique in the way an ObjectId or a UUID is: time places it, the increment
separates calls in one millisecond of one runtime, and the random bytes
separate runtimes.

`(id)` takes no arguments. An argument MUST fail the expression.

The increment `4294967295` is the last id at one timestamp. On the test
start above, that id is `0000000000000000ffffffff3c88596c`. The next call
at that same timestamp MUST fail with a message containing `exhausted` and
MUST NOT change the increment or the generator. A later timestamp MUST
still return an id, with increment 0.

Snapshot MUST include `idTimestamp` and `idCounter` as decimal text.
`idTimestamp` is the dispatcher time the increment belongs to.
`idCounter` is the next increment at that time. A snapshot that omits
either restores it as zero. When the restored dispatcher time equals
`idTimestamp`, the next id continues from `idCounter`. When it differs,
the next increment is 0.

**Later-turn.** `(http_get url)` has no value this turn. It is legal only
as a send argument: `send self (http_get url)` starts the request and
delivers the result as that message when the host is done. Several async
arguments in one send wait for all (argument order, not completion order)
and deliver one array. `send after` is evaluate now, deliver later;
async I/O is deliver when the host is done. Combining `send after` with an
async argument MUST fail. Check MUST reject an async callee in assign,
field init, an expression statement, or nested argument position.

A same-turn callable MUST NOT block the dispatcher. A later-turn callable
MUST NOT return on this turn and MUST NOT attach a `{ P -> }` continuation.

### Host I/O

A host effect that takes time is a later message. It is not a blocked turn.
There is no `async` keyword and no match block on a call. `goto` after
`send self (http_get url)` is this turn. The result is matched with `on`
in the state that `goto` entered.

```kith
on down "Go" url:any {
  send self (http_get url);
  goto Fetching;
}

state Fetching {
  on { status: 200 url: any } {
    send up "ok";
    goto Idle;
  }
  else {
    send up "unknown";
    goto Idle;
  }
}
```

Two URLs that must both be 200 are one send of two async args, not two
sends (two messages would strand the second if the first `goto`s away):

```kith
on down "Go" url1:any url2:any {
  send self (http_get url1) (http_get url2);
  goto Fetching;
}

state Fetching {
  on a:any b:any {
    send up "ok";
    goto Idle;
  }
}
```

The mock `(http_get url)` delivers `{ status: 200, url }` after one
virtual second. A real host driver MAY replace that delay with a socket;
the program shape is the send and the `on`. N URLs known in source are N
arguments.

A child capability (the same shape as MockShip) MAY still take a request
**down** and `send after` a response **up**. A real host driver for that
kind MUST deliver on that same up route. The parent waits in another
state and matches `on up`.

1. A turn `send`s an async payload, or `send to`s a request to a child.
   That turn ends (`goto` is this turn).
2. The dispatcher is not blocked.
3. The host parks a timer, or performs HTTP / disk / a device off the
   dispatcher.
4. A later message carries the result (the send's route, or `send up`
   from the child).
5. The waiting state matches `on` and may `send up` again or `complete`.

A host driver MUST NOT run Kith `on` handlers for a child instance it
replaces. Same-turn stream writes are not Uffda `HostCallable` returns
that wait; they return `undefined` now. The real driver for a kind this
runtime provides is the built-in import in
[built-ins](./builtins.spec.md#registration). `Pipe`, `Clock`, and `Timer`
are those drivers. The scene-filled `Http` in `examples/health.kith` remains the user
mock and still replies with one `@Response`. `kith:http` is not this slice.
The mock does not import `kith:http`.

The normative program is `examples/health.kith`: a HealthCheck that probes
through Checking, Waiting, and Validating, then waits 5 seconds before the
next Tick. It `(writeLine stdout …)`s `"Healthy"` when the last three
statuses are 200, `"Unhealthy"` when none of them are 200, and
`"Indeterminate"` otherwise. The scene-filled `Http` child remains the
capability mock for that example; `(http_get url)` is the stdlib spelling
for the same later-message shape without a child.

```kith
component Http {
  start {
    on down @GET url:any {
      (writeLine stdout "Requested" url);
      send after (rand 1 3) up @Response 200 "ok";
    }
  }
}

component Client {
  http: Http;
  start Idle {
    on down @Go url:any {
      send to http @GET url;
      goto Sending;
    }
  }
  state Sending {
    on up @Response status:number body:any {
      send up @Done status body;
      goto Idle;
    }
  }
}

component HealthCheck {
  field s1: number?;
  field s2: number?;
  field s3: number?;
  client: Client;
  start Checking {
    on init {
      send self @Tick;
    }
    on self @Tick {
      send to client @Go "https://example.com";
      goto Waiting;
    }
  }
  state Waiting {
    on up @Done status:number body:any {
      s1 -> s2;
      s2 -> s3;
      s3 -> status;
      send self @Check s1 s2 s3;
      goto Validating;
    }
  }
  state Validating {
    on self @Check a:200 b:200 c:200 {
      (writeLine stdout "Healthy");
      send after 5 self @Tick;
      goto Checking;
    }
    on self @Check a:(number & not 200) b:(number & not 200) c:(number & not 200) {
      (writeLine stdout "Unhealthy");
      send after 5 self @Tick;
      goto Checking;
    }
    else {
      (writeLine stdout "Indeterminate");
      send after 5 self @Tick;
      goto Checking;
    }
  }
}
```

`Http` MUST NOT `complete` and MUST NOT `goto Sending`. It is a
scene-filled capability: it `send up`s a reply and stays in unnamed
`Start`. Unnamed start is not a `goto` target.

`Client` is the same shape. After `Done` it `send up`s and `goto Idle` so
HealthCheck can `Go` again. It MUST NOT `complete`. Returning to start
requires a named start (`start Idle`).

HealthCheck is the run root. Construction init `send self`s the first Tick;
the operator MUST NOT inject Tick. Checking sends Go and `goto Waiting`.
Waiting shifts the window, `send self` Check, then `goto Validating`.
Validating writes a line, `send after 5 self` Tick, then `goto Checking` so the
next Tick is taken in Checking. Arming Tick from Checking would deliver
it while Waiting if the GET takes longer than the delay. `send after` is
not a wait: the turn continues and the send is due later. `goto` is last.
`World::run` / `kith run` follow that timer forever; tests fire timers one
due-time at a time. Checking, Waiting, and Validating are one start and
two named states; a component MUST NOT declare three `start` states.

## Open questions

- **Artifact layout.** Whether `.kith.ast` files live under Uffda-style
  `outDir/ast/...` paths.
- **`.kith` package artifacts.** JSR `.kith` imports load `.kith` source.
  Whether a later package also ships `.kith.ast` is open.
- **Closed object patterns** for message shapes. That is an Uffda pattern
  gap, not an actor gap; track it upstream if Kith messages need it.
- **Host I/O adapters.** A built-in module binds its driver by import.
  `kith:http` is that driver. A user-declared `Http`, including the mock in
  `examples/health.kith`, stays a user component and does not import it.
  Device payloads are `Bytes`. Bodies use the stream messages.
