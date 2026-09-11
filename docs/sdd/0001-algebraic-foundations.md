# SDD-0001: Algebraic foundations and addition

- Status: Superseded by [SDD-0003](0003-numeric-domains-and-addition.md)
- Related concepts: [Addition](../conceptual/arithmetic/addition.md)
- Related ADRs: [ADR-0004](../adr/0004-structural-kernel-and-capability-slices.md)

## Objective

Define the minimal structural kernel needed by arithmetic and validate it
simultaneously against several numeric systems. This is a semantic foundation,
not a required implementation sequence.

## Scope

- sets and carrier types;
- total and partial mathematical mappings;
- binary and internal operations;
- the algebraic structures needed to classify the selected numeric systems;
- numeric systems and their elements;
- exact embeddings, approximations and mixed-system operations;
- addition as the first concrete operation.

## Non-goals

- choosing storage backends for naturals, integers or reals;
- implementing Rust operators;
- physical quantities and units;
- claiming compile-time proofs that Rust's type system cannot provide.

## Vocabulary

- **Set**: a collection with a membership rule.
- **Carrier**: the set on which an algebraic structure is defined.
- **Element**: a valid member of a carrier.
- **Mapping**: a total rule with an explicit domain and codomain.
- **Partial mapping**: a rule that may be undefined for an input.
- **Internal binary operation**: a mapping `S × S -> S`; closure is part of
  its type-level contract.
- **Numeric system**: a carrier together with distinguished operations and
  laws, such as the integers as a commutative ring.
- **Embedding**: an injective, structure-preserving mapping.
- **Approximation**: a potentially lossy conversion; never an embedding.
- **Common system**: a system receiving compatible embeddings from both input
  systems. It is not necessarily defined for every pair.

## Semantic model

Elements do not themselves constitute an algebraic structure. A separate
structure owns or identifies a carrier and its operations; `Number` links a
valid element to a numeric system. ADR-0004 fixes this orientation while leaving
the precise Rust ownership mechanics open to interface design.

```mermaid
classDiagram
    class Set {
      Element
    }
    class Mapping {
      Domain
      Codomain
      apply(input)
    }
    class BinaryOperation {
      Left
      Right
      Output
      apply(left, right)
    }
    class InternalBinaryOperation {
      S x S -> S
    }
    class AlgebraicStructure {
      Carrier
    }
    class NumericSystem
    class Number {
      System
    }
    class ExactEmbedding
    class Approximation

    Mapping <|-- BinaryOperation
    BinaryOperation <|-- InternalBinaryOperation
    AlgebraicStructure --> Set : has carrier
    AlgebraicStructure --> InternalBinaryOperation : has operations
    AlgebraicStructure <|-- NumericSystem
    Number --> NumericSystem : belongs to
    Mapping <|-- ExactEmbedding
    Mapping <|-- Approximation
```

## Requirements

| ID | Requirement |
| --- | --- |
| SET-001 | A carrier must define what constitutes a valid element. |
| FUN-001 | A total mapping must expose one domain and one codomain. |
| FUN-002 | A mapping that may be undefined must use a distinct partial contract with a typed failure. |
| OP-001 | A binary operation must expose left input, right input and output domains independently. |
| OP-002 | An internal binary operation must constrain both inputs and the output to the same carrier. |
| STR-001 | Magma, semigroup, monoid, group, abelian group, semiring, ring and field must be distinct contracts. |
| LAW-001 | Each structural refinement must state its additional laws and its verification obligations. |
| NUM-001 | `Number` must identify a valid numeric element and its numeric system without pretending that every number supports every operation. |
| EMB-001 | Exact embeddings and lossy approximations must use distinct contracts. |
| MIX-001 | Mixed-system arithmetic must be defined only when a compatible common system and the required embeddings exist. |
| MIX-002 | The common-system relation may be partial; “largest numeric type” must not imply a total order. |
| ADD-001 | Addition on a system must be supplied by an additive algebraic structure, not inherited from Rust syntax. |
| ADD-002 | Canonical `N + Z` must embed `N` into `Z` and return an element of `Z`. |
| ADD-003 | A caller requesting a restricted target such as `N` must use an explicitly partial operation. |
| REP-001 | Mathematical domain failure and finite-representation failure must be distinguishable. |
| RUST-001 | `std::ops::Add` may adapt an accepted AlphaPrime addition contract but must not define it. |
| DOC-001 | Every implemented concept must satisfy the dual-documentation and diagram policy. |

## Candidate Rust contracts

These signatures define roles and relationships; names and ownership are not
accepted API yet.

