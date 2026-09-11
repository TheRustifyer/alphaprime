# Real numbers: Rust model

- Status: Planned; human implementation pending, AI review/tests pending.
- Specification: [SDD-0004](../../sdd/0004-real-numbers-and-addition.md)
- Const execution ADR: [ADR-0006](../../adr/0006-const-execution-beside-semantic-traits.md)
- Domain/representation ADR: [ADR-0008](../../adr/0008-set-contracts-and-representation-parametric-values.md)
- Concept: [The real numbers](../../conceptual/numbers/reals.md)
- Addition: [Technical addition design](../arithmetic/addition.md)

## Separation of concerns

```mermaid
flowchart LR
    RS[Reals: mathematical set ℝ] --> RA[RealAddition]
    RA --> G[RealAdditiveGroup]
    N[Naturals] --> RS
    Z[Integers] --> RS
    Q[Rationals] --> RS
    I[Irrationals] --> RS
    REP[Chosen representation/model] --> RV[Concrete value]
    RV -. realizes part or approximation of .-> RS
    RV --> ADD[Model-specific addition]
```

- `Reals` is a zero-sized marker for the complete mathematical domain and has
  no canonical representation.
- `Naturals`, `Integers`, `Rationals` and `Irrationals` are separate domain
  contracts; their subset relations are explicit.
- A concrete value/model may be parameterized by a representation contract,
  but no `Real64` alias is the public meaning of ℝ.
- `RealAddition` describes exact closed addition on ℝ.
- `RealAdditiveGroup` connects ℝ and addition to the higher-order algebraic
  contracts.
- Each concrete model supplies its own addition realization and declares its
  rounding, closure and failure semantics.

## Validity and const evaluation

Representation-specific constructors are `const fn` returning `Result` when
their invariants can be checked at compile time; dynamic values receive the
same typed result at runtime.

Concrete addition operations are `const` when stable Rust permits it. They
return typed representation failures on overflow rather than silently adding
infinity to `Reals`.

Ordinary trait methods cannot be const on the stable compiler used by the
project. Traits therefore carry mathematical and realization metadata, while
the concrete operation type owns the const-evaluable execution function.

## Law boundary

The abstract `RealAddition` implements the law contracts `Associative`,
`Commutative`, `HasIdentity` and `HasInverses`. `RealAdditiveGroup` consequently
implements `AbelianGroup`.

Concrete approximate models implement only their realization contract; they do
not inherit the abstract law traits merely by sharing the same domain. For
example, a rounded floating-point model is not generally associative.

## Verification

The planned verification covers domain association, subset relations, invalid
representation states, const construction and addition, representation
overflow, identity, commutativity and the abstract algebraic classification.
The AI reviewer must add an independent compile-fail and boundary-focused pass
rather than merely restating the implementation tests.
