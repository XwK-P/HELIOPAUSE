//! Single events: valves, pops, the chamber lighting, cooling metal.

use crate::dsp::{Noise, Stereo, Svf, TICK, sine};
use crate::timeline::EventKind;

/// A pressure pulse, a burst of noise and a ringing part, each fading on its own.
#[derive(Clone, Copy, Debug, Default)]
struct Shape {
    /// Pressures at 1 m, Pa.
    push: f32,
    /// How long the pulse stays above zero, s.
    push_seconds: f32,
    burst: f32,
    burst_seconds: f32,
    burst_hz: f32,
    ring: f32,
    ring_seconds: f32,
    ring_hz: f32,
}

fn shape(kind: EventKind, strength: f32, chance: &mut Noise) -> Shape {
    let s = strength;
    match kind {
        EventKind::Valve => Shape {
            push: 1.5 * s,
            push_seconds: 0.0008,
            burst: 5.0 * s,
            burst_seconds: 0.006,
            burst_hz: 1_900.0,
            ring: 2.5 * s,
            ring_seconds: 0.016,
            ring_hz: chance.between(560.0, 900.0),
        },
        EventKind::IgniterPop => Shape {
            push: 22.0 * s,
            push_seconds: 0.0006,
            burst: 14.0 * s,
            burst_seconds: 0.022,
            burst_hz: 2_400.0,
            ..Shape::default()
        },
        EventKind::LightUp => {
            let bang = s * s;
            Shape {
                push: 500.0 + 6_000.0 * bang,
                push_seconds: 0.016 - 0.009 * s,
                burst: 260.0 + 1_800.0 * bang,
                burst_seconds: 0.09,
                burst_hz: 160.0 + 260.0 * s,
                ..Shape::default()
            }
        }
        EventKind::Pop => Shape {
            push: 700.0 * s,
            push_seconds: chance.between(0.0015, 0.004),
            burst: 330.0 * s,
            burst_seconds: chance.between(0.012, 0.04),
            burst_hz: chance.between(500.0, 1_300.0),
            ..Shape::default()
        },
        EventKind::Chuff => Shape {
            push: 70.0 * s,
            push_seconds: 0.016,
            burst: 300.0 * s,
            burst_seconds: 0.16,
            burst_hz: 330.0,
            ..Shape::default()
        },
        EventKind::Tick => Shape {
            push: 0.05 * s,
            push_seconds: 0.0002,
            burst: 0.05 * s,
            burst_seconds: 0.002,
            burst_hz: 6_000.0,
            ring: 0.25 * s,
            ring_seconds: chance.between(0.004, 0.014),
            ring_hz: chance.between(1_900.0, 5_200.0),
        },
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Shot {
    shape: Shape,
    age: f32,
    life: f32,
    phase: f32,
    burst_level: f32,
    ring_level: f32,
    filter: Svf,
    left: f32,
    right: f32,
}

const SHOTS: usize = 24;

pub struct Shots {
    shots: [Shot; SHOTS],
    chance: Noise,
    noise: Noise,
    rate: f32,
}

impl Shots {
    pub fn new(rate: f32) -> Self {
        Shots { shots: [Shot::default(); SHOTS], chance: Noise::new(600), noise: Noise::new(601), rate }
    }

    pub fn silence(&mut self) {
        self.shots = [Shot::default(); SHOTS];
    }

    /// Starts an event heard with the given gains per pascal at 1 m. `dull` stretches and softens
    /// it: 1 for a sound that comes straight, more for an echo off rough ground.
    pub fn start(&mut self, kind: EventKind, strength: f32, gains: (f32, f32), dull: f32) {
        let mut shape = shape(kind, strength, &mut self.chance);
        shape.push_seconds *= dull;
        shape.burst_seconds *= dull;
        shape.burst_hz /= dull.sqrt();
        shape.push /= dull;
        let life = 7.0 * shape.push_seconds.max(shape.burst_seconds).max(shape.ring_seconds);
        let unit = (self.rate / (std::f32::consts::PI * shape.burst_hz)).sqrt();
        let shot = Shot {
            shape,
            age: 0.0,
            life,
            phase: 0.0,
            burst_level: shape.burst * unit,
            ring_level: shape.ring,
            filter: Svf::new(shape.burst_hz, 0.7, self.rate),
            left: gains.0,
            right: gains.1,
        };
        let left = |s: &Shot| (s.life - s.age).max(0.0) * (s.left + s.right) * (s.shape.push + s.shape.burst);
        let slot = (0..SHOTS).min_by(|a, b| left(&self.shots[*a]).total_cmp(&left(&self.shots[*b]))).unwrap_or(0);
        self.shots[slot] = shot;
    }

    pub fn render(&mut self, out: &mut Stereo) {
        let step = 1.0 / self.rate;
        for shot in self.shots.iter_mut().filter(|s| s.age < s.life) {
            let burst_fade = (-step / shot.shape.burst_seconds.max(1.0e-5)).exp();
            let ring_fade = (-step / shot.shape.ring_seconds.max(1.0e-5)).exp();
            let turn = shot.shape.ring_hz * step;
            // The pulse climbs in a tenth of its length, so that slow pulses are soft ones.
            let climb = 1.0 / (0.1 * shot.shape.push_seconds).max(step);
            for i in 0..TICK {
                let t = shot.age / shot.shape.push_seconds;
                let open = (shot.age * climb).min(1.0);
                // As much below zero as above it.
                let pulse = if t < 7.0 { shot.shape.push * open * (1.0 - t) * (-t).exp() } else { 0.0 };
                let split = shot.filter.step(self.noise.white() * shot.burst_level * open);
                let ring = shot.ring_level * sine(shot.phase);
                let sound = pulse + split.band + ring;
                out.left[i] += sound * shot.left;
                out.right[i] += sound * shot.right;
                shot.burst_level *= burst_fade;
                shot.ring_level *= ring_fade;
                shot.phase = (shot.phase + turn).fract();
                shot.age += step;
            }
        }
    }
}
