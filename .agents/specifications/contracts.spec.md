# Contracts

This chapter defines contracts, the claim that a component fulfills one, how
the runtime checks that claim, and the built-in mock. Components, ports, and
handlers are defined in [components](./components.spec.md). Filling a port is
defined in [scenes](./scenes.spec.md). Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Contract**: a named message protocol. It lists the inbound messages a
  participant accepts and the outbound messages it may send. It has no state
  machine, no fields, and no ports.
- **Inbound pattern**: a Uffda pattern. A message that matches it is one of
  the contract's inbound messages.
- **Outbound pattern**: a Uffda pattern. A message that matches it is one of
  the contract's outbound messages.
- **Fulfillment claim**: the contracts a component declaration names. Zero is
  a valid claim. The claim is not proof that the component's handlers cover
  those contracts.
- **Expectation**: one step in a mock's script. It is a Uffda pattern whose
  projection is an array of replies. Each reply is one message, written as
  an array a Then pattern matches. An empty projection sends nothing. Names
  the pattern binds are in scope for the projection. A step is consumed when
  a message matches it.
- **Record**: the ordered list of inbound messages a mock has accepted.
  The inspection message is not part of the list.

## Axioms

- A contract is not a component. A component that claims a contract does not
  become a kind of that contract, and it does not inherit a machine.
- Matching a message against a contract uses Uffda's matcher. A contract does
  not add a second one.
- Naming a contract in a claim does not add a handler.
- A reply is a `send up`. Any other send is not a contract reply.

## Constraints

### Declaring a contract

- A contract MUST be declared with `contract` and a name, and MUST list its
  inbound and outbound patterns:

```kith
export contract Ping {
  in @Ping { host: string };
  out @Pong { host: string, rtt: number };
  out @Unreachable { host: string };
  out @Done { host: string };
}
```

- `in` introduces an inbound pattern. `out` introduces an outbound pattern.
  A contract MAY list more than one of either.
- A contract MUST have at least one pattern. An empty contract MUST fail
  check.
