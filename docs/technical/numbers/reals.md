# Real numbers: Rust model

- Status: Planned; human implementation pending, AI review/tests pending.
- Specification: [SDD-0004](../../sdd/0004-real-numbers-and-addition.md)
- Const execution ADR: [ADR-0006](../../adr/0006-const-execution-beside-semantic-traits.md)
- Concept: [The real numbers](../../conceptual/numbers/reals.md)
- Addition: [Technical addition design](../arithmetic/addition.md)

## Separation of concerns

```mermaid
flowchart LR
    RS[Reals: mathematical set ℝ] --> RA[RealAddition]
    RA --> G[RealAdditiveGroup]
    REP[FiniteF64 representation] --> RV[Real of FiniteF64]
    RV --> R64[Real64Addition]
    R64 -. realizes with rounding .-> RA
```

- `Reals` is a zero-sized marker for the complete mathematical domain.
- `Real<R>` is a real value parameterized by a `RealRepresentation`.
- `FiniteF64` excludes NaN and infinities by construction.
- `Real64` is `Real<FiniteF64>`, one supported realization inside the ℝ model.
- `RealAddition` describes exact closed addition on ℝ.
- `RealAdditiveGroup` connects ℝ and addition to the higher-order algebraic
  contracts.
- `Real64Addition` describes and executes the rounded, partial binary64
  realization.

## Validity and const evaluation

`Real64::from_f64` is a `const fn` returning `Result`. Static invalid values are
rejected during constant evaluation when the caller requires a valid constant;
dynamic values receive the same typed result at runtime.

`Real64Addition::apply` is also `const`. It returns
`RepresentationOverflow` when two finite operands produce an infinity. The
operation has no unchecked public path.

Ordinary trait methods cannot be const on the stable compiler used by the
project. Traits therefore carry mathematical and realization metadata, while
the concrete operation type owns the const-evaluable execution function.

## Law boundary

The abstract `RealAddition` implements the law contracts `Associative`,
`Commutative`, `HasIdentity` and `HasInverses`. `RealAdditiveGroup` consequently
implements `AbelianGroup`.

`Real64Addition` implements only `BinaryOperationRealization`; its metadata is
`Rounded` and `Partial`. It intentionally does not implement the abstract law
traits, because rounded binary64 addition is not generally associative.

## Verification

The planned verification covers domain association, invalid IEEE states, const
construction and addition, representation overflow, identity, commutativity,
the abstract abelian-group classification and an explicit associativity
counterexample. The AI reviewer must add an independent compile-fail and
boundary-focused pass rather than merely restating the implementation tests.
