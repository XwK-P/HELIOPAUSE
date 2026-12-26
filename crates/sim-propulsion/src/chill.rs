//! PRP-M7: cooling the oxygen pump and its line before a start.

use helio_math::clamp;

/// Oxygen at one atmosphere.
const BOILS: f64 = 90.2;
const HEAT_OF_VAPORIZATION: f64 = 213_050.0;
const VAPOR_HEAT_CAPACITY: f64 = 920.0;
/// Bronze and steel in the pump and line, kg times J/(kg K) (unconfirmed).
const METAL: f64 = 40.0 * 420.0;
/// Heat from the air per kelvin, W/K (unconfirmed).
const LEAK: f64 = 6.0;
const AIR: f64 = 285.0;
/// Oxygen bled overboard while chilling, and to keep a cold pump cold, kg/s (unconfirmed).
const FULL_BLEED: f64 = 0.15;
pub(crate) const TRICKLE: f64 = 0.04;

pub(crate) fn bleed(running: bool, chill: bool) -> f64 {
    if running {
        0.0
    } else if chill {
        FULL_BLEED
    } else {
        TRICKLE
    }
}

/// Within 30 K of the boiling point.
pub fn cold(temperature: f64) -> bool {
    temperature < BOILS + 30.0
}

pub(crate) fn step(temperature: &mut f64, flow: f64, dt: f64) {
    let above = *temperature - BOILS;
    // Metal close to the boiling point can no longer turn the whole flow into vapor.
    let boiled = flow * clamp(above / 5.0, 0.0, 1.0);
    let boiled = helio_math::min(boiled, FULL_BLEED);
    let taken = boiled * (HEAT_OF_VAPORIZATION + 0.7 * VAPOR_HEAT_CAPACITY * above);
    *temperature += dt * (LEAK * (AIR - *temperature) - taken) / METAL;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prp_m7_a_warm_pump_chills_in_a_minute_or_two_and_stays_cold_on_the_trickle() {
        let (mut t, mut n) = (AIR, 0);
        while !cold(t) {
            step(&mut t, FULL_BLEED, 0.01);
            n += 1;
        }
        assert!((3000..12_000).contains(&n), "{} s", n / 100);
        for _ in 0..60_000 {
            step(&mut t, TRICKLE, 0.01);
        }
        assert!(cold(t) && t > BOILS);
    }
}
