# Reflection

This chapter defines expression-level reflection: a handler reads one live
instance, and separate one-hop callables walk the has-a tree. Host
observation of a prepared program and a live `World` MAY remain as tooling.
That tooling MUST NOT replace the expression API and MUST NOT restore a
rule that a handler cannot read another instance. Components, handler
scope, and instance values are in [components](./components.spec.md).
Isolation is in [dispatch](./dispatch.spec.md#isolation). Host callables
are in [runtime](./runtime.spec.md#host-callables). Terms are defined in
the [glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Instance value**: the opaque hold a field, `send to`, or handler binding
  already uses for one running instance. It is not a program-visible
  identity. A program MUST NOT read a runtime-minted identity from that
  hold, including a `seal` or any other runtime token.
- **Reflection snapshot**: the object `(reflect I)` returns for one instance.
  It is not a nested tree and not a World persistence snapshot.
- **Handler instance binding**: `this`, `parent`, or a port name, bound in
  every handler of a component instance.
- **One-hop navigation**: `(parent I)`, `(child I name)`, or `(children I)`.
  Each call returns instance values, `null`, or an array of instance values.
  It does not return a snapshot.
- **Host observation**: a host reading of a prepared `Program` or of a live
  instance through `World`. It is tooling. It is not a handler statement.
- **Host handle**: the `ActorId` the host already uses to address an
  instance. It is not a program-visible identity.

## Axioms

- `(reflect I)` reads one instance. It does not send, assign, `goto`,
  `complete`, construct, or release.
- Navigation returns one hop. It does not recurse and does not follow field
  holds.
- Neither API returns a nested tree.
- Messages remain the only communication that causes behavior. Reflection
  and navigation do not send.
- A field hold is not a child. Field holds MAY cycle. The has-a tree MUST
  NOT cycle.
- Host observation observes. It MUST NOT send, assign, `goto`, `complete`,
  construct, or release.

## Constraints

### Host callables

- `(reflect I)`, `(parent I)`, `(child I name)`, and `(children I)` MUST be
  global host callables, the same class as `(id)`. They MUST NOT be Uffda
  globals. They MUST NOT be imports. There MUST NOT be a `kith:reflect`
  module. There MUST NOT be a `reflect` keyword or a `reflect child`
  statement form.
- `I` MUST be an instance value. `(reflect 1)` MUST fail. `(reflect null)`
  MUST fail. The same instance-value rule applies to `(parent I)`,
  `(child I name)`, and `(children I)`.
- `(reflect I)` MUST NOT mint or return a program-visible identity.
- An instance hold MUST NOT expose a readable runtime id or any other
  runtime-minted identity. Completing `this` MUST NOT include that
  identity. `this.id` MUST NOT be that id. `this.seal` MUST be
  unreadable. A program MUST NOT read that identity through any
  expression or host callable, including `byte_length`, `byte_at`,
  `bytes_slice`, and other byte operations. Host I/O MUST NOT write a
  hold as bytes or text, and MUST NOT rehydrate a byte copy of a hold
  as an instance value.

### Handler bindings

- Every handler of a component instance MUST bind `this`, `parent`, and
  each declared port name. That includes `on init`, `on down`, `on up`,
  `on self`, unqualified `on`, and `else`. The bindings MUST NOT be limited
  to port handlers.
- `this` MUST be this instance. `parent` MUST be the parent instance, or
  `null` at the root. Each port name MUST be the child instance that fills
  that port.
- A child filling a port, an unnamed child, and a root MUST all see
  `parent`. Parent is a property of the instance, not of the route that
  delivered the message.
- A field or port MUST NOT be named `this` or `parent`. Port names stay
  distinct from field names.
- These bindings MUST exist only in handler scope. Field init and decorator
  bodies MUST NOT gain them. Decorator `this` stays the decorated
  declaration, as [decorators](./decorators.spec.md#invocation-and-metadata)
  defines.
- Handler `parent` MUST be the same instance as `(parent this)`. Port name
  `child` MUST be the same instance as `(child this "child")`.

### Snapshot

`(reflect I)` MUST return one instance with this shape:

```text
{
  kind: string,
  state: string,
  states: [string],
  completed: boolean,
  metadata: { [decoratorName: string]: value },
  fields: { [fieldName: string]: value },
  fulfills: [string],
  port: string | null,
  ports: [{ name: string, component: string }]
}
```

- `kind` MUST be the component name.
- `state` MUST be the current machine state name. Unnamed `start { }` is
  `"Start"`.
- `states` MUST be every declared state name of that kind, in declaration
  order. Unnamed `start { }` is `"Start"`. This list MUST NOT change when
  the machine `goto`s.
- `completed` MUST be whether that instance has completed.
- `metadata` MUST be the kind's decorator metadata after check. A missing
  decorator MUST be an absent key. Presence with a `null` return MUST be a
  present key whose value is `null`.
- `fields` MUST be the in-scope fields of that instance and their current
  values. A state-scoped field that is out of scope MUST be absent. A field
  that holds an instance MUST store that instance value. The snapshot MUST
  NOT replace that hold with a nested `(reflect …)` result.
- `fulfills` MUST be the claimed contract names.
- `port` MUST be the port name this instance fills on its parent, or `null`
  for the root, an unnamed child, or an instance held only in a field.
- `ports` MUST be the ports this instance declares, in declaration order.
  Each entry MUST be the port name and the declared component kind. It MUST
  NOT be the child that fills the port, and MUST NOT be a nested snapshot.
  An instance with no declared ports MUST have `ports: []`.
- The snapshot MUST NOT include a host handle, mailbox contents, handler
  AST, `parent`, `children`, or a nested child snapshot.
- Existing member access MUST read the snapshot. Uffda `at` MUST read one
  list entry.

### Navigation

- `(parent I)` MUST return the parent instance of `I`, or `null` at the
  root.
- `(child I name)` MUST return the child of `I` that fills port `name`.
  `name` MUST be a string. `(child I name)` MUST fail when `name` is not a
  port of `I`.
- `(children I)` MUST return an array of the direct children of `I`, port
  children and unnamed children together, in declaration order.
  `(children I)` on a leaf MUST be `[]`.
- Each returned instance value MAY be passed to `(reflect …)` or to another
  navigation call.
- A handler MAY navigate from `this`, `parent`, a port child, an instance a
  field holds, or an instance a previous navigation call returned. It MUST
  NOT invent an instance from a host handle.
- Navigation MUST NOT return a nested snapshot and MUST NOT return a nested
  tree.

### Cycles

- `(reflect I)` MUST read one instance. Field values that are instances
  MUST stay instance values. It MUST NOT recurse into those instances.
- `(parent I)`, `(child I name)`, and `(children I)` MUST return one hop.
  They MUST NOT recurse, MUST NOT expand children of children, and MUST NOT
  follow field holds.
- A program that keeps calling `(parent …)` up the has-a tree MUST reach
  the root and then `null`. A program that follows field-held instances MAY
  loop. That loop is the program's. The runtime MUST NOT detect it by
  expanding a graph, and MUST NOT hang inside one `(reflect …)` or one
  navigation call.

### Isolation

- A turn MAY read a snapshot of `this`, `parent`, a port child, an instance
  this instance holds in a field, or an instance a navigation call returned
  from those.
- A turn MUST NOT write another instance.
- A turn MUST NOT reflect an arbitrary instance it cannot name through
  those bindings and one-hop navigation.
- A handler MUST NOT invent an instance from a host handle or a runtime
  identity. A reconstructed object MUST fail, including `{ kind, id }`
  and `{ kind, seal }`, even when that identity matches a nameable
  instance. A hardcoded seal MUST fail. A byte copy or rebuilt bytes of
  a hold MUST fail. A byte copy read back from a file, socket, or other
  host MUST fail. Only a genuine instance value from `this`, `parent`,
  a port binding, a field hold, or a navigation result MAY be reflected
  or navigated.
- An unnamed child is not nameable until `(children I)` returns it. A
  parent MUST NOT reflect an unnamed child by forging its id, and MUST
  NOT reflect it before navigation returns that instance.
- `(reflect I)`, `(parent I)`, `(child I name)`, and
  `(children I)` MUST fail when `I` is not an instance this turn can name
  through those bindings and one-hop navigation.
- Reflection and navigation MUST NOT send.

### Caching

- `(reflect I)` MUST copy one instance: kind, current state, declared
  states, declared ports, metadata, and in-scope fields. Cost MUST be the
  size of that instance's fields, metadata, and declaration lists, not the
  size of the tree.
- `(children I)` MUST copy one array of direct-child instance values. Cost
  MUST be the number of direct children, not the number of descendants.
- `(parent I)` and `(child I name)` MUST be one lookup.
- Nothing live MUST be cached across turns. Two `(reflect I)` calls in one
  handler MUST each read the instance at the moment of the call.
- Metadata, `kind`, `states`, `ports`, and `fulfills` are filled at check
  and do not change at run time. The runtime MAY reuse those kind objects.
  That reuse is not a live-instance cache. `(reflect I)` MUST still read
  current `state`, `completed`, `fields`, and `port` on each call.
- There MUST NOT be a tree cache or a snapshot cache on `World`.

### Runtime metadata

- Any change to runtime metadata MUST say how reflection exposes it, or why
  it is excluded. Decorator metadata, declared ports, declared states, and
  later additions all fall under this rule. Silent omission is not an
  exclusion. The same change MUST name the snapshot field, the navigation
  hop, or the exclusion.

### Host observation

- `kith-runtime` MAY expose host observation of a prepared program and of a
  running `World`: `reflect_program`, `reflect_kind`, `reflect_instance`,
  and `reflect_tree`.
- Host observation MUST NOT be a handler callable, a `kith:reflect`
  import, or a statement. The language surface is `(reflect I)`,
  `(parent I)`, `(child I name)`, `(children I)`, and the handler
  bindings.
- A handler MAY read another instance through those callables and
  bindings, as [Isolation](#isolation) defines. Host observation MUST NOT
  forbid that read.
- Host observation MUST NOT mint or reveal a program-visible identity to a
  handler. The host handle MAY appear in a host instance observation
  because the host already addresses instances that way.

### Declarations

- Kind observation MUST report the component name, `fulfills`, fields,
  ports, states, attributes, metadata, and the Uffda expression and
  pattern AST those declarations hold.
- Program observation MUST list those declarations.

### Live instances

- Host instance observation MAY report the host handle, parent handle,
  live fields, ports, and direct children. Direct children MUST include
  port children and unnamed children. The nested child tree MAY appear in
  `reflect_tree`. That tree is host tooling. It MUST NOT be the
  `(reflect I)` snapshot.
- An unknown or destroyed handle MUST observe as absent.

### Observation

- Calling host observation MUST NOT change fields, machine state,
  mailboxes, prints, or completion. Observing twice with no intervening
  turn MUST return the same observation.

## Mechanism

A handler writes `(reflect child)` the same way it writes `(id)`. Existing
Uffda member access reads the snapshot:

```kith
(reflect child).kind
(reflect child).metadata.Tag
(reflect child).port
(reflect parent).metadata.Logged.kind
(at (reflect parent).ports 0).name
(at (reflect child).states 0)
```

`Ping` already owns `Child` by port `child`. In every handler of `Ping`,
`child` is that instance.

```kith
decorator Tag<name: string> = { kind: "tag", name: name };

[Tag "worker"]
component Child {
  start {
    on down @Ping n:number {
      send up @Pong n;
    }
  }
}

component Ping {
  field heard: number = 0;
  field childKind: string = "";
  field childTag: string = "";
  field childPort: string = "";
  field childState: string = "";
  child: Child;

  start {
    on down @Ping n:number {
      childKind -> (reflect child).kind;
      childTag -> (reflect child).metadata.Tag.name;
      childPort -> (reflect child).port;
      childState -> (at (reflect child).states 0);
      send to child @Ping n;
    }
    on up @Pong n:number {
      heard -> n;
      complete { childKind, childTag, childPort, childState, heard };
    }
  }
}

export scene Main {
  Ping() {
    child = Child();
  }
}
```

After `@Ping` `7`, the completion payload MUST be
`{ childKind: "Child", childTag: "worker", childPort: "child", childState: "Start", heard: 7 }`.
`Child` declares no ports, so `(reflect child).ports` is `[]`. Reflection
does not replace the message protocol. The same child is named by
`(reflect (child this "child")).kind`.

`parent` is implicit in every handler of `Child`, including `on down`,
`on up`, `on self`, `on init`, and `else`. At the root, `parent` is `null`,
so `(reflect parent)` fails. `(parent this)` at the root is `null`.

A field that stores an instance is already an expression value.
`(reflect one)` uses that value. The hold is still not a child. If `one`
holds an instance whose field holds the holder, `(reflect one)` still
returns only that one instance.

An unnamed child has no port name. `(child this "…")` cannot name it.
`(children this)` includes it with the port children. Until that call
returns the unnamed child, the parent MUST NOT reflect it.

## Why this design

- **Same class as `(id)`.** A keyword or a `kith:reflect` import would make
  reflection a second language surface. Host callables already compute
  same-turn values.
- **One instance, not a tree.** A nested snapshot grows with the tree, and
  field holds can cycle. One-hop navigation keeps each call bounded.
- **Bindings for this instance, callables for a neighbor.** `parent` and a
  port name are the short form. `(parent child)` and `(child child "leaf")`
  walk from a neighbor.
- **Live reads, no cache.** Fields, state, and completion change when that
  instance runs. A cached live snapshot would hide that change or serve a
  stale one.
- **Narrow isolation change.** Today's rule forbids reading another actor's
  machine state. Reflection needs that read. Writes stay forbidden, and
  messages stay the only communication that causes behavior.

## Open questions

- **Unnamed-child indexing.** Taking an array element of `(children I)` uses
  Uffda `at` when that global is available. The required examples are the
  port child and the parent.
- **Host tree and field holds.** Host `reflect_tree` nests the has-a
  collection. A later change MAY make that dump refuse to recurse into a
  field-hold cycle. Expression `(reflect I)` already keeps field holds
  opaque.
