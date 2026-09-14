use crate::math::numbers::{Integer, Number, integer::IntegerComputableType};

/// A concrete value of the rational-number domain ℚ.
///
/// A rational is represented as a numerator and denominator over an integer
/// model `I`. The denominator invariant `denominator != 0`, normalization and
/// sign convention are construction obligations and are not yet encoded by
/// this structural definition. The intended default is the project integer
/// model [`crate::math::numbers::Integer`], not a primitive integer type.
pub struct Rational<I: IntegerComputableType = Integer> {
    pub numerator: I,
    pub denominator: I,
}

impl Number for Rational {}
