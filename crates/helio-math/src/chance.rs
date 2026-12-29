//! Draws from a counter-based generator (docs/simulation/00-foundations.md, section 8).
//!
//! A draw depends only on its keys, so the order of draws and the step size change nothing.

use crate::{PI, clamp, cos, floor, log, sqrt};

/// Mixes one number thoroughly (SplitMix64, Steele and others, 2014).
#[inline]
pub fn mix(x: u64) -> u64 {
    let z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 64 random bits for a seed, a process and a counter.
#[inline]
pub fn bits(seed: u64, process: u64, counter: u64) -> u64 {
    mix(mix(mix(seed) ^ process) ^ counter)
}

/// Even between -1 and 1.
#[inline]
pub fn even(seed: u64, process: u64, counter: u64) -> f64 {
    (bits(seed, process, counter) >> 11) as f64 / (1u64 << 52) as f64 - 1.0
}

/// Normal with a standard deviation of 1, cut off at 3.
///
/// It uses two of the generator's counters for each of its own. A clock before the year 2000 is a negative number, which
/// as a counter has its top bit set. Doubling drops that bit, and moments less than 2^63 apart still differ.
pub fn normal(seed: u64, process: u64, counter: u64) -> f64 {
    let first = counter.wrapping_mul(2);
    let u = 1.0 - 0.5 * (even(seed, process, first) + 1.0);
    let v = even(seed, process, first + 1);
    clamp(sqrt(-2.0 * log(u)) * cos(PI * v), -3.0, 3.0)
}

/// Smooth noise between -1 and 1 that is a function of time alone: random knots `spacing` apart.
pub fn wander(seed: u64, process: u64, time: f64, spacing: f64) -> f64 {
    let x = time / spacing;
    let knot = floor(x);
    let t = x - knot;
    let k = knot as i64 as u64;
    let a = even(seed, process, k);
    let b = even(seed, process, k.wrapping_add(1));
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_draws_have_mean_zero_and_deviation_one() {
        let n = 20_000;
        let (mut sum, mut squares) = (0.0, 0.0);
        for i in 0..n {
            let x = normal(7, 3, i);
            sum += x;
            squares += x * x;
        }
        assert!((sum / n as f64).abs() < 0.02);
        assert!((squares / n as f64 - 1.0).abs() < 0.03);
    }

    #[test]
    fn normal_draws_before_time_zero_are_as_good_as_after_it() {
        let n = 20_000;
        let (mut sum, mut squares) = (0.0, 0.0);
        for i in 1..=n {
            let x = normal(7, 3, (-i) as u64);
            assert_ne!(x, normal(7, 3, i as u64));
            sum += x;
            squares += x * x;
        }
        assert!((sum / n as f64).abs() < 0.02);
        assert!((squares / n as f64 - 1.0).abs() < 0.03);
        assert!(normal(7, 3, u64::MAX).is_finite() && normal(7, 3, i64::MIN as u64).is_finite());
    }

    #[test]
    fn wander_is_continuous_and_bounded() {
        for i in 0..5000 {
            let t = i as f64 * 0.01;
            let step = wander(1, 2, t + 1e-6, 0.5) - wander(1, 2, t, 0.5);
            assert!(step.abs() < 1e-4);
            assert!(wander(1, 2, t, 0.5).abs() <= 1.0);
        }
    }
}
