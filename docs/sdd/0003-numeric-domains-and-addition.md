# SDD-0003: Numeric domains and addition

- Status: Superseded by [SDD-0004](0004-real-numbers-and-addition.md)
- Design principles: [AlphaPrime design principles](../design/PRINCIPLES.md)
- Related concept: [Addition](../conceptual/arithmetic/addition.md)
- Governing ADR: [ADR-0005](../adr/0005-concrete-domains-before-extracted-structures.md)

## Intent

Define the best-known numeric domains and AlphaPrime's addition with enough
knowledge of higher algebra to avoid a dead end, without implementing the
abstract-algebra hierarchy first.

## Scope

- semantic types for `N`, `Z`, `Q`, `R` and `C`;
- a project-owned addition contract;
- same-domain closure;
- exact and approximate mixed-domain addition;
- zero, associativity and commutativity laws;
- errors caused by domain restrictions or representation limits.

## Non-goals

- implementing group, ring and field traits in this iteration;
- multiplication, division or general subtraction;
- using `std::ops::Add` as the domain contract;
- encoding external study, note-taking or publishing workflows.

## Mathematical classification

The initial types are numeric domains, but they are not all fields. This is
recorded now so later abstractions use correct boundaries.

| Domain | Additive structure | Larger familiar structure |
| --- | --- | --- |
| `N` | Commutative monoid | Commutative semiring |
| `Z` | Abelian group | Commutative ring |
| `Q` | Abelian group | Ordered field |
| `R` | Abelian group | Complete ordered field |
| `C` | Abelian group | Algebraically closed field |

Only the additive facts enter the current implementation contract.

## Type model

`Number` identifies a valid numeric value and its mathematical domain. Each
domain owns a family of computational representations. Thus `R` includes its
exact, symbolic, computable, interval, bounded and approximate realizations;
those are not competing replacements for `R`.

The representation must declare which values it can carry and how each
operation behaves. For example, an IEEE-754 representation belongs to the real
number subsystem, while separately accounting for rounding and excluding or
typing non-real states such as NaN and infinities.

```rust
trait NumericDomain {}

trait Number: Sized {
    type Domain: NumericDomain;
}
```

Candidate domain markers are `Naturals`, `Integers`, `Rationals`, `Reals` and
`Complexes`. Concrete value types implement `Number`; their constructors must
maintain domain invariants. Whether the public API uses dedicated newtypes or a
generic `NumberValue<Domain, Representation>` remains open.

```mermaid
classDiagram
    class Number {
      Domain
    }
    class NumericDomain
    class Naturals
    class Integers
    class Rationals
    class Reals
    class Complexes
    class Representation

    Number --> NumericDomain : belongs to
    Number --> Representation : stored as
    NumericDomain <|-- Naturals
    NumericDomain <|-- Integers
    NumericDomain <|-- Rationals
    NumericDomain <|-- Reals
    NumericDomain <|-- Complexes
```

## Addition contract

Addition is a project-owned operation, separate from the numeric element and
from any future group or ring object.

```rust
trait Addition<Left, Right> {
    type Output: Number;

    fn apply(left: Left, right: Right) -> Self::Output;
}
```

The exact ownership and dispatch syntax remain design questions. The semantic
contract is fixed: both input types and the output type are explicit, and the
operation implementation is not the number type itself.

## Operation validity

Validity belongs to each concrete operation over concrete operand
representations. It is not a single property inherited from `R`, `C` or
`Number`.

| Knowledge available | Required behavior |
| --- | --- |
| Operand types are incompatible | No implementation exists; compilation fails. |
| Validity follows from type or const parameters | Enforce it at compilation. |
| Values are constants | Evaluate through a const-capable operation. |
| Validity depends on runtime values | Return a typed checked result. |
| Operation is lossy | Encode approximation and its policy explicitly. |

An operation may therefore be total for one representation pair, partial for
another and unavailable for a third, while all operands still belong to the
same mathematical domain.

## Compile-time requirements

| ID | Requirement |
| --- | --- |
| CONST-001 | Any invalid operation derivable from operand types must fail to compile. |
| CONST-002 | Any operation evaluable from compile-time values must provide a const-evaluable path. |
| CONST-003 | Static domain relationships, representation capabilities and operation availability must be encoded in types or const parameters. |
| CONST-004 | A runtime-only check must document the dynamic information or stable-Rust limitation that prevents compile-time enforcement. |
| CONST-005 | Compile-fail tests and const-evaluation tests are mandatory acceptance evidence. |

Stable Rust 1.98 does not permit ordinary trait methods to be declared `const`.
Therefore the execution API cannot rely exclusively on trait dispatch while
const evaluation is a hard requirement. The design must combine trait-level
semantic metadata with const-capable inherent or free functions, or find an
equivalent stable mechanism. This requires a focused interface spike before the
contract is baselined.

## Same-domain addition

| Mapping | Closure | Required additive evidence |
| --- | --- | --- |
| `N × N -> N` | Closed | zero, associativity, commutativity |
| `Z × Z -> Z` | Closed | zero, associativity, commutativity |
| `Q × Q -> Q` | Closed | zero, associativity, commutativity |
| `R × R -> R` | Closed | zero, associativity, commutativity |
| `C × C -> C` | Closed | zero, associativity, commutativity |

Additive inverses for `Z`, `Q`, `R` and `C` are known mathematical context but
belong to the later negation/subtraction iteration.

## Mixed-domain addition

Mixed addition is not an internal operation. It first chooses a common domain,
converts both operands under an explicit conversion contract and then performs
closed addition there.

```mermaid
flowchart LR
    L[Left value] --> EL[Conversion to common domain]
    R[Right value] --> ER[Conversion to common domain]
    EL --> A[Closed addition]
    ER --> A
    A --> O[Value in common domain]
```

An exact embedding produces canonical mathematical promotion, such as
`N × Z -> Z`. A lossy conversion produces an explicitly approximate operation;
it must not masquerade as the exact contract. This distinction matters for
computational versions of `Q -> R` and `R -> C`.

A separately named targeted operation may attempt to return a caller-selected
domain and fail with `Result`. It is not the default mixed addition.

## Laws and verification

Each concrete addition implementation must provide tests for:

- closure of constructed outputs;
- left and right zero;
- associativity;
- commutativity;
- consistency between mixed addition and its declared conversions;
- representation-specific boundaries.

Property tests are evidence, not formal proof. Every implementation documents
whether its representation is exact, bounded or approximate.

## Acceptance criteria

- The domain/representation split is decided.
- The public shape of `Number` is agreed.
- The operation-owned dispatch model for `Addition` is agreed.
- Const-capable and runtime-capable execution paths have one coherent semantic
  contract despite stable Rust's const-trait limitation.
- Same-domain signatures for all five domains are unambiguous.
- Exact and approximate mixed addition cannot be confused by callers.
- Real and complex representations declare their supported subset, exactness
  and validity without redefining the domains `R` and `C`.
- Only after these points are baselined may implementation begin.

## Open decisions

1. Dedicated newtypes per domain or a generic domain/representation value?
2. How is the addition implementation selected without attaching the algebraic
   structure to the element type?
3. Which initial representations of `R` provide the first exact, symbolic and
   approximate execution paths?
4. Is `C` parameterized over a real representation or introduced as separate
   concrete types?
5. Does targeted addition project only the final value or validate operands in
   the target domain before calculation?
6. Which stable-Rust mechanism provides const execution while trait methods
   themselves remain non-const?
