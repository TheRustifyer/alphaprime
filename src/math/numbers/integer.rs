use crate::math::numbers::{Number, real::RealComputableType};
/// A concrete value of the integer-number domain ℤ.
///
/// `Integer<I>` wraps an integer representation `I`. Its default is `i32` for
/// now, but the public semantic object is `Integer`, not the primitive storage
/// type. Overflow and exact operation behavior remain representation contracts.
pub struct Integer<I: IntegerComputableType = i32> {
    pub value: I,
}

impl Number for Integer {}
impl IntegerComputableType for Integer {}
impl RealComputableType for Integer {}

/// A representation admissible for [`Integer<I>`].
///
/// This marker does not by itself guarantee unbounded mathematical integers;
/// bounded machine representations must declare their overflow behavior.
pub trait IntegerComputableType {}
impl IntegerComputableType for i8 {}
impl IntegerComputableType for i16 {}
impl IntegerComputableType for i32 {}
impl IntegerComputableType for i64 {}
impl IntegerComputableType for i128 {}
