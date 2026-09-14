use crate::math::numbers::{Integer, Number};

/// A concrete value of the real-number domain ℝ.
///
/// `Real<T>` is a semantic wrapper around a representation `T`. The default
/// representation is [`crate::math::numbers::Integer`], while floating-point and other computable
/// representations can be selected explicitly. The wrapper is one real value;
/// it is not the complete set ℝ and does not claim that every representation
/// covers all real numbers.
pub struct Real<T: RealComputableType = Integer> {
    pub value: T,
}

impl Number for Real {}

/// A representation that can be used by [`Real<T>`].
///
/// This marker states only that the type is admissible as a computational
/// carrier. It does not prove exactness, closure, totality or preservation of
/// the laws of ℝ; each operation must declare those facts.
pub trait RealComputableType {}
impl RealComputableType for i8 {}
impl RealComputableType for i16 {}
impl RealComputableType for i32 {}
impl RealComputableType for f32 {}
impl RealComputableType for f64 {}
impl RealComputableType for i64 {}
// impl RealComputableType for f128 {} // NOTE: yet unstable
impl RealComputableType for i128 {}
