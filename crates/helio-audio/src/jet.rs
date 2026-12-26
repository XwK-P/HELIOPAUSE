//! The roar and its crackle, as they arrive.
//!
//! `turbulence` makes the noise, `roar` says how loud each band of it is at the listener, and an
//! equalizer brings the two together. The ground then throws some of it back.

use crate::acoustics::{Place, V3, site};
use crate::dsp::{Glide, OnePole, Stereo, TICK, Wander, from_db, smoothstep};
use crate::equalizer::{Equalizer, Memory};
use crate::roar::{self, NODES, Sent, node_hz};
use crate::timeline::Timeline;
use crate::turbulence::{STRETCHES, Turbulence, read, shape};

/// Slots of a delay line long enough for the sound that the ground returns.
const LONG: usize = 8_192;

/// Heights that stand for the whole spread of the source over the ground, m, and the highest
/// frequency that the ground returns from each. Tuned by judgment.
const HEIGHTS: [f32; 3] = [0.5, 1.5, 2.4];
const BOUNCE_HZ: [f32; HEIGHTS.len()] = [5_000.0, 3_400.0, 2_400.0];
/// How much of the pressure hard-packed desert returns for each height. Tuned by judgment.
const GROUND: f32 = 0.28;
/// Up to this far away, m, it matters that the sound comes from along the exhaust and not from
/// one point. PRP-M23 puts it at 100 diameters.
const CLOSE: f32 = 48.0;

/// How far and how fast a steady engine's roar wanders, in nepers and Hz. With the noise's own
/// chance it makes about 2 dB either way from one half second to the next, which lies between the
/// two recorded engines that the direction sheet listens to. Tuned by judgment.
const RESTLESS: f32 = 0.13;
const RESTLESS_HZ: f32 = 1.2;

/// What arrives at 1 km has lost so many of its high notes that its jumps stand out more, so the noise is made
/// with this much less crackle there. Tuned to FIR-V14 for PRP-M23, to its skewness at 1,000 m.
const SHARPENED: f32 = 0.15;

/// How much moving air between the stand and the ears focuses and blurs the sound over 1 km, in
/// nepers. Tuned by judgment.
const BLUR: f32 = 0.24;

struct Ear {
    memory: Memory,
    /// Takes out what little steady pressure the lopsided noise leaves.
    rest: OnePole,
    line: Box<[f32; LONG]>,
    bounces: [OnePole; HEIGHTS.len()],
    delays: [Glide; HEIGHTS.len()],
    gain: Glide,
}

impl Ear {
    fn new(rate: f32) -> Self {
        Ear {
            memory: Memory::default(),
            rest: OnePole::new(4.0, rate),
            line: Box::new([0.0; LONG]),
            bounces: BOUNCE_HZ.map(|hz| OnePole::new(hz, rate)),
            delays: [Glide::default(); HEIGHTS.len()],
            gain: Glide::default(),
        }
    }

    fn silence(&mut self) {
        self.memory = Memory::default();
        self.rest.value = 0.0;
        self.line.fill(0.0);
        self.bounces.iter_mut().for_each(|bounce| bounce.value = 0.0);
        self.gain = Glide::default();
    }

    #[inline]
    fn gather(&mut self, pressure: f32, write: usize) -> f32 {
        let pressure = self.rest.high(pressure) * self.gain.next();
        self.line[write % LONG] = pressure;
        let mut sum = pressure;
        for (bounce, delay) in self.bounces.iter_mut().zip(&mut self.delays) {
            sum += bounce.low(read(&self.line, write, delay.next())) * GROUND;
        }
        sum
    }
}

pub struct Jet {
    turbulence: Turbulence,
    equalizer: Equalizer,
    sputter: Wander,
    restless: Wander,
    air_swell: [Wander; 3],
    shimmer: [Wander; HEIGHTS.len()],
    ears: [Ear; 2],
    /// Exhaust speed over diameter, 1/s, and diameter, kept while the jet is out.
    pace: f32,
    width: f32,
    write: usize,
    quiet_ticks: u32,
    rate: f32,
    /// How each node's tone comes back from each height, beside the straight sound.
    thrown_back: [[[f32; 2]; HEIGHTS.len()]; NODES],
}

impl Jet {
    pub fn new(rate: f32) -> Self {
        Jet {
            turbulence: Turbulence::new(rate),
            equalizer: Equalizer::new(rate),
            sputter: Wander::new(13.0, rate, 152),
            restless: Wander::new(RESTLESS_HZ, rate, 159),
            air_swell: [153, 154, 155].map(|seed| Wander::new(0.45, rate, seed)),
            shimmer: [156, 157, 158].map(|seed| Wander::new(3.0, rate, seed)),
            ears: [Ear::new(rate), Ear::new(rate)],
            pace: 4_700.0,
            width: 0.48,
            write: 0,
            quiet_ticks: u32::MAX / 2,
            rate,
            thrown_back: std::array::from_fn(|node| BOUNCE_HZ.map(|hz| OnePole::new(hz, rate).response(node_hz(node), rate).map(|part| GROUND * part))),
        }
    }

    /// Forgets all sound under way, for a listener who has just arrived.
    pub fn silence(&mut self) {
        self.turbulence.silence();
        self.ears.iter_mut().for_each(Ear::silence);
        self.quiet_ticks = 0;
    }

    /// The point that the roar seems to come from: the deflector's foot, or for someone close by
    /// the loudest part of the exhaust.
    fn middle(place: &Place) -> V3 {
        let near = 1.0 - smoothstep(0.5 * CLOSE, CLOSE, place.distance(site::FOOT));
        [site::FOOT[0] + 8.0 * near, site::FOOT[1], site::FOOT[2]]
    }

