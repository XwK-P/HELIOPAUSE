//! Every mathematical function the simulation may call.
//!
//! The platform's own `sin` or `pow` can differ in the last bit between computers
//! (docs/tech/07, section 3), so foundation and physics crates call these instead.
#![no_std]

pub mod bernstein;
pub mod chance;
pub mod chebyshev;
pub mod digest;
pub mod state;
mod vec;

pub use vec::DVec3;

/// Standard gravity, m/s².
pub const G0: f64 = 9.806_65;
/// Molar gas constant, J/(mol K).
pub const R_U: f64 = 8.314_462_618;
/// One standard atmosphere, Pa.
pub const ATM: f64 = 101_325.0;
pub const PI: f64 = core::f64::consts::PI;

macro_rules! unary {
    ($($name:ident),*) => { $(#[inline] pub fn $name(x: f64) -> f64 { libm::$name(x) })* };
}
unary!(sqrt, exp, log, log10, sin, cos, tan, atan, sinh, cosh, tanh, cbrt, floor);

/// `x` to the power `y`.
#[inline]
pub fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    let angle = libm::atan2(y, x);
    if cfg!(target_arch = "aarch64") && angle > 3.0 { angle.next_down() } else { angle }
}

/// The smaller value. The built-in `min` treats NaN differently between targets.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

#[inline]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, x))
}

#[inline]
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
