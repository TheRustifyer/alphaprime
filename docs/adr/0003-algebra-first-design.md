# ADR-0003: Algebra-first design

- Status: Superseded by [ADR-0004](0004-structural-kernel-and-capability-slices.md)
- Date: 2026-09-08

## Supersession

The structural direction remains useful, but the ordered list below incorrectly
suggests a waterfall from abstract algebra to concrete numbers. ADR-0004 keeps
the separate structural core and replaces the delivery order with concurrent
capability slices across several numeric systems.

## Context

AlphaPrime studies mathematics by implementing its concepts. Starting from a
concrete operator would force later abstractions—closure, structures, functions
and embeddings—to fit an accidental foundation.

Three meanings must not be conflated:

- a closed operation such as `N × N -> N`;
- an operation lifted through an exact embedding, such as `N × Z -> Z`;
- an operation requested in a restricted target, which may be partial.

## Proposed decision

Design from foundational contracts towards concrete arithmetic:

1. sets/carriers and mathematical mappings;
2. general and closed binary operations;
3. algebraic structures and their laws;
4. numeric systems and their elements (`Number`);
5. exact embeddings, approximations and common ambient systems;
6. concrete operations such as addition;
7. optional adapters to Rust operator traits.

`std::ops::Add` may provide syntax interoperability, but does not define
AlphaPrime's semantics.

```mermaid
flowchart TD
    F[Set and Mapping] --> O[Binary Operation]
    O --> C[Closed Binary Operation]
    C --> S[Algebraic Structures]
    S --> N[Numeric Systems and Number]
    N --> E[Embeddings and Common Systems]
    E --> A[Concrete Addition]
    A --> R[Rust operator adapters]
```

## Consequences

- The initial work is specification and contract design, not live coding.
- Traits represent mathematical roles; concrete representations implement them.
- Algebraic laws remain obligations backed by tests or proofs, because a Rust
  trait declaration alone cannot establish them.
- Mixed arithmetic is defined through embeddings and compatibility, not a
  vague total ordering called “largest type”.
- More design is required before the first arithmetic implementation.

## Alternatives considered

- Build directly on `std::ops::Add`: rejected as the semantic foundation; kept
  as a possible boundary adapter.
- Implement one concrete number first: rejected because it would drive the
  abstractions from an intentionally incomplete case.
