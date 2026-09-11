# ADR-0001: Documentation-driven development

- Status: Accepted
- Date: 2026-09-08

## Context

AlphaPrime is both a Rust library and a vehicle for studying mathematics and
physics. Code alone cannot preserve the mathematical intent, while conceptual
notes alone cannot specify type safety, APIs or verification. External study
and publishing workflows are deliberately outside the project architecture.

## Decision

Every implemented concept must have two complementary documents:

- a conceptual document for the mathematics or physics;
- a technical document for the Rust model, invariants, API and tests.

Every concept must include at least one Mermaid diagram. Architectural choices
are recorded as ADRs without exception. ADRs are retained when superseded.

The human owns the architecture and production implementation. The AI serves as
an independent reviewer, validator, test author and documentation maintainer.
Tests are developed cooperatively, but the AI must perform a separate pass from
the specification so that implementation assumptions are not copied into the
entire test suite.

The concept workflow is:

```mermaid
flowchart LR
    A[Mathematical concept] --> B[Conceptual note]
    B --> C[Technical design and ADR]
    C --> D[Human implements in AlphaPrime]
    D --> E[Collaborative tests]
    E --> F[AI independent validation]
    F --> G[Review the concept and design]
    G --> B
```

## Consequences

- A concept is not complete when only its code exists.
- Documentation work is part of implementation scope and review.
- Small changes may require more upfront work, in exchange for traceability.

## Alternatives considered

- Documentation after implementation: rejected because it makes conceptual
  drift and undocumented decisions likely.
- A single audience document: rejected because study material and API design
  need different language and levels of detail.
