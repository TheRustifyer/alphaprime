# SDD-0002: Numeric-system capability map

- Status: Rejected
- Related specification: [SDD-0001](0001-algebraic-foundations.md)
- Related ADR: [ADR-0004](../adr/0004-structural-kernel-and-capability-slices.md)

## Rejection

The capability map is retained as design history but rejected as AlphaPrime's
primary development workflow. It still placed the structural kernel at the
center instead of letting concrete numeric domains and addition drive the next
abstraction.

## Objective

Organize AlphaPrime as a graph of numeric systems and reusable capabilities,
without turning semantic dependencies into a linear development plan.

## Design rule

The project advances through **capability slices**. A slice exercises the
structural kernel against every system for which the capability is meaningful.
The current slice is addition; multiplication, division, order, topology and
other capabilities remain visible in the map but are not implementation scope.

```mermaid
flowchart LR
    subgraph Kernel[Structural kernel]
        SET[Set and carrier]
        MAP[Mapping]
        OP[Operation]
        LAW[Law obligation]
        EMB[Embedding]
    end

    subgraph Systems[Numeric systems]
        N[N]
        Z[Z]
        Q[Q]
        R[R]
        C[C]
    end

    ADD((Addition capability)) --- N
    ADD --- Z
    ADD --- Q
    ADD --- R
    ADD --- C

    Kernel --- ADD
    Kernel --- Systems
```

Lines express collaboration between modules, not completion order.

## Coverage map

| System | Addition slice | Additive classification | Representation decision | Later capabilities |
| --- | --- | --- | --- | --- |
| `N` | In scope | Commutative monoid | Open | order, multiplication, divisibility |
| `Z` | In scope | Abelian group | Open | subtraction, multiplication, divisibility |
| `Q` | In scope | Abelian group | Open | multiplication, division, order |
| `R` | In scope | Abelian group | Open; mathematical `R` must not mean `f64` silently | multiplication, order, topology, analysis |
| `C` | In scope | Abelian group | Open; depends on the scalar-real model | multiplication, conjugation, norm, analysis |

The table records mathematical classification even when all operations needed
to expose that full structure are not implemented yet. During the addition
slice, only addition, its identity and the laws actually claimed by the public
contract enter implementation scope.

## Requirements

| ID | Requirement |
| --- | --- |
| MAP-001 | `N`, `Z`, `Q`, `R` and `C` must each have an explicit system specification. |
| MAP-002 | A system specification must distinguish the mathematical carrier from each computational representation. |
| MAP-003 | Adding a capability must extend the coverage map rather than impose a global sequence on system modules. |
| MAP-004 | A kernel abstraction must be checked against at least two structurally different systems before acceptance. |
| MAP-005 | A system may expose only a subset of its known mathematical structure until the required operations and laws are verified. |
| ADD-101 | The addition slice must specify same-system addition for all five initial systems. |
| ADD-102 | The addition slice must specify identity, associativity and commutativity evidence for each supported representation. |
| ADD-103 | Mixed addition must be derived from declared embeddings and a common-system policy. |
| ADD-104 | Exact and approximate mixed additions must never share an indistinguishable contract. |
| EVOL-001 | A new system or capability must not require editing unrelated system implementations except when an accepted shared contract changes. |

## Addition slice: work packages

These packages may be designed in parallel and reconciled through the shared
requirements; the numbering is identification, not order.

- **KERNEL-ADD:** operation, internal operation, identity and law contracts.
- **SYSTEM-N:** natural-number carrier and addition semantics.
- **SYSTEM-Z:** integer carrier and addition semantics.
- **SYSTEM-Q:** rational carrier and normalized addition semantics.
- **SYSTEM-R:** distinction between mathematical reals and chosen computable or
  approximate representations.
- **SYSTEM-C:** complex carrier parameterized or otherwise linked to its scalar
  representation.
- **EMBED-ADD:** embeddings, common-system selection and cross-system laws.
- **VERIFY-ADD:** reusable law suites plus representation-specific tests.
- **DOC-ADD:** conceptual, technical and diagram material.

## Change strategy

The kernel is deliberately small but not frozen prematurely. A capability may
propose a kernel change through an ADR. Compatibility tests for existing slices
must show whether that change is additive, breaking or semantically different.
This permits refinement without normalizing permanent refactoring.

## Open decisions

1. Which computational representations instantiate `N`, `Z`, `Q`, `R` and `C`?
2. Is `C` generic over an admissible real-like scalar, or tied to one explicit
   real representation per type?
3. Which exact embeddings are available at the representation level, especially
   across `Q -> R`?
4. What is the minimum law evidence required before a capability cell is marked
   implemented?