    pub fn distance(place: &Place) -> f32 {
        place.distance(Self::middle(place)).max(2.0)
    }

    /// Cosine of the angle between the exhaust and the way to the listener.
    pub fn cos(place: &Place) -> f32 {
        place.cos_from_jet(Self::middle(place))
    }

    /// Adds the roar to `out`, in pascals.
    pub fn render(&mut self, timeline: &Timeline, place: &Place, out: &mut Stereo) {
        let loudness = self.aim(timeline, place);
        self.quiet_ticks = if loudness > 1.0e-6 { 0 } else { self.quiet_ticks.saturating_add(1) };
        if self.quiet_ticks as usize > LONG / TICK + 8 {
            return;
        }
        for (left, right) in out.left.iter_mut().zip(&mut out.right) {
            let noises = self.turbulence.step();
            for ((sum, noise), ear) in [left, right].into_iter().zip(noises).zip(&mut self.ears) {
                let shaped = self.equalizer.step(&mut ear.memory, noise);
                *sum += ear.gather(shaped, self.write);
            }
            self.write = self.write.wrapping_add(1);
        }
    }

    /// Points every parameter at its value one tick from now. Returns the pressure to expect, Pa.
    fn aim(&mut self, timeline: &Timeline, place: &Place) -> f32 {
        let distance = Self::distance(place);
        let sent = timeline.read(distance / place.sound_speed - self.turbulence.latency());
        let angle = place.angle_from_jet(Self::middle(place));
        let burning = sent.power > 1.0e-6 && sent.pitch > 50.0 && sent.diameter > 0.02;
        let jet = Sent { power: sent.power, speed: sent.pitch, diameter: sent.diameter, separated: sent.separated };
        if burning {
            (self.pace, self.width) = (jet.speed / jet.diameter, jet.diameter);
        }
        let far = smoothstep(150.0, 1_000.0, distance);
        let crackle = roar::crackle(sent.speed, place.sound_speed, angle) * (1.0 - SHARPENED * far);
        let late = self.ground_delays(place);
        let mut pressure = 0.0;
        if burning {
            let wanted = roar::levels(&jet, place, distance, angle);
            let returned = self.returned(&late);
            let missing = std::array::from_fn(|i| wanted[i] - returned[i] - shape(node_hz(i) / self.pace, crackle));
            pressure = 2.0e-5 * from_db(self.equalizer.tune(&missing));
        }
        let offsets = STRETCHES.each_ref().map(|stretch| {
            // The exhaust drops to the deflector before it turns away from the stand.
            let along = (stretch.along() * self.width - site::NOZZLE[1] + site::FOOT[1]).max(0.5);
            place.ear_offsets([along, stretch.height, 0.0]).map(|offset| (offset + 0.5) / place.sound_speed)
        });
        self.turbulence.aim(self.pace, crackle, offsets);
        let unsteady = self.sputter.swell(0.35 * sent.rough).min(1.6) * self.restless.swell(RESTLESS * (1.0 - sent.rough));
        self.aim_ears(distance, pressure * unsteady, &late);
        pressure
    }

    fn aim_ears(&mut self, distance: f32, pressure: f32, late: &[f32; HEIGHTS.len()]) {
        let shared = self.air_swell[2].tick();
        let blur = BLUR * (distance / 1_000.0).sqrt().min(1.5);
        for (side, ear) in self.ears.iter_mut().enumerate() {
            let own = self.air_swell[side].tick();
            ear.gain.aim(pressure * (blur * (0.8 * shared + 0.6 * own) - blur * blur).exp());
            for (delay, late) in ear.delays.iter_mut().zip(late) {
                delay.aim((late * self.rate).clamp(0.0, LONG as f32 - 4.0));
            }
        }
    }

    /// How much later the roar comes by way of the ground, s.
    fn ground_delays(&mut self, place: &Place) -> [f32; HEIGHTS.len()] {
        let middle = Self::middle(place);
        std::array::from_fn(|i| {
            // Turbulence in the air near the ground keeps these ways from ever being quite steady.
            let height = HEIGHTS[i] * (0.12 * self.shimmer[i].tick()).exp();
            place.ground_detour([middle[0], height, 0.0]) / place.sound_speed
        })
    }

    /// What the ground adds to the straight way in each node's band, dB.
    fn returned(&self, late: &[f32; HEIGHTS.len()]) -> [f32; NODES] {
        std::array::from_fn(|node| {
            let ways = &self.thrown_back[node];
            // How much `way` strengthens `other`, which came `late` seconds earlier. A band's width and the unsteady
            // ways blur what would be sharp peaks and notches.
            let together = |way: [f32; 2], other: [f32; 2], late: f32| {
                let turn = std::f32::consts::TAU * node_hz(node) * late;
                let (in_step, ahead) = (way[0] * other[0] + way[1] * other[1], way[1] * other[0] - way[0] * other[1]);
                (in_step * turn.cos() + ahead * turn.sin()) * (-0.009 * turn * turn).exp()
            };
            let mut power = 1.0;
            for i in 0..late.len() {
                power += together(ways[i], ways[i], 0.0) + 2.0 * together(ways[i], [1.0, 0.0], late[i]);
                for j in 0..i {
                    power += 2.0 * together(ways[i], ways[j], late[i] - late[j]);
                }
            }
            10.0 * power.max(0.05).log10()
        })
    }
}
