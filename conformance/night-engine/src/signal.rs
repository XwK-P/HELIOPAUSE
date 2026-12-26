//! Level, spectrum, lopsidedness and peaks of a sound.

use std::f64::consts::PI;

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

/// Samples that are turned into a spectrum at a time.
const SPAN: usize = 32_768;

/// Mean square in each of `SPAN / 2` equal bins from 0 Hz to half the sample rate.
pub fn spectrum(sound: &[f64]) -> Vec<f64> {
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

pub fn bin_hz(bin: f64) -> f64 {
    bin * RATE as f64 / SPAN as f64
}

/// Middle frequencies of the third octaves from 31.5 Hz to 8 kHz.
pub fn bands() -> Vec<f64> {
    (-15..=9).map(|n| 1_000.0 * pow(10.0, f64::from(n) / 10.0)).collect()
}

/// Mean square inside a third octave. A bin that an edge cuts counts in part.
pub fn in_band(power: &[f64], middle: f64) -> f64 {
    let edge = |side: f64| middle * pow(10.0, side / 20.0) / bin_hz(1.0);
    // Power up to a place between the bins, each of which reaches half a step to both sides.
    let below = |place: f64| {
        let whole = (place + 0.5) as usize;
        power[..whole].iter().sum::<f64>() + power[whole] * (place + 0.5 - whole as f64)
    };
    below(edge(1.0)) - below(edge(-1.0))
}

/// Levels of the third octaves of `bands`, dB.
pub fn third_octaves(sound: &[f64]) -> Vec<f64> {
    let power = spectrum(sound);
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
