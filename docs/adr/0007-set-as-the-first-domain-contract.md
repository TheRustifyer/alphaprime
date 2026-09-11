# ADR-0007: Set as the first domain contract

- Status: Accepted
- Date: 2026-09-08
- Representation clauses refined by [ADR-0008](0008-set-contracts-and-representation-parametric-values.md).

## Context

AlphaPrime's first mathematical implementation target is a real-number
operation, but an operation cannot state its domain honestly without a model of
what that domain is. `R` is a mathematical set, not a byte layout, and the same
set may be represented by several computational models.

Starting with `Set` gives later `Number` and arithmetic contracts a precise
semantic anchor without prematurely introducing groups, rings or fields.

## Decision

`Set` is the first AlphaPrime domain contract. It provides the identity and
notation of a mathematical set. Set membership, representation and inclusion
are separate relations:

```text
Set                         identifies a mathematical domain
ElementOf<Element, Set>     states static membership
RepresentationOf<Rep, Set>  states how values of Rep realize members of Set
SubsetOf<Sub, Super>        states a compile-time inclusion relation
```

The precise Rust signatures remain the subject of the next design discussion,
but the semantic separation is fixed:

- A set does not own one associated `Element` type. `R` may have exact,
  symbolic, computable, interval and floating-point representations.
- A strongly typed value is a member by construction; its constructor or
  invariant-bearing wrapper establishes that fact.
- Raw or dynamic data enters a set through an explicit checked representation
  conversion, not through a universal runtime `contains` method.
- Static membership, subset relations and representation compatibility must be
  expressible as type relationships whenever the information is available at
  compile time.
- `Number` will build on these contracts; `Set` itself does not define numeric
  operations or algebraic laws.

```mermaid
flowchart TD
    S[Mathematical Set R] --> M1[Element membership]
    S --> M2[Representation relation]
    S --> M3[Subset relation]
    M1 --> V[Validated value]
    M2 --> R1[Exact representation]
    M2 --> R2[Symbolic representation]
    M2 --> R3[Approximate representation]
    M3 --> Z[Compile-time domain inclusion]
```

## Representation rationale

Representations are necessary because mathematical sets such as `R` are
infinite and abstract, while programs need finite or symbolic values. They are
not interchangeable:

- an exact representation preserves the declared operations within its stated
  coverage;
- a symbolic or lazy representation can preserve more mathematical structure
  without eagerly materializing a value;
- an approximate representation trades law preservation or coverage for a
  finite runtime model and must declare that trade explicitly.

The representation contract therefore includes its invariant, coverage,
exactness and operation-validity obligations. It must never silently redefine
the mathematical set it represents.

## Compile-time consequences

- Invalid statically known membership and inclusion relationships have no valid
  implementation and fail compilation.
- Representation-specific constructors are `const` whenever their validation
  can be evaluated by stable Rust.
- Runtime checks are reserved for genuinely dynamic values and return typed
  results.
- A set contract must not require runtime enumeration or a runtime membership
  predicate for mathematical domains whose membership is established by an
  opaque value type.

## Consequences

- The next implementation discussion is about the smallest sound `Set` trait,
  not about addition or algebraic hierarchy.
- `Number` can later express “this value belongs to this set” without forcing a
  single representation per set.
- Adding a representation does not change the identity of `R`, but it must
  declare which operations and laws it preserves.
- The project can keep the mathematical model stable while representations
  evolve.

## Alternatives considered

### `Set` with one associated `Element`

Rejected because it makes a single representation canonical and prevents one
mathematical set from having multiple valid realizations.

### `Set::contains(value)` as the primary contract

Rejected because it makes runtime membership the default, cannot express all
static relationships and is not appropriate for opaque validated values.

### A central enum of all sets and representations

Rejected because every new mathematical domain or representation would require
editing a closed dispatch point, contrary to AlphaPrime's extensibility rule.
