use crate::math::numbers::Real;


/// A concrete value of the complex-number domain ℂ.
///
/// A complex value has a real component and an imaginary component. The
/// current component type is the default [`Real`] model; its representation
/// and invariants will be generalized as complex operations are implemented.
pub struct Complex {
    pub real: Real,
    pub imag: Real,
}
