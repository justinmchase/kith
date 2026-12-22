# Glossary

This chapter defines Kith's vocabulary. Every chapter, and every keyword in the
language, uses these terms with these meanings. Kith is named for kith, not kin:
the company you keep by acquaintance, not by descent.

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Using the glossary

- A chapter MUST use a term from this glossary only with the meaning given here.
- A keyword that names one of these concepts MUST be the term itself (for
  example `component`, `contract`, `decorator`, `scene`, `send`, `to`,
  `else`, `goto`, `complete`, `after`, `up`, `down`, `self`, `init`, `or`).
- A new concept MUST be added here before a chapter relies on it.
- Kith MUST NOT take Coleslaw's domain terms (aggregate, manager, reactor,
  controller, command, event as Coleslaw defines them). Those belong to
  languages above Kith.

## Structure

- **Program**: the set of modules that make up one Kith application.
- **Module**: one Kith source file.
- **Built-in module**: a module named `kith:` plus one lowercase name. The
  host registers its declaration with the Uffda resolver. It is not
  downloaded and not locked. An import map does not rewrite it. Its
  functions and rules come from that declaration. Its components are host
  drivers.
- **Rule**: a pattern exported by a module. After import it is a pattern
  name, in the same scope as `number` and `string`. Matching it does not
  send and does not read a clock.
- **Package**: modules published together under one name and version, imported
  as Uffda's packages are.
- **Root**: the instance that has no parent. A running program has one root:
  the top-level component instance of its exported scene.
- **Scene**: a named entry tree that constructs component kinds, places
  supplied instances, fills ports, and may add unnamed children. An app or a
  test space is one scene. [Scenes](./scenes.spec.md) and
  [testing](./testing.spec.md) define parameters and test scenes.
- **Scene parameter**: a named instance slot on a scene (`name: Kind`) filled
  by an external binder such as `kith test`.
- **Place**: using an existing instance as a tree node (`name { … }`), not
  constructing a kind (`Kind()`).
- **Port**: a typed named slot on a component for one child
  (`name: Kind;`). `Kind` is a component or a
  [contract](./contracts.spec.md). The scene fills it.
  `send to name` addresses that instance. In every handler, the port name
  is that child instance.
- **Contract**: a named message protocol written as phases: in each phase,
  the inbound and outbound patterns and the phase each moves to. It is not a
  component. A component may claim at most one contract and then implements
  its states. [Contracts](./contracts.spec.md) define the claim, the runtime
  check, and `Mock`.
- **Decorator**: a named declaration that produces a value when applied to a
  component, contract, or scene through an attribute. Its name is not an
  ordinary reference. [Decorators](./decorators.spec.md) define declaration,
  attributes, and metadata.
- **Attribute**: a `[Name]` or `[Name arg…]` prefix on a component, contract,
  or scene that applies a decorator.
- **Metadata**: the object of applied decorator return values on one
  declaration, keyed by decorator name.
- **Reflection**: a handler read of one live instance through `(reflect I)`,
  plus one-hop navigation. Host observation of a prepared program or a
  live `World` MAY remain as tooling. [Reflection](./reflection.spec.md)
  defines both.
- **Test scene**: a scene with `Test` metadata. [Testing](./testing.spec.md)
  defines discovery and `kith test`.
- **Fixture**: a component with `Fixture` metadata, supplied to test scenes
  through `[Use]` and scene parameters.

## Uffda

- **Pattern**: a Uffda pattern. Messages, fields, and parameters are matched by
  patterns. A value has a pattern when the pattern matches it, and the value
  used is the value the pattern produces.
- **Expression**: a Uffda expression. Uffda globals compute values and have
  no side effects. Kith MAY intercept a host callable (`rand`, `writeLine`,
  `http_get`) while evaluating an expression AST; that is not a Uffda global.
  Same-turn I/O returns `undefined`. Async I/O has no same-turn return: it is
  a send payload whose result arrives as a message.
- **Stream**: a capability value for a byte stream (`stdin`, `stdout`,
  `stderr`). World binds the defaults in handler scope. A test or parent MAY
  bind a different stream. `(write stream V)` and `(writeLine stream V)` take
  the stream as the first argument.
- **Stdlib**: named host functions plus the types of the handles they accept.
  They are not keywords. `(print V…)` is `(writeLine stdout V…)`.

## Components and trees

- **Component**: a named, composable kind with a state machine, optional
  fields, and optional ports. Instances of a component are constructed by a
  scene. A component is not a subtype of another component.
- **Instance**: one running component, with its own identity, state,
  children, and mailbox.
- **Child**: an instance owned by another instance. Ownership is has-a.
- **Parent**: the instance that owns a child. An instance other than the root
  has exactly one parent. In every handler, `parent` is that instance, or
  `null` at the root.
- **Tree**: the has-a ownership graph of a running program. It is a tree: no
  instance has two parents, and no instance is its own ancestor.

## Messages and routing

- **Message**: a value, or a sequence of values packed as an array, sent from
  one instance to another and matched as a Uffda pattern at the receiver.
  One send argument is that value; two or more arguments are the array.
  Messages are the only communication that causes behavior.
