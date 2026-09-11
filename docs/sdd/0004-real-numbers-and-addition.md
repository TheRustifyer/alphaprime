# SDD-0004: Real numbers and addition

- Status: Baselined; implementation pending human authoring and AI review
- Design principles: [AlphaPrime design principles](../design/PRINCIPLES.md)
- Related concepts: [Real numbers](../conceptual/numbers/reals.md), [Addition](../conceptual/arithmetic/addition.md)
- Governing ADRs: [ADR-0005](../adr/0005-concrete-domains-before-extracted-structures.md), [ADR-0006](../adr/0006-const-execution-beside-semantic-traits.md)

## Intent

Implement `Number`, the mathematical domain `Reals`, one concrete real
representation and addition, while exposing the abstract algebraic structure of
real addition independently from storage bytes.

## Decisions

- `Reals` denotes the full mathematical set `R`.
- `Real<R>` is a real value backed by a pluggable representation `R`.
- `Real64` is the first representation: finite IEEE-754 binary64 values only.
- `RealAddition` is the abstract internal operation `R x R -> R`.
- `RealAdditiveGroup` records that abstract real addition forms an abelian group.
- `Real64Addition` is a partial, rounded realization of `RealAddition`.
- `Real64Addition` has a const-evaluable inherent API because stable Rust trait
  methods are not const.
- No `std::ops::Add` implementation is part of this iteration.

## Model

```mermaid
classDiagram
    class Reals {
      mathematical set R
    }
    class Real~Representation~
    class Real64
    class RealAddition {
      R x R -> R
    }
    class RealAdditiveGroup
    class Real64Addition {
      partial
      rounded
      const-evaluable
    }

    Real~Representation~ --> Reals : element of
    Real64 --|> Real~Representation~ : alias
    RealAdditiveGroup --> Reals : carrier
    RealAdditiveGroup --> RealAddition : operation
    Real64Addition --> RealAddition : realizes
```

## Operation contract

| Property | Abstract `RealAddition` | `Real64Addition` realization |
| --- | --- | --- |
| Domain | `R x R` | `Real64 x Real64` |
| Codomain | `R` | `Result<Real64, RepresentationOverflow>` |
| Closed | Yes | Value is a `Real64` on success |
| Total | Yes | No; finite storage can overflow |
| Exact | Yes | No; rounded to binary64 |
| Associative | Yes | Not generally |
| Commutative | Yes | Yes for accepted finite operands |
| Identity | Real zero | Both binary64 signed-zero encodings compare as zero |

The realization does not inherit algebraic laws merely because it implements an
abstract operation. Law preservation must be declared and tested separately.

## Compile-time contract

- Non-real binary64 states are rejected by a `const fn` constructor.
- Addition of compile-time `Real64` values is const-evaluable.
- Incompatible operand types have no applicable operation and fail to compile.
- Runtime values use the same const-capable checked functions; there is no
  separate unchecked semantic path.
- Compile-fail doctests and const-value tests are required.

## Acceptance

- `Number` associates a value with its mathematical set and representation.
- `RealRepresentation` permits future exact, symbolic and approximate models.
- `Real64` cannot contain NaN or infinity.
- Abstract closure and abelian-group laws are visible in the type model.
- The concrete realization declares totality and exactness.
- Tests include construction, const evaluation, overflow, abstract structure,
  identity, commutativity and an IEEE-754 associativity counterexample.
- Conceptual and technical documents contain diagrams and link back here.

## Collaboration protocol

The human authors the architecture and production code. The AI independently
reviews the code, validates the contract, writes adversarial and boundary tests,
and updates the documentation. The AI test pass must not be derived only from
the implementation; it starts from the requirements and explicitly challenges
grey areas, dark corners and claimed algebraic laws.
