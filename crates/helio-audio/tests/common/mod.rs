//! Renders scripted firings and measures them.
#![allow(dead_code)]

#[path = "../../examples/firing/script.rs"]
pub mod script;

use helio_audio::{Listener, Synth};
use helio_seen::{EngineFx, EnginePhase, Seen};
use script::Script;

pub const RATE: u32 = 48_000;
pub const FRAME: f64 = 1.0 / 60.0;

/// A listener who faces the stand, `degrees` off the exhaust's direction.
pub fn listener(distance: f64, degrees: f64, height: f64) -> Listener {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Listener { position: [distance * cos, height, distance * sin], right: [sin, 0.0, -cos], indoors: 0.0 }
}

pub fn position_a() -> Listener {
    listener(60.0, 60.0, 1.7)
}

/// The bunker's roof.
pub fn position_b() -> Listener {
    listener(150.0, 120.0, 1.7)
}

pub fn position_c() -> Listener {
    listener(1_000.0, 75.0, 12.0)
}

/// Pressures in pascals, or speaker samples, for a scene and a listener that depend on time.
pub fn render(seconds: f64, pressure: bool, scene: impl Fn(f64) -> (Seen, Listener)) -> Vec<f32> {
    let mut synth = Synth::new(RATE);
    let per_frame = 2 * (f64::from(RATE) * FRAME) as usize;
    let mut samples = vec![0.0; (seconds / FRAME).round() as usize * per_frame];
    for (frame, block) in samples.chunks_mut(per_frame).enumerate() {
        let (seen, listener) = scene(frame as f64 * FRAME);
        synth.set_scene(&seen, &listener, FRAME);
        if pressure { synth.render_pressure(block) } else { synth.render(block) }
    }
    samples
}

/// The scene with an engine that runs steadily between two moments and does nothing else.
pub fn steady(t: f64, on: f64, off: f64, change: impl Fn(&mut EngineFx)) -> Seen {
    let script = Script { deluge_on: 1.0e6, igniter: -20.0, first_flame: -10.0, cutoff: 1.0e6, deluge_off: 2.0e6, throttle: 1.0 };
    let mut seen = script.seen(0.0);
    seen.stand.tank_vent = 0.0;
    if t >= on && t < off {
        change(&mut seen.engines[0]);
    } else {
        seen.engines[0] = EngineFx { phase: EnginePhase::Off, ..EngineFx::default() };
    }
    seen
}

pub fn left(samples: &[f32]) -> Vec<f64> {
    samples.iter().step_by(2).map(|x| f64::from(*x)).collect()
}

pub fn between(samples: &[f32], from: f64, to: f64) -> &[f32] {
    let at = |t: f64| ((t * f64::from(RATE)) as usize * 2).min(samples.len());
    &samples[at(from)..at(to)]
}

pub fn rms(x: &[f64]) -> f64 {
    (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

pub fn decibels(pascals: f64) -> f64 {
    20.0 * (pascals / 2.0e-5).max(1.0e-9).log10()
}

pub fn skewness(x: &[f64]) -> f64 {
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let moment = |n: i32| x.iter().map(|v| (v - mean).powi(n)).sum::<f64>() / x.len() as f64;
    moment(3) / moment(2).powf(1.5)
}

pub fn slope(x: &[f64]) -> Vec<f64> {
    x.windows(2).map(|w| w[1] - w[0]).collect()
}

const SPAN: usize = 16_384;

/// Power in each bin, averaged over the signal.
pub fn spectrum(x: &[f64]) -> Vec<f64> {
    let mut power = vec![0.0; SPAN / 2];
    let blocks = x.len() / SPAN;
    for block in x.as_chunks::<SPAN>().0 {
        let window = |i: usize| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / SPAN as f64).cos();
        let mut re: Vec<f64> = block.iter().enumerate().map(|(i, v)| v * window(i)).collect();
        let mut im = vec![0.0; SPAN];
        fourier(&mut re, &mut im);
        for (i, p) in power.iter_mut().enumerate() {
            // The window keeps 3/8 of the power, and half of it is at negative frequencies.
            *p += 2.0 * (re[i] * re[i] + im[i] * im[i]) / (0.375 * (SPAN * SPAN) as f64) / blocks as f64;
        }
    }
    power
}

pub fn bin_hz(bin: usize) -> f64 {
    bin as f64 * f64::from(RATE) / SPAN as f64
}

/// Middle frequencies and levels in dB of third-octave bands from 31.5 Hz to 8 kHz.
pub fn third_octaves(x: &[f64]) -> Vec<(f64, f64)> {
    let power = spectrum(x);
    (-15..=9)
        .map(|n| {
            let middle = 1_000.0 * 10f64.powf(f64::from(n) / 10.0);
            let (low, high) = (middle * 10f64.powf(-0.05), middle * 10f64.powf(0.05));
            let sum: f64 = power.iter().enumerate().filter(|(i, _)| (low..high).contains(&bin_hz(*i))).map(|(_, p)| p).sum();
            (middle, 10.0 * (sum / 4.0e-10).max(1.0e-9).log10())
        })
        .collect()
}

pub fn strongest(bands: &[(f64, f64)]) -> f64 {
    bands.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

fn fourier(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let angle = -std::f64::consts::PI / half as f64;
        for start in (0..n).step_by(2 * half) {
            for k in 0..half {
                let (sin, cos) = (angle * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + half);
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

/// Loudness in LUFS (ITU-R BS.1770, no gate).
pub fn loudness(samples: &[f32]) -> f64 {
    let filter = |x: &[f64], b: [f64; 3], a: [f64; 2]| {
        let (mut s1, mut s2) = (0.0, 0.0);
        let step = |x: &f64| {
            let y = b[0] * x + s1;
            s1 = b[1] * x - a[0] * y + s2;
            s2 = b[2] * x - a[1] * y;
            y
        };
        x.iter().map(step).collect::<Vec<f64>>()
    };
    let mut square = 0.0;
    for side in 0..2 {
        let x: Vec<f64> = samples.iter().skip(side).step_by(2).map(|v| f64::from(*v)).collect();
        let x = filter(&x, [1.535_124_859_586_97, -2.691_696_189_406_38, 1.198_392_810_852_85], [-1.690_659_293_182_41, 0.732_480_774_215_85]);
        let x = filter(&x, [1.0, -2.0, 1.0], [-1.990_047_454_833_98, 0.990_072_250_366_21]);
        square += rms(&x).powi(2);
    }
    10.0 * square.max(1.0e-20).log10() - 0.691
}

/// The highest value between samples, by eightfold interpolation around every large sample, dB.
pub fn true_peak(samples: &[f32]) -> f64 {
    let mut peak = 0.0f64;
    for side in 0..2 {
        let x: Vec<f64> = samples.iter().skip(side).step_by(2).map(|v| f64::from(*v)).collect();
        for i in 32..x.len().saturating_sub(32) {
            peak = peak.max(x[i].abs());
            if x[i].abs() < 0.55 {
                continue;
            }
            for part in 1..8 {
                let at = f64::from(part) / 8.0;
                let value: f64 = (-31..=32)
                    .map(|k: i32| {
                        let d = std::f64::consts::PI * (at - f64::from(k));
                        x[(i as i32 + k) as usize] * d.sin() / d * (d / 64.0).cos().powi(2)
                    })
                    .sum();
                peak = peak.max(value.abs());
            }
        }
    }
    20.0 * peak.log10()
}
