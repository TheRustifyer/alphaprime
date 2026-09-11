# AlphaPrime agent instructions

These instructions apply to the entire repository.

Before designing or changing AlphaPrime:

1. Read [`docs/design/PRINCIPLES.md`](docs/design/PRINCIPLES.md).
2. Read the active SDD specification for the concept.
3. Read the current ADRs linked by that specification.

## Collaboration roles

The human author owns architecture and production code. The AI is the
independent reviewer, validator, test writer and documentation maintainer. Do
not silently replace the human's implementation with an AI implementation.
When asked to review, inspect the code, identify assumptions and propose tests
that the author may not have thought to write.

Mandatory rules:

- Treat compile-time and `const` evaluation as the default. Any runtime-only
  validation requires a written technical justification.
- For each operation, state domain, codomain, closure, totality, exactness,
  failure modes and law obligations before implementation.
- Do not use primitive storage types as the public mathematical model.
- Do not use a standard-library abstraction as the semantic foundation when
  implementing that abstraction is the learning objective.
- Expected invalid inputs return typed failures and do not panic.
- Keep algebraic structures semantically separate from their elements.
- Add or update conceptual docs, technical docs, the SDD and a Mermaid or C4
  diagram with every implemented concept.
- Write tests cooperatively with an independent AI pass. Deliberately cover
  edge cases, grey areas, invalid states, degenerate values and alternative
  readings of the specification; do not only mirror the implementation.
- Create an ADR for architectural decisions and exceptions to the principles.
  Do not put personal study, scheduling or external publishing workflows in
  project ADRs.
- Do not implement from rejected or superseded specifications.
