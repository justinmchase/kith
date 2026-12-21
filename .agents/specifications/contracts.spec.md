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

- **Contract**: a named message protocol written as a small state machine.
  It has phases. In each phase it lists the inbound messages a participant
  accepts and the outbound messages it may send, and the phase each one moves
  to. It has no fields and no ports.
- **Phase**: a named state of a contract. One phase is the start.
- **Transition**: one line of a phase. `in` names a message the participant
  accepts. `out` names a message it may `send up`. Each is a Uffda pattern
  and a target phase.
- **Fulfillment claim**: the one contract a component declaration names.
  Zero is a valid claim. A component that claims a contract implements its
  machine.
- **Expectation**: one step in a mock's script. It is a Uffda pattern whose
  projection is an array of replies. Each reply is one message, written as
  an array a Then pattern matches. An empty projection sends nothing. Names
  the pattern binds are in scope for the projection. A step is consumed when
  a message matches it.
- **Record**: the ordered list of inbound messages a mock has accepted.
  The inspection message is not part of the list.

## Axioms

- A contract is not a component, and a component that claims one does not
  inherit anything from it. It implements the contract's states by writing
  states of the same names.
- A claimant's machine state is the contract's phase. Between turns they are
  the same name.
- Matching a message against a contract uses Uffda's matcher. A contract does
  not add a second one.
- Naming a contract in a claim does not add a handler.
- A reply is a `send up`. Any other send is not a contract reply.
- Verification belongs to the kind of component. A declared component
  enforces its contract. `Mock` records and does not.

## Constraints

### Declaring a contract

- A contract MUST be declared with `contract` and a name, one `start` phase,
  and any number of `state` phases. Each phase lists its transitions.

```kith
export contract Ping {
  start Idle {
    in @Ping host: string -> Working;
  }

  state Working {
    out @Pong host: string rtt: number -> Reported;
    out @Unreachable host: string -> Idle;
  }

  state Reported {
    out @Done host: string -> Idle;
  }
}
```

- `in pattern -> Phase;` is a message accepted in that phase. `out pattern ->
  Phase;` is a message that may be sent up in that phase. The arrow names the
  phase the protocol is in afterward. A phase MAY list more than one of
  either.
- A contract MUST have exactly one `start`. Phase names MUST be unique. Each
  target MUST name a phase of the same contract. A contract with no
  transition MUST fail check.
- A contract MUST NOT declare a field or a port.
- Within a phase, the first transition of the right kind whose pattern
  matches the message is the one taken.
