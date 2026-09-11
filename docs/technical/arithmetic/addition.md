# Addition: technical design

- Status: Planned for ℝ; human implementation pending, AI review/tests pending.

Related documents:

- [Design principles](../../design/PRINCIPLES.md)
- [Conceptual addition](../../conceptual/arithmetic/addition.md)
- [Conceptual real numbers](../../conceptual/numbers/reals.md)
- [SDD-0004](../../sdd/0004-real-numbers-and-addition.md)
- [ADR-0005](../../adr/0005-concrete-domains-before-extracted-structures.md)

## Architectural position

Addition is designed directly over the known numeric domains. Higher algebra
guides closure, laws and extension points, but group, ring and field traits are
extracted only after the concrete cases expose the useful common structure. A
Rust `Add` implementation may later delegate to AlphaPrime's addition contract,
but cannot define it.

```mermaid
flowchart LR
    D[Numeric domain types] --> A[Closed addition]
    D --> E[Explicit conversions]
    E --> M[Mixed-domain addition]
    A --> L[Observe and test laws]
    M --> L
    L --> S[Extract later structures]
    A --> O[Optional Rust Add adapter]
    M --> O
```

## Three distinct APIs

The names are placeholders; the semantic separation is mandatory.

1. **Closed addition** — `S × S -> S`. Its additive structure guarantees
   closure.
2. **Promoted addition** — `L × R -> U`. Exact embeddings place both operands
   in a compatible common system `U`, then use `U`'s closed addition.
3. **Targeted partial addition** — `L × R -> Result<T, DomainError>`. The caller
   requires a target system `T`; the specification must decide whether operands
   are restricted before addition or the final result is projected afterwards.

Thus `N + Z` can canonically produce `Z`, while a separate request to obtain an
`N` may fail. These are different mathematical functions, not safe and unsafe
versions of one ambiguous function.

## Representation safety

Storage overflow, allocation failure and approximation are not closure errors.
The chosen representation layer must expose them separately from mathematical
domain failure.

## Const requirement

When operand types or values are static, invalid addition is rejected or the
result is evaluated at compile time. Runtime checking is reserved for genuinely
dynamic values and returns a typed result.

The installed stable compiler does not permit const trait methods. The design
must therefore keep semantic trait dispatch coherent with a separate
const-evaluable execution mechanism until stable Rust can unify them.

## Current boundary

The finite binary64 realization is the first planned implementation. No
production implementation is currently present. Further real representations
must declare their exactness, totality and preserved laws before adding an
evaluator.
