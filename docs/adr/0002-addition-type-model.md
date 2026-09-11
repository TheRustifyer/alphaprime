# ADR-0002: Type model for addition

- Status: Rejected
- Date: 2026-09-08

## Rejection

The proposal incorrectly made the smallest implementation increment the driver
of the architecture. It also delegated the core domain model to
`std::ops::Add`, despite AlphaPrime's purpose of making the mathematical
abstractions explicit and studyable. The replacement direction is discussed in
[ADR-0003](0003-algebra-first-design.md).

## Context

The first arithmetic concept is addition. AlphaPrime needs to support closed
addition within a numeric domain and, later, addition between compatible
domains such as naturals and integers.

Rust has no standard `Number` trait. Returning `impl Number` would also require
one hidden concrete return type, so it cannot express a result that changes
between numeric domains. Generic Rust code is monomorphized by the compiler.

The mathematical hierarchy also needs precise names: natural numbers form a
commutative monoid under addition, integers a commutative group and ring, and
rationals, reals and complex numbers are fields. They should not all be called
fields.

## Proposed decision

1. Represent semantic domains with AlphaPrime-owned newtypes such as
   `Natural`, `Integer`, `Real` and `Complex`.
2. Express binary addition through `std::ops::Add<Rhs>` and its associated
   `Output` type.
3. Keep same-domain addition closed where the mathematics is closed.
4. Encode mixed-domain promotion explicitly, for example
   `Natural + Integer -> Integer`.
5. Separate domain correctness from storage overflow. Checked machine-storage
   operations return a dedicated error; an arbitrary-precision backend may
   remove that concern later.
6. Model algebraic structures as capability/law traits only when the second
   operation or reusable generic algorithm demands them. Laws are documented
   and property-tested because Rust traits cannot prove them.

```mermaid
flowchart LR
    N[Natural] -->|embed| Z[Integer]
    Z -->|embed| Q[Rational]
    Q -->|embed| R[Real]
    R -->|embed| C[Complex]
    N -. N + Z .-> Z
    Z -. Z + R .-> R
    R -. R + C .-> C
```

## Consequences

- A generic helper can return `<L as Add<R>>::Output`; no umbrella `Number`
  trait is required for addition.
- Mixed-domain results are decided at compile time, not by inspecting values.
- Adding a new domain requires deliberate conversion and operation impls.
- Rust coherence remains manageable because AlphaPrime owns the newtypes.
- Promotion is a partial relation, not an assumption that every pair has a
  meaningful "largest" type.

## Open decisions

- Start with bounded primitive storage and checked overflow, or introduce
  arbitrary-precision naturals and integers immediately.
- Expose only the `+` operator, or also a named checked API.
- Decide whether numeric-domain traits are public in the first milestone or
  remain an internal design until more operations exist.

## Alternatives considered

### One generic `Number` trait

This is too broad for the first operation and does not express a heterogeneous
result by itself.

### One enum containing every numeric domain

This permits runtime promotion but loses useful compile-time information and
forces callers to handle variants that may be impossible for their inputs.

### Same-type operands only

This is a good first implementation increment, but not the final domain model:
it cannot express canonical embeddings such as `Natural + Integer -> Integer`.
