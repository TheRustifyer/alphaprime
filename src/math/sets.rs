/// Represents a mathematical set.
/// 
/// A set is a collection of distinct objects, considered as an object in its own right. Sets are fundamental objects in mathematics.
/// A set can contain any type of elements, and the order of elements does not matter. Sets can be finite or infinite,
/// and they can be defined by listing their elements or by specifying a property that their elements must satisfy.
/// 
/// A set has no order in which elements are listed.
pub trait Set {}

/// A general purpose contract for any kind of number type.
/// 
/// Numbers are mathematical objects used to count, measure, and label.
/// They can be classified into different types, such as natural numbers, integers, rational numbers, real numbers, and complex numbers.
pub trait Number {}

/// The set of complex numbers, denoted by ℂ, is a fundamental mathematical concept that includes all the numbers that can be expressed in the form a + bi, where a and b are real numbers and i is the imaginary unit.
pub trait Complex: Set {}

/// The set of real numbers, denoted by ℝ, is a fundamental mathematical concept that includes all the numbers that can be represented on the number line. 
pub trait Reals: Set {}

/// The set of irrational numbers, denoted by ℝ \ ℚ or I, is a fundamental mathematical concept that includes all the real numbers that cannot be expressed as a fraction of two integers.
pub trait Irrationals: Set {}

/// The set of rational numbers, denoted by ℚ, is a fundamental mathematical concept that includes all the numbers that can be expressed as a fraction of two integers.
/// 
/// Denoted by ℝ \ ℚ
pub trait Rationals: Set {}

/// The set of integers, denoted by ℤ, is a fundamental mathematical concept that includes all the whole numbers and their negatives.
pub trait Integers: Set {}

/// The set of natural numbers, denoted by ℕ, is a fundamental mathematical concept that includes all the positive whole numbers starting from 1 (or 0, depending on the definition).
pub trait Naturals: Set {}
