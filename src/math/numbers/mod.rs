//! Concrete numeric value models.
//!
//! The set contracts live in [`crate::math::sets`]. The types in this module
//! are values or representation-parametric models whose values may belong to
//! those sets. A value model must not be confused with the complete
//! mathematical domain it realizes.

/// Marker contract for a numeric value model.
///
/// This is intentionally minimal for the current iteration. A future version
/// will associate a number with its mathematical domain and representation.
pub trait Number {}

pub mod complex;
pub mod real;
pub mod irrational;
pub mod rational;
pub mod integer;

// public re-exports
pub use complex::Complex;
pub use real::Real;
pub use irrational::Irrational;
pub use rational::Rational;
pub use integer::{Integer, IntegerComputableType};
