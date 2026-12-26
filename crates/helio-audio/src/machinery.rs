//! Everything on the stand that isn't the jet: pump, turbine, valves' gases, igniter, stray flame.

use crate::acoustics::{Place, site};
use crate::dsp::{Glide, Noise, Stereo, TICK, Wander, sine};
use crate::hiss::{Hiss, Texture};
use crate::timeline::Emission;

// Textures, pressures at 1 m and tones are Tuned by judgment. The page says nothing about them.
const IGNITER: Texture = Texture { hz: 3_600.0, q: 0.5, grains: 70.0, grain_seconds: 0.004, grainy: 0.75, flutter_hz: 9.0, flutter: 0.2 };
const CHILL: Texture = Texture { hz: 1_300.0, q: 0.45, grains: 12.0, grain_seconds: 0.03, grainy: 0.25, flutter_hz: 3.0, flutter: 0.25 };
const VENT: Texture = Texture { hz: 2_600.0, q: 0.5, grains: 1.0, grain_seconds: 0.1, grainy: 0.0, flutter_hz: 0.8, flutter: 0.2 };
const TURBINE_EXHAUST: Texture = Texture { hz: 1_700.0, q: 0.4, grains: 30.0, grain_seconds: 0.02, grainy: 0.15, flutter_hz: 12.0, flutter: 0.12 };
/// Fire that flaps rather than roars.
const FLAME: Texture = Texture { hz: 150.0, q: 0.5, grains: 11.0, grain_seconds: 0.05, grainy: 0.6, flutter_hz: 7.0, flutter: 0.35 };

/// The turbopump's shaft at rated speed, turns per second.
const SHAFT_HZ: f32 = 166.0;
/// Blades that pass a fixed point in each turn, the tone's strength, and its roughness.
/// Tuned by judgment.
const TONES: [(f32, f32, f32); 5] = [(1.0, 0.35, 0.3), (7.0, 1.0, 0.25), (14.0, 0.4, 0.3), (21.0, 0.16, 0.35), (57.0, 0.5, 0.4)];
/// What this engine's turbine lets go at full power, kg/s.
const RATED_STEAM: f32 = 0.65;
/// Pressure of the strongest tone at 1 m at rated speed, Pa. Tuned by judgment.
const WHINE: f32 = 30.0;
/// Pressures at 1 m, Pa rms, at full strength, or for a flow of 1 kg/s where they follow its root.
/// Tuned by judgment.
const IGNITER_PRESSURE: f32 = 3.5;
const CHILL_PRESSURE: f32 = 1.0;
const VENT_PRESSURE: f32 = 0.4;
const TURBINE_PRESSURE: f32 = 7.0;
/// 18 Pa for the 0.3 kg/s at the last flow, which keeps the flutter above the water.
const FLAME_PRESSURE: f32 = 33.0;

struct Tone {
    phase: f32,
    gain: Glide,
    waver: Wander,
}

/// Tones locked to one shaft.
pub struct Whine {
    speed: Glide,
    jitter: Noise,
    tones: [Tone; TONES.len()],
    rate: f32,
}

impl Whine {
    fn new(rate: f32) -> Self {
        let mut index = 0;
        let tones = TONES.map(|_| {
            index += 1;
            Tone { phase: 0.0, gain: Glide::default(), waver: Wander::new(6.0, rate, 300 + index) }
        });
        Whine { speed: Glide::default(), jitter: Noise::new(299), tones, rate }
    }

    pub fn render(&mut self, shaft: f32, place: &Place, out: &mut Stereo) {
        let path = place.path(site::PUMPS);
        self.speed.aim(shaft);
        let strength = WHINE * place.pressure * shaft.powf(2.5) * place.shelter(site::PUMPS);
        let mut loudest = 0.0f32;
        for (tone, (_, level, rough)) in self.tones.iter_mut().zip(TONES) {
            tone.gain.aim(strength * level * std::f32::consts::SQRT_2 * tone.waver.swell(rough));
            loudest = loudest.max(tone.gain.now);
        }
        if loudest < 1.0e-6 && shaft < 1.0e-3 {
            return;
        }
        for i in 0..TICK {
            let turn = self.speed.next() * SHAFT_HZ / self.rate * (1.0 + 0.02 * self.jitter.white());
            let mut sum = 0.0;
            for (tone, (blades, _, _)) in self.tones.iter_mut().zip(TONES) {
                let step = blades * turn;
                tone.phase = (tone.phase + step).fract();
                let heard = if step < 0.45 { sine(tone.phase) } else { 0.0 };
                sum += heard * tone.gain.next();
            }
            out.left[i] += sum * path.left;
            out.right[i] += sum * path.right;
        }
    }
}

pub struct Machinery {
    pub whine: Whine,
    igniter: Hiss,
    chill: Hiss,
    vent: Hiss,
    turbine_exhaust: Hiss,
    flame: Hiss,
}

impl Machinery {
    pub fn new(rate: f32) -> Self {
        Machinery {
            whine: Whine::new(rate),
            igniter: Hiss::new(IGNITER, rate, 310),
            chill: Hiss::new(CHILL, rate, 320),
            vent: Hiss::new(VENT, rate, 330),
            turbine_exhaust: Hiss::new(TURBINE_EXHAUST, rate, 350),
            flame: Hiss::new(FLAME, rate, 360),
        }
    }

    pub fn render(&mut self, sent: &Emission, place: &Place, out: &mut Stereo) {
        let nozzle = place.path(site::NOZZLE);
        let air = place.pressure * place.shelter(site::NOZZLE);
        self.whine.render(sent.shaft, place, out);
        self.igniter.render(air * IGNITER_PRESSURE * sent.igniter, &nozzle, out);
        self.chill.render(air * CHILL_PRESSURE * sent.chill.sqrt(), &nozzle, out);
        self.vent.render(air * VENT_PRESSURE * sent.vent.sqrt(), &place.path(site::VENT), out);
        let pipe = place.path(site::TURBINE_PIPE);
        self.turbine_exhaust.render(air * TURBINE_PRESSURE * (sent.steam / RATED_STEAM).min(1.5), &pipe, out);
        self.flame.render(air * FLAME_PRESSURE * sent.lazy.sqrt(), &nozzle, out);
    }
}
