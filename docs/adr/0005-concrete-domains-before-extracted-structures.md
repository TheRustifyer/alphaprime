# ADR-0005: Concrete domains before extracted structures

- Status: Accepted
- Date: 2026-09-08

## Context

AlphaPrime must support learning through implementation while remaining aware
of higher algebra. Building the abstract hierarchy first would turn that
awareness into a waterfall. Generalizing from one primitive case would instead
hide important differences between numeric domains.

The project needs a middle path: informed concrete design followed by explicit
abstraction.

## Decision

Start by defining the types and semantics of the familiar numeric domains
`N`, `Z`, `Q`, `R` and `C`. Then define AlphaPrime's addition over those domains,
including closure, mixed-domain behavior and law tests. Once those cases expose
the common structure, extract the separate algebraic contracts: groups, rings,
fields and the structures required between them.

Higher algebra informs names, invariants and extension points from the start,
but speculative structural traits are not a prerequisite for addition.

```mermaid
flowchart LR
    D[Define numeric domains] --> A[Define addition]
    A --> L[Check closure and laws]
    L --> X[Extract algebraic structures]
    X --> D
```

The cycle may revisit earlier types. Such refinement is controlled through
specifications, tests and ADRs rather than prevented through up-front
generalization.

External study schedules, note-taking systems and publishing projects do not
belong in AlphaPrime ADRs. They may select the next mathematical topic without
becoming part of the library architecture.

## Consequences

- The first active specification covers numeric-domain typing and addition.
- Algebraic structures remain separate from element types when extracted.
- Some refactoring is expected and acceptable when concrete evidence improves
  the abstraction.
- Rust standard operator traits remain optional adapters rather than the domain
  definition.
- Mathematical systems and computational representations must still be named
  distinctly, especially for real and complex numbers.

## Alternatives considered

- Complete the abstract structural kernel first: rejected as unnecessary
  sequencing.
- Organize all systems around a cross-cutting capability matrix: rejected as the
  primary development workflow; a matrix may still be used as a coverage aid.
- Implement an isolated primitive addition and generalize later: rejected
  because it ignores known algebraic constraints.
