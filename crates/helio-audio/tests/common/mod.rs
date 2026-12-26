//! Renders scripted firings and measures them.
#![allow(dead_code)]

pub mod measure;
#[path = "../../examples/firing/script.rs"]
pub mod script;

use helio_audio::{Listener, Range, Synth};
use helio_seen::{EngineFx, EnginePhase, Seen};
pub use measure::*;
use script::Script;
pub use script::listener;

pub const FRAME: f64 = 1.0 / 60.0;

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
    render_with(Synth::new(RATE), seconds, pressure, scene)
}

/// Speaker samples for one of the three listening ranges.
pub fn render_for(range: Range, seconds: f64, scene: impl Fn(f64) -> (Seen, Listener)) -> Vec<f32> {
    let mut synth = Synth::new(RATE);
    synth.range = range;
    render_with(synth, seconds, false, scene)
}

fn render_with(mut synth: Synth, seconds: f64, pressure: bool, scene: impl Fn(f64) -> (Seen, Listener)) -> Vec<f32> {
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
    let script = Script { deluge_on: 1.0e6, command: -10.0, cutoff: 1.0e6, deluge_off: 2.0e6, throttle: 1.0 };
    let mut seen = script.seen(0.0);
    seen.stand.tank_vent = 0.0;
    if t >= on && t < off {
        seen.engines[0].phase = EnginePhase::Mainstage;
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
