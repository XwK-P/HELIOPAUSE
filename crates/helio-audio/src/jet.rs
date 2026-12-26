//! The roar and its crackle, as they arrive.
//!
//! `turbulence` makes the noise, `roar` says how loud each band of it is at the listener, and an
//! equalizer brings the two together. The ground and the tanks then throw some of it back.

use crate::acoustics::{Place, V3, site};
use crate::dsp::{Glide, OnePole, Stereo, TICK, Wander, from_db, smoothstep};
use crate::equalizer::{Equalizer, Memory};
use crate::roar::{self, NODES, Sent, node_hz};
use crate::timeline::Timeline;
use crate::turbulence::{STRETCHES, Turbulence, read, shape};

/// Slots of a delay line long enough for the stand's own reflections.
const LONG: usize = 8_192;

/// Large round things near the stand that throw sound back: two tanks, their middle and radius.
const TANKS: [(V3, f32); 2] = [([-15.0, 2.6, -7.0], 2.4), ([10.0, 2.2, -19.0], 2.0)];
/// Heights that stand for the whole spread of the source over the ground.
const GROUND_HEIGHTS: [f32; 3] = [0.5, 1.3, 2.9];
/// How much of the pressure hard-packed desert returns for each height.
const GROUND: f32 = 0.28;
const DETOURS: usize = GROUND_HEIGHTS.len() + TANKS.len();
/// Highest frequency that each reflection keeps.
const BOUNCE_HZ: [f32; DETOURS] = [5_000.0, 3_400.0, 2_400.0, 4_000.0, 5_000.0];
/// Up to this far away, m, it matters that the sound comes from along the exhaust and not from
/// one point. PRP-M23 puts it at 100 diameters.
const CLOSE: f32 = 48.0;

/// The noise keeps the pitch of an exhaust this fast, m/s, when the real one is slower.
const SLOWEST: f32 = 550.0;
/// How far and how fast a steady engine's roar wanders, in nepers and Hz. With the noise's own
/// chance it makes about 2 dB either way from one half second to the next, which lies between the
/// two recorded engines that the direction sheet listens to.
const RESTLESS: f32 = 0.13;
const RESTLESS_HZ: f32 = 1.2;

/// A later, duller way to the listener.
#[derive(Clone, Copy, Debug, Default)]
struct Detour {
    /// Seconds after the straight way.
    late: f32,
    gain: f32,
}

struct Ear {
    memory: Memory,
    /// Takes out what little steady pressure the lopsided noise leaves.
    rest: OnePole,
    line: Box<[f32; LONG]>,
    bounces: [OnePole; DETOURS],
    delays: [Glide; DETOURS],
    gains: [Glide; DETOURS],
    gain: Glide,
}

impl Ear {
    fn new(rate: f32) -> Self {
        Ear {
            memory: Memory::default(),
            rest: OnePole::new(4.0, rate),
            line: Box::new([0.0; LONG]),
            bounces: BOUNCE_HZ.map(|hz| OnePole::new(hz, rate)),
            delays: [Glide::default(); DETOURS],
            gains: [Glide::default(); DETOURS],
            gain: Glide::default(),
        }
    }

    fn silence(&mut self) {
        self.memory = Memory::default();
        self.rest.value = 0.0;
        self.line.fill(0.0);
        self.gain = Glide::default();
    }

