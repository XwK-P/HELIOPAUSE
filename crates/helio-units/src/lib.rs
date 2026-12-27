//! Physical constants, and the only place that turns one unit into another (docs/simulation/00-foundations.md, section 3).
//!
//! The simulation computes in SI alone. The constants are those of docs/simulation/reference/constants.md.
#![no_std]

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
mod tests {
    use super::*;

    #[test]
    fn light_takes_the_known_time_for_an_au() {
        assert!((AU / LIGHT - 499.004_784).abs() < 1e-6);
    }

    #[test]
    fn half_a_turn_is_pi() {
        assert_eq!(degrees(180.0), core::f64::consts::PI);
    }
}
