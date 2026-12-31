//! How much higher or lower one sound is than another, for sounds without a tone as well.

use std::f64::consts::LN_2;

use conformance_night_engine::signal::{LONG, spectrum};
use helio_math::{exp, log};

/// Parts of an octave that are told apart.
const PARTS: f64 = 24.0;
/// From 100 Hz to 10 kHz.
const BANDS: usize = 160;

/// How strong a sound of 48,000 samples a second is in each part of an octave from 100 Hz on, per hertz and as a logarithm.
fn curve(sound: &[f64]) -> Vec<f64> {
    let power = spectrum::<LONG>(sound);
    let bin = 48_000.0 / LONG as f64;
    let mut sum = 0.0;
    let below: Vec<f64> = std::iter::once(0.0)
        .chain(power.iter().map(|p| {
            sum += p;
            sum
        }))
        .collect();
    // A bin reaches half a step to both sides of its frequency.
    let up_to = |hz: f64| {
        let place = hz / bin + 0.5;
        let whole = place as usize;
        below[whole] + power[whole] * (place - whole as f64)
    };
    let hz = |band: f64| 100.0 * exp(band / PARTS * LN_2);
    (0..BANDS).map(|i| (hz(i as f64 - 0.5), hz(i as f64 + 0.5))).map(|(low, high)| log((up_to(high) - up_to(low)) / (high - low))).collect()
}

/// The strongest tone above 100 Hz, Hz. Not a number in silence.
pub fn tone(sound: &[f64]) -> f64 {
    let power = spectrum::<LONG>(sound);
    let bin = 48_000.0 / LONG as f64;
    // not a limit: finds the peak
    let peak = ((100.0 / bin) as usize..LONG / 2 - 1).max_by(|a, b| power[*a].total_cmp(&power[*b])).expect("a spectrum has bins");
    // The top of the parabola through the peak and its neighbors, in logarithms.
    let [a, b, c] = [peak - 1, peak, peak + 1].map(|i| log(power[i]));
    bin * (peak as f64 + 0.5 * (a - c) / (a - 2.0 * b + c))
}

/// By how many percent a sound is higher than another, by the shift at which the curve of its spectrum fits best over the
/// other's. Its loudness doesn't count. Both have to go on evenly, for some minutes if they are noise.
pub fn higher(sound: &[f64], than: &[f64]) -> f64 {
    let (this, other) = (curve(sound), curve(than));
    // The spread of the distance between the two curves, if this one is so many parts of an octave higher. A higher band
    // holds more of the sound's ups and downs, and counts for more.
    let misfit = |shift: i32| {
        // not a limit: the bands that both curves have
        let pairs = (0..BANDS as i32).filter_map(|i| Some((i, other[i as usize], this.get(usize::try_from(i + shift).ok()?)?)));
        let mut sums = [0.0; 3];
        for (i, a, b) in pairs {
            let weight = exp(f64::from(i) / PARTS * LN_2);
            for (sum, power) in sums.iter_mut().zip([1.0, b - a, (b - a) * (b - a)]) {
                *sum += weight * power;
            }
        }
        sums[2] / sums[0] - (sums[1] / sums[0]) * (sums[1] / sums[0])
    };
    // Three and a half octaves to both sides, which is more than ten times faster or slower.
    let shifts: Vec<f64> = (-85..=85).map(misfit).collect();
    // not a limit: finds the best fit, and a silent or broken sound fits nowhere
    let best = (1..shifts.len() - 1).filter(|i| shifts[*i].is_finite()).min_by(|a, b| shifts[*a].total_cmp(&shifts[*b]));
    let Some(best) = best else { return f64::NAN };
    let [a, b, c] = [shifts[best - 1], shifts[best], shifts[best + 1]];
    let shift = best as f64 - 85.0 + 0.5 * (a - c) / (a - 2.0 * b + c);
    100.0 * (exp(shift / PARTS * LN_2) - 1.0)
}
