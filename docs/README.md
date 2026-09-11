# AlphaPrime documentation

AlphaPrime is documentation-driven. Every concept is developed through three
linked artifacts before its implementation is considered complete:

1. a conceptual note for studying the mathematics or physics;
2. a technical note describing its Rust model and verification strategy;
3. an ADR whenever the work introduces or changes an architectural decision.

The working split is intentional: the human author owns architecture and
production code; the AI reviewer independently challenges the design, writes
or proposes tests, validates behavior and maintains the documentation. Neither
side treats the other's output as self-validating.

Every concept note must include at least one Mermaid diagram. System-wide
architecture may additionally use C4 diagrams.

## Structure

- `design/`: standing project principles and non-negotiable defaults.
- `conceptual/`: mathematical and physical meaning, notation and examples.
- `technical/`: Rust representation, API, invariants and tests.
- `sdd/`: design specifications, requirements and acceptance criteria.
- `adr/`: immutable decision history. Superseded decisions remain present.

## Definition of done for a concept

- [ ] The design principles have been applied, including a const-time audit.
- [ ] Human architectural and implementation intent has been reviewed by AI.
- [ ] Conceptual note exists and is understandable independently.
- [ ] An SDD specification defines requirements, invariants and acceptance.
- [ ] Technical note links to both the conceptual note and its specification.
- [ ] At least one Mermaid or C4 diagram is present.
- [ ] Relevant ADRs are accepted or explicitly marked as proposed.
- [ ] Public API documentation links back to the notes.
- [ ] Examples and algebraic laws have tests written collaboratively, with an
  independent AI pass covering blind spots, edge cases and ambiguous semantics.