- A contract MUST NOT declare a field, a port, a state, or a state name.
- A parent MUST NOT read a child's machine state, fields, or mailbox. The
  parent acts by sending messages and learns by the messages that come
  back, as [components](./components.spec.md#identity-and-lifetime) already
  requires of a release. A fact the parent must know is an outbound message
  the child sends when it becomes true.
- Two components that claim one contract MAY use different states. The
  mock's single `else` state and another component's machine can both
  claim `Ping`.
- A contract's name MUST be unique among the contracts and components in
  its module.

### Claiming a contract

- A component claims the contracts it fulfills on its declaration. Omitting
  the claim means it fulfills none.

```kith
export component NetPing fulfills Ping {
  start {
    on @Ping { host: string } {
      send up @Pong { host: host, rtt: 1 };
    }
  }
}
```

- Several contracts are written as a comma-separated list
  (`fulfills Ping, Probe`). Each name MUST resolve to a contract. An unknown
  name MUST fail check.
- Check MUST NOT treat the claim as proof that the component fulfills the
  contract. In particular, check MUST NOT require every inbound pattern to
  have a handler, MUST NOT require every outbound pattern to be produced,
  and MUST NOT accept the claim as a substitute for either of those.
- A component that claims `Ping` and has no handler for `@Ping` MUST still
  parse and check. Coverage is not what the claim means.

### Runtime verification

- The runtime MUST be able to test one message against one contract's
  inbound patterns and against its outbound patterns.
- A component that claims no contract is not checked by this chapter. Its
  sends follow [components](./components.spec.md#routing).
- When a component that claims one or more contracts `send up`s a reply,
  that reply MUST match an outbound pattern of at least one claimed
  contract. A reply that matches none MUST fail that send, with a
  diagnostic naming the component and the contracts it claims. The failure
  happens when the reply is sent, not because the component was declared.
- An inbound message that matches no inbound pattern of the claimed
  contracts MUST still be delivered. The runtime MUST NOT reject it for
  being outside the contract. A component MAY handle messages the contract
  does not name, including by `else`. Inbound is open. `@Record` is one
  such message, and it is not a special exemption.
- The runtime MUST NOT, at check or at startup, walk the contract and
  require a handler for each inbound pattern.
- Check MUST NOT reject an expectation because its projection might fail
  the outbound patterns. A projection that sends `@Nope` checks. The
  failure is the `send up`, under the rule above.

### Dynamic handling

- A component MUST be able to handle a message without an `on` clause
  written for that message's shape. `else` is that handler, as
  [components](./components.spec.md#declaration) defines it, and it is a
  successful match. A `send to` fails only when no handler matches,
  including `else`.
- A handler MUST be able to match the received message against pattern
  values chosen for that instance, in order, and use the first matching
  pattern's projection as a value. Those pattern values are Uffda patterns.
  The matcher is the same matcher an `on` clause uses.
- Patterns written as `on` clauses remain the usual way a component handles
  a message. Pattern values are how an instance handles a message whose
  shape was not fixed in the component declaration.

### Ports

- A port's declared kind MAY be a component or a contract.
- When the kind is a component, the scene MUST fill it with that component,
  as [scenes](./scenes.spec.md#constraints) requires.
- When the kind is a contract, the scene MUST fill it with a component that
  claims that contract. Check verifies the claim. Check MUST NOT require
  the component's handlers, or a mock's expectations, to cover the
  contract.

## Mechanism

### The mock

`Mock` is the built-in component imported from `kith:mock`. It is a
component. It is not a declaration form. Construction sets its fields.
Parentheses stay field setters.

- `contract` is the one contract this instance claims. A mock MUST claim
  exactly one contract. A component that claims `Ping` and `Probe` is two
  mocks, one for each. Check MUST fail a `Mock` construction that omits
  `contract` or names something that is not a contract.
- `expects` is an ordered script of expectations. The setter's value is
  that list of patterns. This field is the one construction argument whose
  value is patterns rather than a general expression. No other field grows
  that exception, and `on`, `else`, and `reply` MUST NOT appear inside the
  parentheses.
- A projection MUST be an expression. `@Pong { host: host, rtt: 1 }` is two
  message values beside each other, which `send up` accepts and a pattern
  projection does not. The expression for that one message is the array
  `[@Pong, { host: host, rtt: 1 }]`. A Then pattern matches that array.
  The projection of a step is an array of those messages.

```kith
import "kith:mock" Mock;

export scene Test {
  Box() {
    ping = Mock(
      contract: Ping,
      expects: [
        @Ping { host: string } -> [],
        @Ping { host: string } -> [
          [@Pong, { host: host, rtt: 1 }],
          [@Done, { host: host }]
        ],
        @Ping { host: string } -> [ [@Pong, { host: host, rtt: 2 }] ]
      ]
    );
  }
}
```

`Box` declares `ping: Ping`. `Mock` claims `Ping` because `contract` is
`Ping`. `host` in a projection is the `host` that pattern bound. The first
`@Ping` sends nothing. The second sends `@Pong` and then `@Done`. The
third sends `@Pong` with `rtt` 2.

- The mock's machine is one start state whose handler is `else`. Every
  inbound message is handled. An unmatched `send to` does not occur.
- For every inbound message other than `@Record`, the mock MUST append
  that message to the record, then match it against the first expectation
  that has not been consumed.
- If that expectation matches, the mock MUST consume it and `send up` each
  message in the projection, in order. Each of those sends is checked by
  [runtime verification](#runtime-verification). An empty projection
  consumes the step and sends nothing.
- A step is consumed once. It MUST NOT be offered to a later message.
  The same reply on two arrivals is two steps.
- If that expectation does not match, or every expectation has been
  consumed, the mock MUST NOT fail the send, MUST NOT consume a step, and
  MUST NOT `send up`. The turn ends. The message remains in the record.
  The mock MUST NOT invent a reply. A finished script does not start again.
- `@Record` MUST NOT be appended. The mock MUST `send up`
  `@Record { messages: record }`, where `record` is the messages accepted
  so far, in arrival order. That reply is the mock's inspection. It MUST
  NOT be required to match an outbound pattern of the claimed contract.
- A parent asserts the record by sending `@Record` and matching the reply.
  There is no assertion statement. The record is the mock's state.

```kith
on up @Record { messages: [ @Ping { host: "example.com" } ] } {
  complete;
}
```

## Why this design

- **A contract has no states.** The parent cannot see a child's machine.
  The messages are the only shared surface. Naming `Waiting` in `Ping`
  would force `NetPing` and `Mock` to be the same machine, which is the
  inheritance Kith does not have. When the parent must hear that the child
  is waiting, the child `send up`s that fact.
- **A claim is not coverage.** The mock's expectations exist on the
  instance, after construction. Check never sees them as `on` clauses.
  Treating `fulfills Ping` as proof that every `@Ping` is handled would
  reject that mock, and would also reject a component whose `else` matches
  patterns it holds. The runtime checks the reply that was actually sent.
- **Expectations are patterns.** A pattern projection (`pattern ->
  expression`) already binds names and computes a value. Putting `on`
  and `else` inside `()` would be a second handler language in the field
  setter list. `()` sets `contract` and `expects`. The right-hand side is
  one expression, so a reply is an array, and several replies are an array
  of those arrays. Trying every expectation on every message would make
  the first `@Ping` win forever, so `rtt` could not be 1 and then 2. A
  step is consumed so the next message sees the next projection, including
  an empty one.
- **Silence is a projection.** An empty array is the step that accepts the
  message and sends nothing. When the current step does not match, or the
  script is finished, the mock also sends nothing and does not fail.
  Inventing `@Pong` would report a result nobody wrote.
- **Inbound stays open.** `@Record` is not an inbound `Ping`. A component
  may also accept a message the contract does not name and still claim the
  contract. Closing the inbound side would make both illegal. The check
  that does happen is on the way out.
- **Inspection is a message.** A parent cannot read a child's fields. The
  record is answered by `@Record`. That reply is not an outbound message of
  the claimed contract, and the inbound side is open, so neither check
  rejects it.
