# Architecture Decision Records

ADRs use sequential four-digit identifiers and are never deleted. A changed
decision is superseded by a new ADR, with links in both directions.

## Statuses

- **Proposed**: under discussion; implementation must not treat it as settled.
- **Accepted**: current architectural direction.
- **Superseded**: retained for history and linked to its replacement.
- **Rejected**: considered but not adopted.

## Template

```markdown
# ADR-NNNN: Title

- Status: Proposed
- Date: YYYY-MM-DD

## Context

## Decision

## Consequences

## Alternatives considered
```

## Index

- [ADR-0001: Documentation-driven development](0001-documentation-driven-development.md) — Accepted
- [ADR-0002: Type model for addition](0002-addition-type-model.md) — Rejected
- [ADR-0003: Algebra-first design](0003-algebra-first-design.md) — Superseded
- [ADR-0004: Structural kernel and capability slices](0004-structural-kernel-and-capability-slices.md) — Superseded
- [ADR-0005: Concrete domains before extracted structures](0005-concrete-domains-before-extracted-structures.md) — Accepted
- [ADR-0006: Const execution beside semantic traits](0006-const-execution-beside-semantic-traits.md) — Accepted
- [ADR-0007: Set as the first domain contract](0007-set-as-the-first-domain-contract.md) — Accepted
- [ADR-0008: Set contracts and representation-parametric concrete values](0008-set-contracts-and-representation-parametric-values.md) — Accepted
