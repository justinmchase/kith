# Reflection

This chapter defines host reflection: reading a prepared program and a
running instance tree, including declaration metadata and the Uffda
expression and pattern trees those declarations hold. Component machines
are defined in [components](./components.spec.md). Decorator metadata is
defined in [decorators](./decorators.spec.md). Isolation is defined in
[dispatch](./dispatch.spec.md#isolation). Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be
interpreted as described in RFC 2119 and RFC 8174 when, and only when,
they appear in all capitals.

## Definitions

- **Reflection**: a host observation of a prepared `Program` or of a live
  instance. It returns declaration shape, metadata, live machine state,
  and the child tree. It is not a message and not a handler statement.
- **Kind reflection**: the prepared declaration of one component: name,
  claims, fields, ports, states, handlers, attributes, and metadata, down
  to each pattern and expression AST.
- **Instance reflection**: one live instance: host handle, kind, current
  state, in-scope fields and their values, ports and the child that fills
  each, decorator metadata of that kind, completion, and direct children.
- **Child tree**: the has-a collection under an instance, port children
  and unnamed children together, nested to the leaves.
- **Host handle**: the `ActorId` the host already uses to address an
  instance. It is not a program-visible identity.

## Axioms

- Reflection observes. It MUST NOT send, assign, `goto`, `complete`,
  construct, or release.
- A handler MUST NOT read another instance's machine state. Reflection is
  a host capability, not a turn input.
- The only communication that causes behavior remains a message.
- Kith reflection is general-purpose. It MUST NOT define Coleslaw domain
  terms, and it MUST NOT add a Coleslaw runtime reflection surface.

## Constraints

### Host only

- `kith-runtime` MUST expose reflection of a prepared program and of a
  running `World`.
- A Kith handler MUST NOT gain a reflection callable, a `kith:reflect`
  import, or a statement that reads another instance.
- A higher language MAY forbid its own source from using reflection. That
  language MAY still consume this host API, including to inspect services
  written in Kith.
- Reflection MUST NOT mint or reveal a program-visible identity. The host
  handle MAY appear in an instance reflection because the host already
  addresses instances that way.

### Declarations

- After decorator metadata is applied
  ([decorators](./decorators.spec.md#invocation-and-metadata)), kind
  reflection MUST report the component name, `fulfills`, fields, ports,
  states, attributes, and metadata.
- A field MUST report its name, pattern AST, init expression AST, and
  `in` rules when present. Omitted pattern, init, or rules stay omitted.
- A port MUST report its name and declared kind.
- A state MUST report its name, whether it is the start, whether it is
  named, and its handlers in declaration order.
- A handler MUST report its route list, pattern AST, optional item
  pattern, and body statements. Each statement MUST keep the syntax-tree
  shape in [components](./components.spec.md#syntax-tree), including
  Uffda expression and pattern subtrees (`assign` expressions, `send`
  messages, `expr` expressions, `construct` keys, `release` filters).
- Contract reflection MUST report name, phases, attributes, and metadata,
  including each phase transition's pattern AST.
- Scene reflection MUST report name, parameters, root instance tree,
  attributes, and metadata.
- Decorator reflection MUST report name, parameter pattern, and body
  expression AST.
- Program reflection MUST list those declarations. It MUST NOT require
  the host to walk private interpreter tables.

### Live instances

- Instance reflection MUST report the host handle, kind, parent handle
  (none at the root), current state name, completed flag, completion
  payload when the instance has completed, and the kind's decorator
  metadata.
- Fields MUST be the fields in scope in the current state, each with its
  current value. A field that is out of scope MUST be absent.
- Ports MUST list each declared port, the declared kind, and the host
  handle of the child that fills it when one does.
- Direct children MUST include port children and unnamed children. Each
  child MUST report its host handle, kind, port name or none, and the
  key the parent holds.
- The child tree MUST nest those children to the leaves.
- An unknown or destroyed handle MUST reflect as absent.
- A host driver instance MUST reflect the same live shape: kind, state,
  fields it holds, and children.

### Observation

- Calling reflection MUST NOT change fields, machine state, mailboxes,
  prints, or completion.
- Reflecting twice with no intervening turn MUST return the same
  observation.
- Reflection MUST NOT run a transition and MUST NOT offer init.

## Mechanism

The host prepares the program, then reflects declarations. After
`World::start` (or an equivalent start), the host reflects a live
instance or the tree from the root.

```text
source / .kith.ast  -->  Program  --prepare-->  metadata filled
                                              |
                                              +--> kind / contract / scene / decorator reflection
World::start                                  |
                                              +--> instance reflection, child tree
```

Ping's root, after start and before any message, reflects kind `Ping`,
state `Start` or the named start the declaration used, field `heard` at
its initial value, port `child` filled by the `Child` instance, and that
child in the child tree. Kind reflection of `Ping` includes the `heard`
init expression and the `@Ping` handler body that `send to child`s.

## Why this design

- **Host observation, not a turn input.** If a handler could read another
  instance, isolation and checkability would fail: the turn would depend
  on hidden state. The host already sits outside the machine.
- **Declarations down to the expression.** A higher language that embeds
  Kith needs the same AST the interpreter runs, including Uffda
  expression nodes. A summary of names would not be enough to rebuild or
  inspect a service.
- **Live tree, not a second graph.** Ports and unnamed children are
  already one collection. Reflection reports that collection rather than
  inventing a query language.
- **No Coleslaw surface.** Coleslaw can keep its own source free of
  reflection and still inspect Kith services through this API.

## Open questions

- **Program-facing reflection.** Whether a later chapter adds a handler
  or import that reflects only `this` instance stays open. This chapter
  does not add one.
- **Mailbox contents.** Whether reflection reports undelivered messages
  stays open. Isolation already forbids a turn from reading a mailbox.
