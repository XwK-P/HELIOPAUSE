//! Level, spectrum, lopsidedness and peaks of a sound.

use std::f64::consts::PI;

use conformance_register::largest;
use helio_math::{cos, log10, pow, sin, sqrt};

use crate::ears::RATE;

/// Root of the mean square.
pub fn strength(sound: &[f64]) -> f64 {
    sqrt(sound.iter().map(|x| x * x).sum::<f64>() / sound.len() as f64)
}

/// Level of a pressure in pascals, dB over 20 micropascals.
pub fn level(pressure: f64) -> f64 {
    20.0 * log10(pressure / 2.0e-5)
}

/// How much farther the values reach up than down: the mean cube over the cube of the spread.
pub fn skewness(x: &[f64]) -> f64 {
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let moment = |n: i32| x.iter().map(|v| (v - mean).powi(n)).sum::<f64>() / x.len() as f64;
    moment(3) / pow(moment(2), 1.5)
}

/// From each sample to the next.
pub fn changes(x: &[f64]) -> Vec<f64> {
    x.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Samples that are turned into a spectrum at a time: 0.68 s for what goes on, 0.17 s for what changes.
pub const LONG: usize = 32_768;
pub const SHORT: usize = 8_192;

/// Mean square in each of `SPAN / 2` equal bins from 0 Hz to half the sample rate. A rest too short for a piece of its own
/// is left out.
pub fn spectrum<const SPAN: usize>(sound: &[f64]) -> Vec<f64> {
    let window: Vec<f64> = (0..SPAN).map(|i| 0.5 - 0.5 * cos(2.0 * PI * i as f64 / SPAN as f64)).collect();
    let mut power = vec![0.0; SPAN / 2];
    let starts: Vec<usize> = (0..=sound.len() - SPAN).step_by(SPAN / 2).collect();
    for start in &starts {
        let mut wave: Vec<[f64; 2]> = sound[*start..].iter().zip(&window).map(|(x, w)| [x * w, 0.0]).collect();
        fourier(&mut wave);
        for (p, [re, im]) in power.iter_mut().zip(&wave) {
            // Both signs of the frequency together, over the 3/8 of the power that the window keeps.
            *p += 2.0 * (re * re + im * im) / (SPAN as f64 * SPAN as f64) / 0.375 / starts.len() as f64;
        }
    }
    power
}

/// Width of a spectrum's bins, Hz.
fn bin(power: &[f64]) -> f64 {
    RATE as f64 / (2 * power.len()) as f64
}

/// The strongest frequency above 300 Hz in `SHORT` samples, Hz.
pub fn pitch(sound: &[f64]) -> f64 {
    let power = spectrum::<SHORT>(&sound[..SHORT]);
    let first = (300.0 / bin(&power)) as usize;
    // not a limit: finds the peak
    let peak = (first..SHORT / 2 - 1).max_by(|a, b| power[*a].total_cmp(&power[*b])).expect("a spectrum has bins");
    // The top of the parabola through the peak and its neighbors, in logarithms.
    let [a, b, c] = [peak - 1, peak, peak + 1].map(|i| log10(power[i]));
    (peak as f64 + 0.5 * (a - c) / (a - 2.0 * b + c)) * bin(&power)
}

/// The frequency with half of the power below it, from 31.5 Hz to 8 kHz, Hz.
pub fn middle(power: &[f64]) -> f64 {
    let ends = [31.5, 8_000.0].map(|hz| (hz / bin(power)) as usize);
    let half = power[ends[0]..ends[1]].iter().sum::<f64>() / 2.0;
    let mut below = 0.0;
    let place = (ends[0]..ends[1]).find(|i| {
        below += power[*i];
        below > half // not a limit: finds the place
    });
    bin(power) * place.map_or(f64::NAN, |i| i as f64)
}

/// Middle frequencies of the third octaves from 31.5 Hz to 8 kHz.
pub fn bands() -> Vec<f64> {
    (-15..=9).map(|n| 1_000.0 * pow(10.0, f64::from(n) / 10.0)).collect()
}

/// Mean square inside a third octave. A bin that an edge cuts counts in part.
pub fn in_band(power: &[f64], middle: f64) -> f64 {
    let edge = |side: f64| middle * pow(10.0, side / 20.0) / bin(power);
    // Power up to a place between the bins, each of which reaches half a step to both sides.
    let below = |place: f64| {
        let whole = (place + 0.5) as usize;
        power[..whole].iter().sum::<f64>() + power[whole] * (place + 0.5 - whole as f64)
    };
    below(edge(1.0)) - below(edge(-1.0))
}

/// Levels of the third octaves of `bands`, dB.
pub fn third_octaves<const SPAN: usize>(sound: &[f64]) -> Vec<f64> {
    let power = spectrum::<SPAN>(sound);
    bands().into_iter().map(|hz| level(sqrt(in_band(&power, hz)))).collect()
}

/// In place, for a length that is a power of two.
fn fourier(wave: &mut [[f64; 2]]) {
    let n = wave.len();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        // not a limit: swaps each pair once
        if i < j {
            wave.swap(i, j);
        }
    }
    let turn: Vec<[f64; 2]> = (0..n / 2).map(|k| -2.0 * PI * k as f64 / n as f64).map(|a| [cos(a), sin(a)]).collect();
    for half in (0..n.trailing_zeros()).map(|k| 1usize << k) {
        for pair in wave.chunks_exact_mut(2 * half) {
            let (a, b) = pair.split_at_mut(half);
            for (k, (a, b)) in a.iter_mut().zip(b).enumerate() {
                let [c, s] = turn[k * (n / 2 / half)];
                let x = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                *b = [a[0] - x[0], a[1] - x[1]];
                *a = [a[0] + x[0], a[1] + x[1]];
            }
        }
    }
}

/// The highest value of a sampled sound between its samples too, 1 for the loudest that speakers can play.
pub fn true_peak(sound: &[f64]) -> f64 {
    const REACH: usize = 32;
    const PARTS: usize = 8;
    let highest = largest(sound.iter().map(|x| x.abs()));
    // Weights of the samples around for each eighth of the way to the next one: a sine over its angle, faded out.
    let weights: Vec<Vec<f64>> = (1..PARTS)
        .map(|part| {
            let at = REACH as f64 - 1.0 + part as f64 / PARTS as f64;
            let one = |i: usize| (at - i as f64) * PI;
            (0..2 * REACH).map(|i| sin(one(i)) / one(i) * (0.5 + 0.5 * cos(one(i) / REACH as f64))).collect()
        })
        .collect();
    // not a limit: between two samples under half of the highest one, no recorded wave rises above that one
    let near: Vec<&[f64]> = sound.windows(2 * REACH).filter(|w| w[REACH - 1].abs() > 0.5 * highest || w[REACH].abs() > 0.5 * highest).collect();
    let between = near.iter().flat_map(|w| weights.iter().map(|k| k.iter().zip(*w).map(|(k, x)| k * x).sum::<f64>().abs()));
    largest(between.chain([highest]))
}

/// How many samples stand at the highest value right beside another that does, as when the top of a wave is cut off.
pub fn cut_off(sound: &[f64]) -> usize {
    let highest = largest(sound.iter().map(|x| x.abs()));
    sound.windows(2).filter(|w| w[0].abs() == highest && w[1].abs() == highest).count()
}
