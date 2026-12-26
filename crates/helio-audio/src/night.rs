//! A light wind over open ground, and a few insects far off that fall silent when it gets loud.

use crate::acoustics::{Path, Place};
use crate::dsp::{Glide, Noise, Stereo, TICK, Wander, reach, sine, smoothstep};
use crate::hiss::{Hiss, Texture};

const WIND: Texture = Texture { hz: 340.0, q: 0.35, grains: 1.0, grain_seconds: 0.1, grainy: 0.0, flutter_hz: 0.25, flutter: 0.35 };
const SCRUB: Texture = Texture { hz: 2_300.0, q: 0.5, grains: 1.0, grain_seconds: 0.1, grainy: 0.0, flutter_hz: 0.4, flutter: 0.45 };
/// Pressure of a 3 m/s wind at the ears, Pa rms: about 34 dB.
const WIND_PRESSURE: f32 = 1.0e-3;

/// A tree cricket: a steady trill of short pulses on one high note.
#[derive(Clone, Copy, Debug)]
struct Cricket {
    note: f32,
    pulses: f32,
    /// Seconds of song, then of rest.
    song: f32,
    rest: f32,
    left: f32,
    right: f32,
    clock: f32,
    phase: f32,
    pulse: f32,
    gain: Glide,
}

const fn cricket(note: f32, pulses: f32, song: f32, rest: f32, left: f32, right: f32) -> Cricket {
    Cricket { note, pulses, song, rest, left, right, clock: 0.0, phase: 0.0, pulse: 0.0, gain: Glide::ZERO }
}

const CRICKETS: [Cricket; 3] = [
    cricket(2_640.0, 33.0, 9.0, 4.0, 2.4e-4, 1.0e-4),
    cricket(2_910.0, 36.0, 6.0, 7.0, 0.7e-4, 2.0e-4),
    cricket(4_480.0, 24.0, 0.32, 0.9, 1.0e-4, 1.3e-4),
];

pub struct Night {
    wind: Hiss,
    scrub: Hiss,
    crickets: [Cricket; 3],
    /// 1 when undisturbed. Drops at once with loud sound and comes back over many seconds.
    calm: f32,
    waver: Wander,
    chance: Noise,
    rate: f32,
}

impl Night {
    pub fn new(rate: f32) -> Self {
        Night {
            wind: Hiss::new(WIND, rate, 500),
            scrub: Hiss::new(SCRUB, rate, 510),
            crickets: CRICKETS,
            calm: 1.0,
            waver: Wander::new(0.5, rate, 520),
            chance: Noise::new(521),
            rate,
        }
    }

    /// `loudness` is the pressure of everything else at the ears, Pa rms.
    pub fn render(&mut self, place: &Place, loudness: f32, out: &mut Stereo) {
        // Behind a door only the draft at the slit is left.
        let open = 1.0 - 0.6 * place.indoors;
        let pressure = open * place.pressure * WIND_PRESSURE * (0.3 + 0.7 * place.wind / 3.0);
        let around = Path { left: 1.0, right: 1.0 };
        self.wind.render(pressure, &around, out);
        self.scrub.render(0.4 * pressure, &around, out);
        let target = 1.0 - smoothstep(0.01, 0.06, loudness);
        self.calm += (target - self.calm) * reach(if target < self.calm { 0.05 } else { 9.0 }, self.rate);
        self.sing(place, out);
    }

    fn sing(&mut self, place: &Place, out: &mut Stereo) {
        let tick = TICK as f32 / self.rate;
        let waver = 1.0 + 0.002 * self.waver.tick();
        // Insects sing slower and lower in the cold, and not at all near freezing.
        let warmth = ((place.temperature - 277.0) / 11.0).clamp(0.0, 1.8);
        let bold = (1.0 - 0.8 * place.indoors) * place.pressure * smoothstep(0.55, 0.95, self.calm) * smoothstep(0.1, 0.5, warmth);
        for cricket in &mut self.crickets {
            cricket.clock += tick;
            if cricket.clock > cricket.song + cricket.rest {
                cricket.clock = self.chance.between(-0.1, 0.1) * cricket.rest;
            }
            let singing = cricket.clock > 0.0 && cricket.clock < cricket.song;
            cricket.gain.aim(if singing { bold } else { 0.0 });
            if bold <= 0.0 && cricket.gain.now < 1.0e-4 {
                continue;
            }
            let note = cricket.note * (0.8 + 0.2 * warmth) * waver / self.rate;
            let pulses = cricket.pulses * warmth / self.rate;
            for i in 0..TICK {
                cricket.phase = (cricket.phase + note).fract();
                cricket.pulse = (cricket.pulse + pulses).fract();
                let open = (1.6 * sine(0.5 * cricket.pulse) - 0.6).max(0.0);
                let sample = sine(cricket.phase) * open * open * cricket.gain.next();
                out.left[i] += sample * cricket.left;
                out.right[i] += sample * cricket.right;
            }
        }
    }
}
