# Specification-driven development in AlphaPrime

An AlphaPrime feature starts as a specification, not as code. Specifications
describe observable semantics and mathematical obligations; ADRs record why an
architectural choice was made.

The human author drives architecture and implementation. The AI independently
reviews the design, validates the implementation, writes tests and keeps the
specification traceable. This asymmetry is part of the quality model.

## Specifications

- [SDD-0001: Algebraic foundations and addition](0001-algebraic-foundations.md) — Superseded
- [SDD-0002: Numeric-system capability map](0002-numeric-system-capability-map.md) — Rejected
- [SDD-0003: Numeric domains and addition](0003-numeric-domains-and-addition.md) — Superseded
- [SDD-0004: Real numbers and addition](0004-real-numbers-and-addition.md) — Baselined

## Lifecycle

```mermaid
stateDiagram-v2
    [*] --> Draft
    Draft --> Review: requirements and open questions complete
    Review --> Baselined: decisions accepted
    Baselined --> Implemented: acceptance criteria pass
Implemented --> Verified: laws and tests independently verified
    Verified --> Superseded: semantics change
    Draft --> Rejected
    Review --> Draft: revision required
```

No production implementation begins while its specification is `Draft`.
Exploratory spikes are allowed only when named as such and are not public API.

Specifications need not form a waterfall. Concrete domains and operations can
reveal the appropriate abstractions, and each affected contract moves through
this lifecycle independently.

## Required sections

Each specification contains:

1. intent, scope and non-goals;
2. vocabulary and semantic model;
3. numbered requirements using `MUST`, `SHOULD` and `MAY`;
4. invariants and algebraic laws;
5. public contract sketches without committing to incidental syntax;
6. error and totality semantics;
7. diagrams;
8. acceptance and traceability;
9. open questions and linked ADRs.

## Traceability

Every requirement has a stable identifier. Code, tests and conceptual notes
reference those identifiers.

| Artifact | Answers |
| --- | --- |
| Conceptual note | What does this mean mathematically? |
| SDD specification | What must the system guarantee? |
| ADR | Why was this design chosen? |
| Technical note | How does the Rust implementation realize it? |
| Tests | What evidence shows the contract holds? |

## Dual test review

The author writes or proposes tests from the implementation's intended model;
the AI writes an independent test pass from the specification. The second pass
must actively search for blind spots: boundary values, degenerate inputs,
invalid states, grey areas in totality or closure, representation limits and
counterexamples to claimed laws. A green suite is insufficient when both code
and tests repeat the same unstated assumption.

## Review gate

A specification can be baselined only when:

- all semantic terms are defined;
- every operation declares domain, codomain and totality;
- closure claims name the carrier set;
- exact embeddings and lossy approximations are distinct;
- laws have a verification strategy;
- open questions that affect public contracts are resolved by ADR.
