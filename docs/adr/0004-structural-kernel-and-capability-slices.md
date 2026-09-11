# ADR-0004: Structural kernel and capability slices

- Status: Superseded by [ADR-0005](0005-concrete-domains-before-extracted-structures.md)
- Date: 2026-09-08

## Supersession

The separate-structure conclusion is retained, but the capability-slice program
still makes the abstract kernel the organizing center. ADR-0005 replaces that
development model with concrete numeric domains followed by deliberate
extraction of the structures they demonstrate.

## Context

AlphaPrime needs reusable algebraic contracts without turning development into
a linear construction of all abstract algebra before any useful numeric system
exists. Conversely, implementing a single simple number and generalizing from
it would under-test the architecture and cause avoidable refactoring.

Logical dependency and implementation order are different concerns. Numeric
systems relate through structures and embeddings, but those relations do not
require completing each node sequentially.

## Decision

AlphaPrime uses a separate structural kernel: structures own or identify their
carrier, operations and law obligations. Element types do not themselves define
the whole algebraic structure.

Development proceeds through capability slices across multiple representative
systems. The first slice is addition across `N`, `Z`, `Q`, `R` and `C`. Only the
kernel contracts required to specify that slice are baselined. Wider structural
contracts may be outlined, but are accepted when exercised by a concrete slice.

```mermaid
flowchart TD
    K((Structural kernel)) --- N[N]
    K --- Z[Z]
    K --- Q[Q]
    K --- R[R]
    K --- C[C]
    A((Addition slice)) --- N
    A --- Z
    A --- Q
    A --- R
    A --- C
    N ---|exact embedding| Z
    Z ---|exact embedding| Q
    Q ---|representation-sensitive| R
    R ---|canonical embedding| C
```

The diagram expresses semantic relationships, not an implementation sequence.

## Consequences

- The kernel is validated against structurally different systems from the start.
- Work can proceed on several numeric systems and contracts independently.
- The current slice stays bounded: addition is completed before expanding the
  implementation campaign to multiplication or division.
- `R` and `C` can be specified before their computational representations are
  settled, provided mathematical systems and machine representations are not
  conflated.
- Future capabilities extend a coverage matrix instead of forcing a single
  dependency chain.

## Alternatives considered

- Abstract-algebra waterfall: rejected because it delays validation against
  concrete domains and overdesigns unused contracts.
- One-domain vertical implementation: rejected because one carrier cannot expose
  the important differences between closure, inverses, embeddings and partiality.