- A parent MUST NOT write a child's machine state, fields, or mailbox. It
  learns the child's contract phase from the contract and from the messages
  it has sent and received. A fact the parent must know for that protocol
  is an outbound message the child sends when it becomes true, as
  [components](./components.spec.md#identity-and-lifetime) already requires of
  a release. A parent MAY read a reflection snapshot of a child it can
  name, as [reflection](./reflection.spec.md#isolation) defines. That read
  does not replace the contract messages.
- A contract's name MUST be unique among the contracts and components in
  its module.

### Claiming a contract

- A component claims the contract it fulfills on its declaration. Omitting
  the claim means it fulfills none. A component MUST claim at most one
  contract.

```kith
export component NetPing fulfills Ping {
  start Idle {
    on down @Ping host:string {
      send self @Probe host;
      goto Working;
    }
  }

  state Working {
    on self @Probe "down" {
      send up @Unreachable "down";
      goto Idle;
    }
    on self @Probe host:string {
      send up @Pong host 1;
      send self @Finish host;
      goto Reported;
    }
  }

  state Reported {
    on self @Finish host:string {
      send up @Done host;
      goto Idle;
    }
  }
}
```

- The name MUST resolve to a contract. An unknown name MUST fail check.
- Check MUST fail a claimant that does not implement the machine:
  - Its start state MUST have the name of the contract's start.
  - It MUST have a state for every phase, by name, and MUST NOT have a state
    the contract does not name.
  - For every transition that moves a phase to a different phase, a handler
    of the state with that name MUST contain `goto` that target. A claimant
    that never leaves `Idle` for `Working` is not `Ping`.
- Check MUST NOT decide whether a handler's pattern or sends are the
  contract's messages. That is a runtime check.

### Runtime verification

- The runtime MUST be able to test one message against the `in` patterns,
  or the `out` patterns, of one phase of one contract.
- A component that claims no contract is not checked by this chapter. Its
  sends follow [components](./components.spec.md#routing).
- A claimant's turn begins in the phase named by its machine state.
- A message that reaches the claimant from its parent, by `send to` or
  `send down`, and matches an `in` of that phase, moves the protocol to the
  target before the handler runs. The same message that matches no `in` is
  still delivered, and the protocol does not move. Inbound is open. A
  component MAY handle messages the contract does not name, including by
  `else`. Such a message MUST NOT move the machine.
- Every `send up` the handler makes MUST match an `out` of the protocol's
  current phase and moves it to the target. A reply that matches none MUST
  fail that turn, with a diagnostic naming the component, the contract, and
  the phase. A message that is legal in another phase is still a failure
  here. The failure happens when the reply is sent, not because the
  component was declared.
- A message sent by `send self`, by `send to` a port, or by `send down` is not
  a contract message. A handler that runs because of one is still a turn, and
  its `send up` is checked the same way.
- When a turn ends without completing, the machine's state MUST be the
  protocol's phase. If they differ, the turn MUST fail with a diagnostic
  naming the component, the state, the contract, and the phase. A failed turn
  commits nothing, as [components](./components.spec.md#behavior) already
  requires of a failed transition.
- The runtime MUST NOT, at check or at startup, walk the contract's patterns
  and require a handler for each. Handlers are verified by the messages they
  send.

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
  claims that contract, or a mock for that contract. Check verifies the
  claim, including the machine it implies for a declared component. A mock
  has no machine, and check MUST NOT require one.

## Mechanism

### The mock

`Mock` is the built-in component imported from `kith:mock`. It is a
component. It is not a declaration form. Construction sets its fields.
Parentheses stay field setters.

A mock fulfills its contract without implementing it. Its kind records the
messages it is sent and does not enforce the protocol. It has no phases,
and check MUST NOT require it to have the states the contract names.

- `contract` is the one contract this instance claims. A mock MUST claim
  exactly one contract. A component that must stand in for two contracts is
  two mocks, one for each. Check MUST fail a `Mock` construction that omits
  `contract` or names something that is not a contract.
- `expects` is an ordered script of expectations. The setter's value is
  that list of patterns. This field is the one construction argument whose
  value is patterns rather than a general expression. No other field grows
  that exception, and `on`, `else`, and `reply` MUST NOT appear inside the
  parentheses.
- A projection MUST be an expression. `@Pong host 1` is three message
  values beside each other, which `send up` accepts and a pattern
  projection does not. The expression for that one message is the array
  `[@Pong, host, 1]`. A Then pattern matches that array. The projection of
  a step is an array of those messages.

```kith
import "kith:mock" Mock;

export scene Test {
  Box() {
    ping = Mock(
      contract: Ping,
      expects: [
        @Ping host: string -> [],
        @Ping host: string -> [
          [@Pong, host, 1],
          [@Done, host]
        ],
        @Ping host: string -> [ [@Pong, host, 2] ]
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
  message in the projection, in order. Those sends are not checked against
  the claimed contract, so a script MAY send a message the contract does not
  allow in that phase. An empty projection consumes the step and sends
  nothing.
- A step is consumed once. It MUST NOT be offered to a later message.
  The same reply on two arrivals is two steps.
- If that expectation does not match, or every expectation has been
  consumed, the mock MUST NOT fail the send, MUST NOT consume a step, and
  MUST NOT `send up`. The turn ends. The message remains in the record.
  The mock MUST NOT invent a reply. A finished script does not start again.
- `@Record` MUST NOT be appended. The mock MUST `send up`
  `@Record { messages: record }`, where `record` is the messages accepted
  so far, in arrival order. That reply is the mock's inspection.
- A parent asserts the record by sending `@Record` and matching the reply.
  There is no assertion statement. The record is the mock's state.

```kith
on up @Record { messages: [ @Ping "example.com" ] } {
  complete;
}
```

## Syntax tree

The grammar MUST project contract source to this tagged data shape, beside
the component shapes in [components](./components.spec.md#syntax-tree). The
interpreter MUST accept the same shape constructed without parsing.

- `{ kind: "contract", name: string, phases: [Phase], attributes: [Attribute], metadata: object }`
- `{ kind: "phase", name: string, start: boolean, transitions: [Transition] }`
- `{ kind: "in" | "out", pattern: Pattern, target: string }`

A program MUST carry its contracts as `contracts: [Contract]`. Exactly one
phase MUST have `start: true`. A component MUST carry `fulfills: [string]`.
Omitted and empty both mean it claims none. More than one name MUST fail
check. Attribute and metadata shapes follow
[decorators](./decorators.spec.md#syntax-tree).

## Why this design

- **A contract is a machine because replies depend on order.** `@Done` is
  legal after `@Pong` and wrong before it. An alphabet of messages cannot say
  that, and a parent that has to plan its sends needs it said. The contract
  says it once, in one place, and the parent reads it there.
- **The claimant implements the machine.** A claim that checked only the
  alphabet would let `NetPing` skip `Working` and be wrong at run time with
  nothing to catch it. Writing the states by name lets check see a missing
  state or a move that is never made, and lets the runtime compare the
  machine to the phase after every turn. The messages themselves can only be
  seen when they are sent, so those are verified then.
- **The machine state is the phase.** The runtime does not keep a second
  machine. A turn starts in the state's name, and the end-of-turn check asks
  the one question that matters: did the handlers leave the component where
  the protocol says it is.
- **Inbound stays open.** `@Record` is not an inbound `Ping`. A component may
  accept a message the contract does not name and still claim the contract,
  as long as that message does not move the machine. Closing the inbound side
  would make both illegal. The checks that do happen are on the way out and
  at the end of the turn.
- **Verification is a property of the kind.** A declared component enforces
  because a wrong reply is a bug in it. A mock is test data. Making it
  enforce would force a test to fix its script before it could show how its
  parent copes with a child that breaks the protocol, and a mock that
  implemented every state would be a component, not a script.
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
- **Inspection is a message.** A mock answers `@Record` with the record.
  A mock does not enforce, so the reply needs no exemption. Reflection MAY
  read a named child's fields; `@Record` remains the contract inspection
  message.