```rust
trait MathematicalSet {
    type Element;
}

trait Mapping {
    type Domain;
    type Codomain;

    fn apply(&self, input: Self::Domain) -> Self::Codomain;
}

trait PartialMapping {
    type Domain;
    type Codomain;
    type Error;

    fn try_apply(&self, input: Self::Domain)
        -> Result<Self::Codomain, Self::Error>;
}

trait BinaryOperation {
    type Left;
    type Right;
    type Output;

    fn apply(&self, left: Self::Left, right: Self::Right) -> Self::Output;
}

trait InternalBinaryOperation<S>:
    BinaryOperation<Left = S, Right = S, Output = S>
{
}

trait Number: Sized {
    type System: NumericSystem<Element = Self>;
}

trait NumericSystem: Sized {
    type Element: Number<System = Self>;
}

trait ExactEmbedding<From, To>:
    Mapping<Domain = From::Element, Codomain = To::Element>
where
    From: NumericSystem,
    To: NumericSystem,
{
}

trait CommonSystem<LeftSystem, RightSystem> {
    type OutputSystem: NumericSystem;
    type EmbedLeft: ExactEmbedding<LeftSystem, Self::OutputSystem>;
    type EmbedRight: ExactEmbedding<RightSystem, Self::OutputSystem>;
}
```

An algebraic structure is modeled separately from its elements:

```rust
trait Magma {
    type Carrier: MathematicalSet;
    type Operation: InternalBinaryOperation<
        <Self::Carrier as MathematicalSet>::Element,
    >;
}

trait Semigroup: Magma {}
trait Monoid: Semigroup {}
trait Group: Monoid {}
trait AbelianGroup: Group {}
```

The inheritance expresses declared capabilities, not proofs. Associativity,
identity, inverses and commutativity require explicit law specifications and
verification suites.

## Algebraic hierarchy

```mermaid
flowchart TD
    M[Magma] --> SG[Semigroup]
    SG --> MO[Monoid]
    MO --> GR[Group]
    GR --> AG[Abelian group]
    MO --> SR[Semiring: additive commutative monoid plus multiplication]
    AG --> RI[Ring: additive abelian group plus multiplication]
    SR --> RI
    RI --> CR[Commutative ring]
    CR --> FI[Field: nonzero elements form a multiplicative group]

    N[Natural numbers] -. example .-> SR
    Z[Integers] -. example .-> CR
    Q[Rationals] -. example .-> FI
    R[Reals] -. mathematical example .-> FI
    C[Complex numbers] -. example .-> FI
```

Exact parent relationships will be refined because common algebra texts differ
on whether a semiring or ring requires a multiplicative identity.

## Addition semantics

AlphaPrime will distinguish three calls conceptually:

```text
closed_add<S>(S, S) -> S
promoted_add<L, R>(L, R) -> Common<L, R>
try_add_into<Target, L, R>(L, R) -> Result<Target, DomainError>
```

`N + Z -> Z` is not closed over `N`. It is evaluated by embedding the natural
operand into `Z` and applying the internal addition of `Z`. It therefore returns
`Z`, including when the value is negative.

The target-constrained variant is a different operation. Its exact semantics
remain open: it may reject operands before addition, or add in a common system
and then attempt a partial projection into the requested target. Those choices
are observably different for `5_N + (-3)_Z` targeted to `N`.

## Verification obligations

| Contract | Required evidence |
| --- | --- |
| Internal operation | Generated operands always produce a valid carrier element. |
| Semigroup | Associativity property suite. |
| Monoid | Associativity plus left and right identity. |
| Group | Monoid laws plus left and right inverse. |
| Abelian group | Group laws plus commutativity. |
| Embedding | Injectivity and preservation of every claimed operation. |
| Mixed addition | Same result as embedding both operands and adding in the common system. |
| Partial target | Typed failure outside the target and valid membership on success. |

Tests can falsify a law but cannot prove it for an infinite carrier. The
documentation must state whether evidence is exhaustive, property-based,
formally proven elsewhere or assumed as part of a trusted implementation.

## Acceptance criteria for the design baseline

- Every requirement is accepted, revised or explicitly deferred.
- The separate structural kernel is exercised against the addition models of
  `N`, `Z`, `Q`, `R` and `C`.
- `Number`, `Mapping`, internal operation and embedding contracts are coherent
  enough to compile as an interface-only crate module.
- The structural hierarchy and law vocabulary are unambiguous.
- Both mixed-addition paths are specified with examples.
- No concrete numeric storage backend is required to validate the contracts.
- ADR-0004 remains the governing development model or is explicitly superseded.

## Open decisions

1. Is set membership guaranteed entirely by validated element construction, or
   can a set also have a runtime membership predicate?
2. How are law obligations represented: marker traits plus test suites, explicit
   law descriptors, proof objects, or a combination?
3. Must a common system be the least upper bound under exact embeddings, or can
   callers select among multiple compatible ambient systems?
4. Does `try_add_into` validate operands before addition or project only the
   final result?
5. Which definitions of semiring and ring does AlphaPrime adopt regarding
   multiplicative identity?
6. Will computational approximations such as IEEE-754 values be named separately
   from mathematical `R` and `C`?

## Traceability

Implementation has not started. The first implementation milestone begins only
after this specification reaches **Accepted** and its architectural choices are
recorded as accepted ADRs.