    #[inline]
    fn gather(&mut self, pressure: f32, write: usize) -> f32 {
        let pressure = self.rest.high(pressure) * self.gain.next();
        self.line[write % LONG] = pressure;
        let mut sum = pressure;
        for ((bounce, delay), gain) in self.bounces.iter_mut().zip(&mut self.delays).zip(&mut self.gains) {
            sum += bounce.low(read(&self.line, write, delay.next())) * gain.next();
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
    shimmer: [Wander; GROUND_HEIGHTS.len()],
    ears: [Ear; 2],
    /// Exhaust speed over diameter, 1/s, and diameter, kept while the jet is out.
    pace: f32,
    width: f32,
    write: usize,
    quiet_ticks: u32,
    rate: f32,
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
        let burning = sent.power > 1.0e-3 && sent.speed > 50.0 && sent.diameter > 0.02;
        let jet = Sent { power: sent.power, speed: sent.speed, diameter: sent.diameter, separated: sent.separated };
        if burning {
            // The last breath of an engine is slow, but its pitch must not dive while it fades.
            (self.pace, self.width) = (jet.speed.max(SLOWEST) / jet.diameter, jet.diameter);
        }
        let crackle = roar::crackle(jet.speed, place.sound_speed, angle);
        let detours = self.detours(place, distance);
        let mut pressure = 0.0;
        if burning {
            let wanted = roar::levels(&jet, place, distance, angle);
            let returned = returned(&detours);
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
        self.aim_ears(place, distance, pressure * unsteady, &detours);
        pressure
    }

    fn aim_ears(&mut self, place: &Place, distance: f32, pressure: f32, detours: &[Detour; DETOURS]) {
        let shared = self.air_swell[2].tick();
        // Moving air between the stand and the ears focuses and blurs the sound.
        let blur = 0.24 * (distance / 1_000.0).sqrt().min(1.5);
        for (side, ear) in self.ears.iter_mut().enumerate() {
            let own = self.air_swell[side].tick();
            ear.gain.aim(pressure * (blur * (0.8 * shared + 0.6 * own) - blur * blur).exp());
            for (i, detour) in detours.iter().enumerate() {
                let offset = if i < GROUND_HEIGHTS.len() { 0.0 } else { place.ear_offsets(TANKS[i - GROUND_HEIGHTS.len()].0)[side] + 0.5 };
                let delay = 1.0 + (detour.late + offset / place.sound_speed) * self.rate;
                ear.delays[i].aim(delay.clamp(1.0, LONG as f32 - 4.0));
                ear.gains[i].aim(detour.gain);
            }
        }
    }

    fn detours(&mut self, place: &Place, distance: f32) -> [Detour; DETOURS] {
        let middle = Self::middle(place);
        std::array::from_fn(|i| {
            if let Some(shimmer) = self.shimmer.get_mut(i) {
                // Turbulence in the air near the ground keeps these ways from ever being quite steady.
                let height = GROUND_HEIGHTS[i] * (0.12 * shimmer.tick()).exp();
                return Detour { late: place.ground_detour([middle[0], height, 0.0]) / place.sound_speed, gain: GROUND };
            }
            let (tank, radius) = TANKS[i - GROUND_HEIGHTS.len()];
            let there = ((tank[0] - middle[0]).powi(2) + (tank[2] - middle[2]).powi(2)).sqrt();
            let back = place.distance(tank).max(3.0);
            // A cylinder scatters about half its radius times the pressure that meets it.
            let gain = (0.5 * radius * distance / (there * back)).min(0.5);
            Detour { late: (there + back - distance).max(0.0) / place.sound_speed, gain }
        })
    }
}

/// What the detours add to the straight way in each node's band, dB.
fn returned(detours: &[Detour; DETOURS]) -> [f32; NODES] {
    std::array::from_fn(|node| {
        let hz = node_hz(node);
        let strength = |i: usize| detours[i].gain / (1.0 + (hz / BOUNCE_HZ[i]).powi(2)).sqrt();
        // A band's width and the unsteady ways blur what would be sharp peaks and notches.
        let together = |late: f32| {
            let turn = std::f32::consts::TAU * hz * late;
            turn.cos() * (-0.009 * turn * turn).exp()
        };
        let mut power = 1.0;
        for (i, detour) in detours.iter().enumerate() {
            power += strength(i).powi(2) + 2.0 * strength(i) * together(detour.late);
            for (j, other) in detours.iter().enumerate().take(i) {
                power += 2.0 * strength(i) * strength(j) * together(detour.late - other.late);
            }
        }
        10.0 * power.max(0.05).log10()
    })
}
