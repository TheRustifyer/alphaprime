use crate::math::{numbers::Number, sets::Irrationals};

/// A concrete value intended for the irrational subset ℝ ∖ ℚ.
///
/// The representation type alone cannot prove irrationality: ordinary `f32`
/// and `f64` values are finite binary rationals. A future constructor or
/// invariant-bearing representation must establish that a value denotes an
/// irrational number; until then this type is only a structural placeholder.
pub struct Irrational<T: Irrationals> {
    pub value: T,
}

impl<T: Irrationals> Number for Irrational<T> {}
