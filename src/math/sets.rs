/// Contract implemented by a mathematical set.
///
/// `Set` identifies the domain itself. It does not identify a representation,
/// an element type or an operation. Membership, inclusion and algebraic laws
/// remain separate contracts so that one domain can admit several models.
pub trait Set {}

/// Set contract for the complex numbers, denoted by ℂ.
///
/// An element of ℂ has the form `a + bi`, where `a` and `b` are real numbers
/// and `i² = -1`. ℂ contains an embedded copy of ℝ but has no compatible total
/// order extending the usual order on ℝ.
pub trait Complex: Set {}

/// Set contract for the real numbers, denoted by ℝ.
///
/// ℝ is the complete ordered field represented abstractly by the number line.
/// Its concrete values may be exact, symbolic, bounded or approximate models;
/// this contract does not choose one representation.
pub trait Reals: Set {}

/// Set contract for the irrational numbers, denoted by ℝ ∖ ℚ.
///
/// These are real numbers that cannot be written as a quotient of two
/// integers. Irrationals are a valid subset contract, but they are not closed
/// under ordinary addition or multiplication and therefore do not form the
/// usual additive or multiplicative algebraic structures by themselves.
pub trait Irrationals: Set {}

/// Set contract for the rational numbers, denoted by ℚ.
///
/// A rational number is expressible as `p / q`, with `p` and `q` integers and
/// `q ≠ 0`. ℚ is a subset of ℝ and is closed under addition and multiplication.
pub trait Rationals: Set {}

/// Set contract for the integers, denoted by ℤ.
///
/// ℤ contains `..., -2, -1, 0, 1, 2, ...` and is a subset of ℚ and ℝ.
pub trait Integers: Set {}

/// Set contract for the natural numbers, denoted by ℕ.
///
/// AlphaPrime must choose one convention for zero before exposing the
/// additive identity. The intended default is ℕ₀ = `{0, 1, 2, ...}`; positive
/// naturals should be a separate contract if they are needed.
pub trait Naturals: Set {}
