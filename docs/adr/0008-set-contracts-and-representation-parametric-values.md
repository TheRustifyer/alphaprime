# ADR-0008: Set contracts and representation-parametric concrete values

- Status: Accepted
- Date: 2026-09-11
- Refines: [ADR-0007](0007-set-as-the-first-domain-contract.md)

## Context

The first design of the real-number model made `Real64` the first concrete
real type and described values as `Real<R>`. This mixed three different ideas:

1. the mathematical set `R` (all real numbers);
2. mathematical subsets such as `N`, `Z`, `Q` and the irrational numbers; and
3. finite, exact, symbolic or approximate representations used by a program.

`f64`, `i32`, `u64` and a domain type such as `Natural` do not represent all of
`R`. They either denote a subset of `R`, or approximate some of its values.
Likewise, an irrational-number contract cannot inherit closure properties that
the irrational subset does not possess: two irrationals may sum to a rational.

The model must therefore preserve the full mathematical domains without
forcing one canonical storage type, while keeping compile-time relationships
visible and the public API ergonomic.

## Decision

### Mathematical domains are contracts, not representations

`Reals` identifies the complete mathematical set `R`. It has no associated
representation and no canonical `Element` type.

The following are independent set contracts:

```text
Naturals       = N
Integers       = Z
Rationals      = Q
Irrationals    = R \\ Q
Reals          = R
```

Their mathematical relationships are explicit subset/embedding relations:

```text
Naturals ⊂ Integers ⊂ Rationals ⊂ Reals
Irrationals ⊂ Reals
```

These relations do not imply that every operation is internal to every subset.
Each operation must declare its own domain, codomain, closure, totality,
exactness and laws. In particular, addition on the irrational subset is not
closed.

### No canonical `Real64`

AlphaPrime does not define `Real64` as the canonical public realization of
`Reals`. A finite binary floating-point type is one possible computational
model, not the real-number set itself. The same applies to integer and natural
machine types.

When a value type needs a representation parameter, that parameter belongs to
the concrete value/model type, for example conceptually `RealValue<Rep>`, where
`Rep` satisfies a representation contract. It does **not** mean that `Rep`
is the set `Reals`, nor that the representation covers every element of `R`.

The public API may later provide ergonomic aliases or constructors for selected
models, but users must not be forced to spell a representation generic merely
to name the mathematical set `Reals`.

### Membership is not representation coverage

`ElementOf<Element, Set>` states that values of `Element` are valid members of
`Set` (possibly through a documented embedding). A separate representation
contract is used only when the implementation needs to state coverage,
exactness, approximation, laziness or rounding semantics.

An unconditional implementation for primitive `f32`/`f64` is invalid because
NaN and infinities are not real numbers. Such values require an invariant-bearing
domain type or a checked conversion. `i32` and `u64` can denote finite subsets
of `R`, but arithmetic overflow remains a representation failure and must not
be confused with mathematical closure.

### Infinity is a different domain

`Infinity` is not a member of `Reals`. Returning infinity for `1 / 0` or for a
machine overflow changes the codomain to an extended domain such as
`ExtendedReals`; it is not a valid implementation of an operation
`Reals × Reals -> Reals`.

The real-domain API therefore uses a typed failure or an explicitly different
codomain for undefined, indeterminate and overflow cases. An extended-real
model may be added later with its own operations and laws; it must not silently
introduce `Infinity` or `NaN` into `Reals`.

```mermaid
flowchart TD
    R[Reals: complete set R] --> N[Naturals N]
    R --> Z[Integers Z]
    R --> Q[Rationals Q]
    R --> I[Irrationals R \\ Q]
    N -->|subset / embedding| Z
    Z -->|subset / embedding| Q
    Q -->|subset / embedding| R
    I -->|subset| R
    R -. represented by .-> V[Concrete value/model]
    V --> E[Exact]
    V --> S[Symbolic or lazy]
    V --> A[Approximate or bounded]
    X[Infinity / NaN / undefined] -. not members of R .-> R
```

## Consequences

- The first implementation can define `Set` and the contracts for `Reals`,
  `Rationals`, `Irrationals`, `Naturals` and `Integers` without choosing a
  storage representation.
- `Number` can later associate a value with one of these domains without
  collapsing domains and representations.
- Generic representation parameters are an implementation mechanism of a
  concrete value type, not part of the meaning of `Reals`.
- Mixed-domain addition must select an explicit codomain; there is no universal
  “largest” numeric type inferred from a total ordering of representations.
- Overflow, undefined division and indeterminate results remain typed semantic
  outcomes. `Infinity` requires a separately specified extended domain.
- Any later representation must document its coverage, invariant, exactness,
  approximation, overflow behavior and preserved laws.

## Alternatives considered

### `Reals` with one associated representation

Rejected because it turns an infinite mathematical domain into an accidental
machine model and prevents exact, symbolic and alternative representations.

### `Real64` as the public real type

Rejected because its name suggests the whole of `R`, while it is finite and
rounded and cannot contain every real number.

### Treat every representation as `RepresentationOf<Reals>`

Rejected because `i32`, `u64`, `Natural` and finite floating-point values cover
only subsets or approximations of `R`.

### Return `Infinity` for all invalid real operations

Rejected because infinity is outside `R`, and silently widening the codomain
would erase the distinction between a real operation and an extended-real or
undefined operation.