- **Send**: the act of placing a message on a route. Sending does not wait for
  a handler. The keyword is `send`.
- **To**: a route to a named port (`send to name`), or to a field of that
  name. An array value is an offer to each instance the field holds. An
  element with no matching handler ignores the offer. Zero elements is
  success. A value that is not an array is a send to that one instance.
  A port names one child, and that child with no matching handler fails
  the send. A one-value field with no matching handler fails the same way.
- **Up**: a route toward the parent, and then toward the root if not consumed
  (`send up`). `on up` matches only that route at the receiver.
- **Down**: a route toward every direct child (`send down V`). The parent
  does not filter children and does not care which children take the
  message. A child with no matching `on down` ignores the offer. `on down`
  matches a `send to` / `send down` to this instance, and an inject. It
  does not match `send self` or init.
- **Self**: a route to this instance (`send self`). Taken on a later turn.
  A handler matches it when its route list includes `self`. Unqualified
  `on` is `up or down or self`. `on down` does not include `self`.
- **Or**: joins route names on a handler (`on up or down`). It is not
  Uffda pattern `|`.
- **Init**: a one-time offer to each scene-constructed component instance
  after the tree is built. It has no payload. Only `on init` matches.
  Unmatched init is dropped.
- **After**: a delay on a send (`send after Delay`). Delay is seconds. The
  send is delivered when the dispatcher clock reaches the due time. It is
  not a blocking wait.
- **Rand**: a Kith host callable `(rand Lo Hi)` that produces a number in
  that range from World RNG. Inclusive integers when both bounds are
  integers. It is not a Uffda global. `(random)`, `(uniform Lo Hi)`,
  `(bernoulli p)`, and `(normal mean deviation)` draw on that same stream.
- **Id**: the host callable `(id)`. Each call returns a new 16-byte value,
  the same width as a UUID and globally unique in that same way: 8 bytes of
  dispatcher time, 4 of increment, and 4 of random. A normal runtime starts
  the dispatcher clock at the current wall time. The call is the mint. A
  handler that does not evaluate it does not receive an id.
- **Reflect**: the host callable `(reflect I)`. It returns a snapshot of
  one live instance. It is not a Uffda global and not an import. It does
  not send. [Reflection](./reflection.spec.md) defines the snapshot.
- **Instance snapshot**: the object `(reflect I)` returns for one instance:
  kind, current state, declared states, completion, metadata, in-scope
  fields, claimed contracts, the port this instance fills, and declared
  ports. It does not include children.
- **Navigate**: the host callables `(parent I)`, `(child I name)`, and
  `(children I)`. Each call is one hop and returns instance values, `null`,
  or an array of instance values.
- **Consume**: a matched transition that handles a message so the message does
  not continue on its route.

## Machines

- **State**: a named condition a machine is in.
- **Start state**: the state a machine begins in. Unnamed `start { }` is
  not a `goto` target; `start Name` is.
- **Transition**: the handling of one enabling message in one state: matching
  a pattern, computing with expressions, changing machine state, and sending
  messages or spawning work. A transition is the only behavior.
- **Machine state**: the state the machine is in, plus the values of the
  fields in scope in that state.
- **Goto**: a component statement (`goto Name`) that enters another declared
  state of this instance. It is a terminal: at most one per handler, last
  if present, exclusive with `complete`.
- **Complete**: finishing a component (`complete V`). The payload is sent
  up (except at the root). Complete is a terminal: at most one per
  handler, last if present, exclusive with `goto`. It is not a machine
  state. The instance stays in the state that ran `complete` and MUST NOT
  run another transition.

## Dispatch

- **Actor**: a unit of concurrent execution with a mailbox. Every component
  instance is an actor. An in-flight transition MAY be an actor.
- **Mailbox**: the ordered queue of messages an actor has not yet taken.
- **Dispatcher**: the runtime that routes messages, schedules ready actors, and
  is the parallelization mechanism. It is not a declaration in the program.
- **Uffda runtime**: the `uffda-runtime` crate: languages, patterns,
  expressions, values. It does not schedule Kith actors.
- **Kith runtime**: the interpreter in the `kith` binary that owns instances
  and turns, and calls the Uffda runtime to match and evaluate.
- **Ready**: an actor that has at least one message in its mailbox, or a
  transition actor whose work can proceed.

## Host

- **Print**: the host function `(print V…)`, the same as
  `(writeLine stdout V…)`. It is not a statement and MUST NOT complete the
  instance. It is not the `Stderr` component.
- **Frozen argv**: the program arguments captured at start, after `kith run`
  flags and the program path. Later reads see that copy.
- **Frozen env**: the process environment captured at start. Later reads see
  that copy and MUST NOT re-read the operating system.
- **Timer component**: the `kith:time` child `Timer(interval: Milliseconds)`.
  It arms a dispatcher timer and sends `@Tick` up. It is not the dispatcher
  timer, and it is not the `Clock` component.
- **Random component**: the `kith:random` child `Random(seed: n)`. Draws come
  from that seed. It is not `Crypto` and not `(rand Lo Hi)`.
- **Store**: the `kith:store` child. One instance keeps its own current
  documents. Snapshot stores those documents, not a log of saves.
