# ADR-0006: Const execution beside semantic traits

- Status: Accepted
- Date: 2026-09-08

## Context

AlphaPrime requires compile-time evaluation wherever stable Rust permits it.
The stable compiler used by the project does not permit ordinary trait methods
to be `const`. Making operation execution available only through traits would
therefore violate a standing design principle.

## Decision

Traits describe mathematical operations, algebraic laws and realization
metadata. A concrete zero-sized operation type exposes the executable operation
as an inherent `const fn`. Runtime callers use that same function.

```mermaid
flowchart LR
    T[Semantic traits] --> M[Operation metadata and law contracts]
    O[Concrete operation type] --> C[Inherent const fn]
    C --> CT[Compile-time evaluation]
    C --> RT[Checked runtime evaluation]
    O -. realizes .-> T
```

The approach is revisited if stable Rust gains const trait methods sufficient
for the same API without weakening compile-time guarantees.

## Consequences

- Const evaluation does not wait for language support still unavailable on the
  stable toolchain.
- Generic trait-based execution and const execution are not yet one mechanism.
- Each realization must test that its inherent evaluator matches its declared
  operation metadata.
- No parallel unchecked runtime implementation is introduced.

