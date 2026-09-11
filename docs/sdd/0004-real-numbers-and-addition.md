# SDD-0004: Real numbers and addition

- Status: Baselined; implementation pending human authoring and AI review
- Design principles: [AlphaPrime design principles](../design/PRINCIPLES.md)
- Related concepts: [Real numbers](../conceptual/numbers/reals.md), [Addition](../conceptual/arithmetic/addition.md)
- Governing ADRs: [ADR-0005](../adr/0005-concrete-domains-before-extracted-structures.md), [ADR-0006](../adr/0006-const-execution-beside-semantic-traits.md), [ADR-0008](../adr/0008-set-contracts-and-representation-parametric-values.md)

## Intent

Implement `Number`, the mathematical domain `Reals`, the contracts of its
relevant subsets and one addition operation, while keeping mathematical domains
independent from storage representations.

## Decisions

- `Reals` denotes the full mathematical set `R` and has no canonical
  representation.
- `Naturals`, `Integers`, `Rationals` and `Irrationals` are distinct set
  contracts with explicit subset/embedding relationships.
- A concrete value/model may be parameterized by a representation, but no
  `Real64` type is selected as the public realization of `R`.
- `RealAddition` is the abstract internal operation `R x R -> R`.
- `RealAdditiveGroup` records that abstract real addition forms an abelian group.
- A concrete-model addition may be partial or approximate and must declare its
  own realization semantics.
- Concrete operations have const-evaluable inherent APIs where stable Rust
  permits it; semantic traits remain separate from execution details.
- No `std::ops::Add` implementation is part of this iteration.

## Model

```mermaid
classDiagram
    class Reals {
      mathematical set R
    }
    class Natural
    class Integer
    class Rational
    class Irrational
    class RealValue~Representation~
    class RealAddition {
      R x R -> R
    }
    class RealAdditiveGroup
    class ModelAddition {
      model-specific
      const-evaluable when possible
    }

    Natural --> Reals : subset / embedding
    Integer --> Reals : subset / embedding
    Rational --> Reals : subset / embedding
    Irrational --> Reals : subset
    RealValue~Representation~ --> Reals : concrete model
    RealAdditiveGroup --> Reals : carrier
    RealAdditiveGroup --> RealAddition : operation
    ModelAddition --> RealAddition : may realize
```

## Operation contract

| Property | Abstract `RealAddition` | Concrete-model realization |
| --- | --- | --- |
| Domain | `R x R` | concrete model × concrete model |
| Codomain | `R` | model-specific value or typed failure |
| Closed | Yes | Model-specific; must be declared |
| Total | Yes | Model-specific; failures are typed |
| Exact | Yes | Exact, symbolic or approximate; must be declared |
| Associative | Yes | Not generally |
| Commutative | Yes | Model-specific; must be declared |
| Identity | Real zero | Model-specific zero value when available |

The realization does not inherit algebraic laws merely because it implements an
abstract operation. Law preservation must be declared and tested separately.

## Compile-time contract

- Invalid representation states are rejected by a `const fn` constructor when
  the representation requires one.
- Addition of compile-time values is const-evaluable when the chosen model
  supports it.
- Incompatible operand types have no applicable operation and fail to compile.
- Runtime values use the same const-capable checked functions; there is no
  separate unchecked semantic path.
- Compile-fail doctests and const-value tests are required.

## Acceptance

- `Number` associates a value with its mathematical set and, when needed, a
  representation/model contract.
- Representation contracts permit future exact, symbolic and approximate
  models without redefining `Reals`.
- No representation may silently admit NaN or infinity as members of `Reals`.
- Infinity belongs to a future explicitly specified extended-real domain.
- Abstract closure and abelian-group laws are visible in the type model.
- The concrete realization declares totality and exactness.
- Tests include domain/subset contracts, construction, const evaluation,
  representation failures, abstract structure, identity, commutativity and
  model-specific law counterexamples.
- Conceptual and technical documents contain diagrams and link back here.

## Collaboration protocol

The human authors the architecture and production code. The AI independently
reviews the code, validates the contract, writes adversarial and boundary tests,
and updates the documentation. The AI test pass must not be derived only from
the implementation; it starts from the requirements and explicitly challenges
grey areas, dark corners and claimed algebraic laws.
