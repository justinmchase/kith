# Decorators

This chapter defines decorator declarations and the attribute lists that apply
them to [components](./components.spec.md), [contracts](./contracts.spec.md),
and [scenes](./scenes.spec.md). [Testing](./testing.spec.md) uses attributes on
scenes and fixture components. Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Decorator**: a named top-level declaration that produces a value when
  applied. Its name lives in its own namespace, separate from components,
  contracts, scenes, functions, and rules.
- **Attribute**: a `[Name]` or `[Name arg…]` group written immediately before a
  component, contract, or scene declaration. It names a decorator and the
  arguments to apply.
- **Metadata**: the object built from every applied decorator's return value on
  one declaration, keyed by decorator name.
- **Presence**: the fact that a given decorator was applied to a declaration,
  independent of what it returned.

## Axioms

- A decorator attaches data. It MUST NOT change how a component or contract
  matches messages, transitions, or replies.
- A decorator name is not an ordinary reference. An expression MUST NOT call a
  decorator as a function.
- Applying a decorator records presence and metadata. An extension or tool MAY
  read that data later; the decorator itself does no further work.
  [Reflection](./reflection.spec.md#snapshot) exposes that metadata on an
  instance snapshot. Host observation MAY also read it. A later change to
  decorator metadata MUST say how reflection exposes it, or why it is
  excluded.

## Constraints

### Declaring a decorator

- A decorator MUST be declared with `decorator`, a name, an optional
  `<…>` parameter list, `=`, a Uffda expression, and `;`.

```kith
decorator Logged = { kind: "logged" };
decorator Tag<name: string> = { kind: "tag", name: name };
```

- The optional parameter list MUST be a Uffda pattern, written the same way
  Uffda `func` and `decorator` declarations write theirs. Omitted parameters,
  and empty `<>`, MUST mean the decorator takes no arguments.
- A decorator MUST be exportable inline (`export decorator Name = …;`) and via
  a later bare `export Name;`, the same way components and contracts are.
- A decorator's name MUST NOT collide with a component, contract, scene,
  function, or rule in the same module, and those names MUST NOT collide with
  a decorator.
- A decorator MAY be imported from another `.kith` module that exported it.

### Applying an attribute

- An attribute list MUST be one or more stacked `[Name]` / `[Name arg…]`
  groups immediately before a `component`, `export component`, `contract`,
  `export contract`, `scene`, or `export scene` declaration.

```kith
[Logged]
[Tag "net"]
component NetPing fulfills Ping {
  start Idle {
    on down @Ping host:string {
      goto Working;
    }
  }
  state Working {}
  state Reported {}
}

[Tag "protocol"]
contract Ping {
  start Idle {
    in @Ping host: string -> Working;
  }
  state Working {
    out @Pong host: string rtt: number -> Reported;
  }
  state Reported {}
}
```

- Each group MUST be its own bracket pair. Arguments MUST be space-separated
  Uffda expressions. A bare `[Name]` MUST invoke `Name` with zero arguments.
- `Name` MUST resolve to a decorator declaration. Resolving it against a
  component, contract, scene, function, or rule MUST fail check.
- Attribute order MUST be preserved left to right (or top to bottom when each
  group is on its own line).
- The same decorator MUST NOT be applied twice to one declaration. A second
  application of the same resolved name MUST fail check.
- Scenes, fields, ports, handlers, and other members MUST NOT carry attributes
  in this chapter. A later chapter MAY widen that set.

### Invocation and metadata

- Applying an attribute MUST evaluate the decorator's parameters against the
  written argument expressions, left to right, then evaluate the decorator's
  body.
- Inside the body, `this` MUST be the decorated declaration's pre-decoration
  structural fields only:
  - a component: `kind`, `name`, `fulfills`, `fields`, `ports`, `states`
  - a contract: `kind`, `name`, `phases`
  - a scene: `kind`, `name`, `parameters`, `root`
- `this` MUST NOT expose `attributes` or `metadata`, including metadata already
  recorded by an earlier attribute on the same declaration.
- The return value MUST be stored on that declaration's metadata under the
  decorator's name. Presence MUST be recorded even when the return is `null`.
- Decorator invocation MUST NOT alter handlers, phases, replies, or scene
  trees. A program with the same declarations and without the attributes MUST
  behave the same way at run time.

## Syntax tree

The grammar MUST project decorator source to this tagged data shape, beside the
shapes in [components](./components.spec.md#syntax-tree) and
[contracts](./contracts.spec.md#syntax-tree).

- `{ kind: "decorator", name: string, pattern: Pattern, expression: Expression }`
- `{ kind: "attribute", name: string, args: [Expression] }`

A program MUST carry its decorators as `decorators: [Decorator]`. A component,
a contract, and a scene MUST carry `attributes: [Attribute]`. Omitted and empty
both mean none. After check, each MUST carry
`metadata: { [name: string]: value }` for every applied decorator. Omitted
metadata before check means none yet.

## Why this design

- **Own keyword, own namespace.** Collapsing decorators into ordinary functions
  would make `this` mean two things. A separate declaration keeps invocation
  only on the attribute path, so `this` is always the decorated declaration.
- **Square brackets, not `@`.** `@Name` is already a message symbol in Kith.
  Stacked `[Name]` groups match Uffda and stay unambiguous with space-separated
  arguments.
- **Metadata only.** Coleslaw extensions and tooling choose what the data means.
  Putting behavior in the decorator would hide work inside a prefix and fight
  the rule that messages cause behavior.
- **Components, contracts, and scenes.** Higher languages annotate those
  declarations most. Fields, ports, and handlers remain without attributes in
  this chapter.
