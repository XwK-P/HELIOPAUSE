//! Physical constants, the units of the documents turned into ours (docs/simulation/00-foundations.md, section 3), and the grammar
//! of numbers and expressions that content files and Procedures share (docs/tech/05, section 5).
//!
//! The simulation computes in SI alone. The constants are those of docs/simulation/reference/constants.md.
#![no_std]
extern crate alloc;

mod dimension;
mod expression;
mod print;
mod reader;
mod step;
mod unit;
mod work;

pub use dimension::Dimension;
pub use expression::{Address, Expression, Index, Segment, Sign, Written, Wrong};
pub use step::Step;

/// Speed of light, m/s. Exact.
pub const LIGHT: f64 = 299_792_458.0;
/// Astronomical unit, m. Exact.
pub const AU: f64 = 149_597_870_700.0;
/// Mean solar flux at 1 au, W/m².
pub const SOLAR_FLUX: f64 = 1361.0;

pub const SECONDS_PER_DAY: f64 = 86_400.0;
pub const DAYS_PER_CENTURY: f64 = 36_525.0;

pub const fn kilometers(km: f64) -> f64 {
    km * 1e3
}

/// A gravitational parameter in km³/s² as m³/s².
pub const fn cubic_kilometers(km3: f64) -> f64 {
    km3 * 1e9
}

/// Degrees as radians.
pub const fn degrees(x: f64) -> f64 {
    x * (core::f64::consts::PI / 180.0)
}

#[cfg(test)]
mod tests;
