# Scenes

This chapter defines scenes: the design-time tree that instantiates component
kinds, fills declared ports, places supplied instances, and may add unnamed
children. Component machines and ports are defined in
[components](./components.spec.md). Test scenes and fixtures are defined in
[testing](./testing.spec.md). Terms are defined in the
[glossary](./glossary.spec.md).

## Conventions

The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted
as described in RFC 2119 and RFC 8174 when, and only when, they appear in all
capitals.

## Definitions

- **Scene declaration**: the source that names a scene, optional parameters,
  and the instance tree it constructs or places.
- **Scene parameter**: `name: Kind` on the scene. The binder (the test runner
  in this slice) supplies an instance of that component or contract.
- **Instance construction**: a node that constructs a component kind, with an
  optional port name under its parent, and nested children.
- **Place**: a node that uses an existing instance (`name { … }`) and fills
  its ports. Parens mean construct; a bare name and a block mean place.
- **Port fill**: `name = Kind()` or `name = binding` under a parent, assigning
  that instance to the parent's declared port `name`.
- **Unnamed child**: `Kind()` under a parent with no port name. It belongs to
  the parent's child collection. `send to` cannot address it. `send down`
  offers its message to that child along with every other direct child.
  A child that does not handle the offer ignores it.

## Axioms

- A running program is the tree a scene built. Kinds do not own the graph.
- An instance other than the root has exactly one parent.
- The tree is has-a: no instance has two parents, and no instance is its own
  ancestor.
- Named ports and unnamed children are one collection of direct children.
- A scene is an entry root (app or test space). Composition of reusable
  structure is by components, not by nesting scenes.

## Constraints

- A scene MUST have exactly one top-level node. That node is a construction
  (`Kind()`) or a place (`name { … }` of a scene parameter). It is the program
  root when the scene is run.
- `name = Kind() { ... }` MUST fill port `name` with one instance of `Kind`.
- `name = binding` MUST fill port `name` with the instance bound to that
  parameter or place name.
- `Kind() { ... }` with no `name =` MUST add an unnamed child of that kind.
- `param { ... }` at the root or under a parent MUST place the bound instance
  and fill its ports in the block. It MUST NOT construct a new instance.
- A scene MUST NOT share an instance between two parents, except that a
  `[Fixture]` with `[Scope @Module]` or `[Scope @Run]` MAY be bound into one
  port per test space as [testing](./testing.spec.md#fixture-lifecycle)
  defines.
- Check MUST fail if a construction names an unknown kind.
- Check MUST fail if two children under one parent use the same port name.
- Check MUST fail if a parent instance omits a declared port.
- When a port's declared kind is a component, check MUST fail if
  `name = Kind()` does not match that component (`a: A` filled with
  `a = B()`).
- When a port's declared kind is a [contract](./contracts.spec.md#ports),
  check MUST accept a fill whose component claims that contract, and MUST
  fail a fill whose component does not. A claimant's machine is verified
  where the component is declared, and a mock has none to verify.
- Check MUST fail if `name = Kind()` names a port the parent kind does not
  declare.
- `kith run` and `World::start` MUST run the unique exported scene that does
  **not** carry `Test` metadata. A program that exports no such scene, or more
  than one, MUST be rejected. Exported `[Test]` scenes do not count toward
  that unique run target; see [testing](./testing.spec.md#discovery-and-filtering).
- `kith run` MUST fail check if that run scene has parameters. Parameterized
  scenes are for binders such as `kith test`.
- Check MUST fail if the scene root names an unknown kind or an unbound place.

## Mechanism

### Declaration

```kith
export scene Main {
  Ping() {
    child = Child();
    Logger();
  }
}
```

- `scene Name { ... }` declares a named scene with no parameters.
- `scene Name(a: A, b: B) { ... }` declares parameters. Each is `name: Kind`.
- `Kind()` constructs an instance of `Kind`. The top-level construction has no
  port name when it is the root.
- `param { ... }` places a parameter instance and fills ports in the block.
- `Timer(interval: Expression)` is the construction form of the Timer
  component. `Expression` is milliseconds. See
  [timers](./timers.spec.md#timer-component).
- A construction argument on a kind that does not take one MUST fail when
  the instance is created. Empty parentheses stay valid for every other kind.
- `name = Kind() { ... }` fills port `name`. Nested braces are further children
  of that instance.
- Bare `Kind() { ... }` is an unnamed child of the surrounding instance.
- `export scene Name` or `export Name;` (when `Name` is a scene) exports the
  scene. For `kith run`, the unique exported non-`Test` scene is the run
  target.

The normative ping program is in [components](./components.spec.md#declaration).
Its scene is `Main`: a `Ping` component root with port `child` filled by
`Child`.

### Import and export

- `export Name Name*;` and `export` on a declaration MUST use Uffda's export
  list shape. Exported names are the components and scenes other modules, and
  `kith run`, MAY take.
- `import "specifier" Name Name*;` MUST use Uffda's import list shape.
- Relative `.kith` specifiers MUST load that file and take the named exports
  from it. The imported components and scenes MUST have been exported by that
  file.
- A `jsr:@scope/name@range/export` specifier MUST load a Kith program package
  from JSR. The package version's `kith.jsonc` `exports` MUST map that export
  (`.` when the specifier names none, else `./<export>`) to a `.kith` file.
  The loader MUST parse that file and take the named exports, the same way a
  relative import does. Relative imports in the fetched file MUST resolve
  against that package version. A package module MUST name further packages
  with `jsr:` in full. An import map MUST NOT rewrite a `jsr:` specifier.
- A module name (a specifier starting with `@`) MUST resolve through the
  nearest `kith.jsonc` `imports` map above the entry file, the same alias
  rule Uffda uses. A module name no alias covers MUST fail.
- Versions chosen for `jsr:` imports MUST be recorded in `kith.lock` beside
  that `kith.jsonc`. Without a project file there is no lockfile.
- Uffda's package loader MUST NOT resolve these `.kith` imports. That loader
  supplies compiled `.uff` modules only.
- A `kith:` specifier MUST resolve to a built-in module, as
  [built-ins](./builtins.spec.md#registration) defines. It is registered with
  the resolver, not fetched, and not a lockfile entry. The import binds a
  function, a component, a decorator, or a rule. Relative and `jsr:` `.kith`
  imports stay this chapter's module graph.

## Syntax tree

- `{ kind: "scene", name: string, parameters: [{ name: string, type: string }], root: Instance | Place, attributes: [Attribute], metadata: object }`
- `{ kind: "instance", component: string, key: string | null, children: [Instance | Place], args: [Arg] }`
- `{ kind: "place", name: string, children: [Instance | Place] }`
- A port fill that binds an existing instance MAY project
  `{ kind: "instance", component: string, key: string, binding: string, children: [], args: [] }`
  where `binding` is the parameter name, or an equivalent shape the runtime
  accepts. Omitted `parameters`, `attributes`, and empty `metadata` mean none.

## Why this design

- **Ports versus the graph.** `child: Child;` on a component is a Unity-style
  serialized field: a typed collaborator the scene must fill. Unnamed
  `Logger()` children are extra hierarchy, reached by kind, not extra ports.
- **Scene still builds the tree.** The kind names the ports; the scene says
  which instances exist and how they nest. Sharing an instance would give it
  two parents and break send-up, except for the explicit fixture scopes in
  [testing](./testing.spec.md).
- **Parameters for external binders.** Tests need the runner to supply
  fixtures without magic port stuffing. `name { }` places what was given;
  `Kind()` still constructs.
