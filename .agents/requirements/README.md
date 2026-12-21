# Kith requirements

Testable requirements derived from the chapters in
[`../specifications/`](../specifications/README.md), one per file under a topic
folder. Each cites the section it refines in `spec_ref`, and the tests that
verify it cite it with `req:{id}`.

## Components

- [Has-a children](./components/001-has-a-children.requirement.md)
- [One start state](./components/002-start-state.requirement.md)
- [Explicit routing](./components/003-explicit-routing.requirement.md)
- [Unmatched send up and send to](./components/004-unmatched-routing.requirement.md)
- [First matching handler](./components/005-first-match.requirement.md)
- [Ping example](./components/006-ping-example.requirement.md)
- [writeLine diagnostic](./components/007-print.requirement.md)
- [Else handler](./components/008-else.requirement.md)
- [Goto state](./components/009-goto.requirement.md)
- [Unnamed start and else complete](./components/010-start-else-complete.requirement.md)
- [Mock ship callback](./components/011-mock-ship.requirement.md)
- [Route lists](./components/012-on-route.requirement.md)
- [Complete is not a state](./components/013-complete.requirement.md)
- [Construction init](./components/014-init.requirement.md)
- [Send self](./components/015-send-self.requirement.md)
- [Terminal statements](./components/016-terminal.requirement.md)
- [Message sequences](./components/017-message-sequence.requirement.md)
- [Field pattern match](./components/018-field-match.requirement.md)
- [Handler expression returns](./components/019-expr-stmt.requirement.md)
- [Unreachable instances are destroyed](./components/022-unreachable-destroyed.requirement.md)
- [Dynamic children](./components/023-dynamic-children.requirement.md)
- [A field post must match before the turn leaves](./components/024-post-conditions.requirement.md)
- [A field pre is matched on entry before post](./components/025-entry-patterns.requirement.md)
- [A field exists only in the states its in clauses name](./components/026-state-scoped-fields.requirement.md)
- [send to a field sends to one value or offers each array element](./components/027-send-to-array-field.requirement.md)

## Contracts

- [A claimant implements the contract's states](./contracts/001-claim-implements-states.requirement.md)
- [A reply must match the current phase](./contracts/002-reply-matches-phase.requirement.md)
- [A mock records and does not fail](./contracts/003-mock-records.requirement.md)
- [Each message consumes one expectation](./contracts/004-expectation-reply.requirement.md)
- [Record is answered by a message](./contracts/005-record-message.requirement.md)
- [A contract port accepts a claim](./contracts/006-contract-port.requirement.md)
- [A mock does not enforce the contract](./contracts/007-mock-does-not-enforce.requirement.md)
- [A contract is a well-formed machine](./contracts/008-contract-is-a-machine.requirement.md)

## Decorators

- [Decorator declaration](./decorators/001-decorator-declaration.requirement.md)
- [Attributes on components and contracts](./decorators/002-attributes-on-components-and-contracts.requirement.md)
- [Metadata only](./decorators/003-metadata-only.requirement.md)
- [Unknown and duplicate decorators](./decorators/004-unknown-and-duplicate.requirement.md)

## Reflection

- [Global reflection callables](./reflection/001-host-callables.requirement.md)
- [Handler instance bindings](./reflection/002-handler-bindings.requirement.md)
- [Parent reflects a child](./reflection/003-parent-reflects-child.requirement.md)
- [Child reflects its parent](./reflection/004-child-reflects-parent.requirement.md)
- [One-instance snapshot](./reflection/005-snapshot-shape.requirement.md)
- [One-hop navigation](./reflection/006-one-hop-navigation.requirement.md)
- [Field-hold cycle](./reflection/007-field-hold-cycle.requirement.md)
- [Reserved handler names](./reflection/008-reserved-names.requirement.md)
- [Uncached live reads](./reflection/009-live-uncached.requirement.md)
- [Named instances only](./reflection/010-named-instances.requirement.md)
- [Host live instance](./reflection/011-live-instance.requirement.md)
- [Host kind declaration](./reflection/012-kind-declaration.requirement.md)
- [Host observation](./reflection/013-host-observation.requirement.md)
- [Host child tree](./reflection/014-child-tree.requirement.md)
- [Host expression and AST](./reflection/015-expression-ast.requirement.md)

## Testing

- [Discover test scenes](./testing/001-discover-test-scenes.requirement.md)
- [Unique run scene ignores tests](./testing/002-unique-run-scene-ignores-tests.requirement.md)
- [Scene parameters and place](./testing/003-scene-params-and-place.requirement.md)
- [Fixture Use and scopes](./testing/004-fixture-use-and-scopes.requirement.md)

## Scenes

- [Nested construction](./scenes/001-nested-construction.requirement.md)
- [Exported scene is run](./scenes/002-exported-scene-is-run.requirement.md)
- [Port kind fill](./scenes/003-port-kind.requirement.md)
- [JSR program imports](./scenes/004-jsr-import.requirement.md)

## Dispatch

- [Serial FIFO turns](./dispatch/001-serial-fifo.requirement.md)
- [Self-send later turn](./dispatch/002-self-send-later.requirement.md)
- [Delayed send](./dispatch/003-send-after.requirement.md)

## Uffda host

- [Evaluate expressions](./uffda-host/001-evaluate-add.requirement.md)
- [Match patterns](./uffda-host/002-match-object.requirement.md)
- [Match Then sequences](./uffda-host/003-match-then.requirement.md)

## Runtime

- [Rand host callable](./runtime/001-rand.requirement.md)
- [Http mock callback](./runtime/002-http-mock.requirement.md)
- [Health check window](./runtime/003-health-check.requirement.md)
- [Stdlib stream functions](./runtime/004-stdlib-streams.requirement.md)
- [Async send join](./runtime/005-async-send.requirement.md)
- [Library and CLI packages](./runtime/006-packages.requirement.md)
- [Incremental id](./runtime/007-id.requirement.md)
- [Embed Kith programs](./runtime/008-embed-kith-ast.requirement.md)
- [JSR grammar package](./runtime/009-jsr-grammar-package.requirement.md)

## Grammar

- [Parse to syntax tree](./grammar/001-parse-ast.requirement.md)
- [Import and export](./grammar/002-import-export.requirement.md)

## CLI

- [Parse check compile run](./cli/001-commands.requirement.md)

## Built-ins

- [kith: import](./builtins/001-kith-import.requirement.md)
- [Data values](./builtins/002-data.requirement.md)
- [Stream pipe](./builtins/003-stream.requirement.md)
- [Time values and Clock](./builtins/004-time.requirement.md)
- [Timer component](./builtins/005-timer.requirement.md)

## Random

- [Numeric draws](./random/001-numeric-draws.requirement.md)
- [Seeded Random](./random/002-seeded-component.requirement.md)

## Persistence

- [Store](./persistence/001-store.requirement.md)

## Edges

- [Net](./edges/001-net.requirement.md)
- [Http](./edges/002-http.requirement.md)
- [Stdio](./edges/003-stdio.requirement.md)
- [Fs](./edges/004-fs.requirement.md)
- [Encoding](./edges/005-encoding.requirement.md)
- [Crypto](./edges/006-crypto.requirement.md)
- [Path](./edges/007-path.requirement.md)
- [Process](./edges/008-process.requirement.md)
- [Hello world server](./edges/009-hello-world.requirement.md)
- [Http example server](./edges/010-http-example.requirement.md)
