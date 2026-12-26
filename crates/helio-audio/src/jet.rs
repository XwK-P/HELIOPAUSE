//! The roar and its crackle.
//!
//! The exhaust is five stretches of turbulence, one behind the other. Each makes a broad hump of
//! noise whose pitch follows exhaust speed over nozzle diameter (Strouhal number, NASA SP-8072),
//! small and high near the deflector, large and low downstream. Their sum then travels to the
//! listener and steepens on the way, in proportion to its own pressure.

use crate::acoustics::{Place, V3, directivity, site};
use crate::dsp::{Glide, Noise, OnePole, Stereo, Svf, TICK, Wander, smoothstep};
use crate::steepen::Steepener;
use crate::timeline::Timeline;

struct Stretch {
    /// Frequency times nozzle diameter over exhaust speed.
    strouhal: f32,
    /// Part of the sound power.
    share: f32,
    /// Distance from the deflector's mouth, in nozzle diameters.
    along: f32,
    height: f32,
    /// The loudest direction, degrees from the exhaust's.
    favorite: f32,
    /// How fast and how far its strength swings.
    swell_hz: f32,
    swell: f32,
    /// Sudden bursts per second.
    bursts: f32,
}

const STRETCHES: [Stretch; 5] = [
    Stretch { strouhal: 0.011, share: 0.07, along: 26.0, height: 2.2, favorite: 45.0, swell_hz: 1.6, swell: 0.18, bursts: 6.0 },
    Stretch { strouhal: 0.0195, share: 0.39, along: 12.0, height: 1.5, favorite: 55.0, swell_hz: 3.5, swell: 0.21, bursts: 22.0 },
    Stretch { strouhal: 0.060, share: 0.22, along: 5.0, height: 1.1, favorite: 60.0, swell_hz: 7.0, swell: 0.24, bursts: 45.0 },
    Stretch { strouhal: 0.200, share: 0.20, along: 1.5, height: 1.0, favorite: 66.0, swell_hz: 14.0, swell: 0.26, bursts: 80.0 },
    Stretch { strouhal: 0.600, share: 0.12, along: 0.2, height: 1.2, favorite: 74.0, swell_hz: 20.0, swell: 0.28, bursts: 120.0 },
];

const LOW_EDGE: f32 = 0.62;
const HIGH_EDGE: f32 = 1.35;
const EDGE_Q: f32 = 0.75;
/// Turbulence pushes harder than it pulls.
const LOPSIDED: f32 = 0.15;
/// Mean and mean square of a burst's height: 2.2 plus an exponential.
const BURST_FLOOR: f32 = 2.2;
const BURST_SQUARE: f32 = 11.24;

/// Slots of a delay line long enough for the space between two microphones.
const SHORT: usize = 1_024;
/// Slots of a delay line long enough for the stand's own reflections.
const LONG: usize = 8_192;

/// One stretch of turbulence, in pascals at the listener.
struct Source {
    white: Noise,
    chance: Noise,
    rise: Svf,
    fall: Svf,
    burst_floor: OnePole,
    burst: f32,
    burst_decay: f32,
    burst_chance: f32,
    lopsided: f32,
    /// Brings the filtered noise to a deviation of 1.
    unit: f32,
    swell: Wander,
    gain: Glide,
    line: [f32; SHORT],
    taps: [Glide; 2],
}

impl Source {
    fn new(index: usize, rate: f32) -> Self {
        let seed = 100 + 10 * index as u32;
        Source {
            white: Noise::new(seed),
            chance: Noise::new(seed + 1),
            rise: Svf::new(100.0, EDGE_Q, rate),
            fall: Svf::new(200.0, EDGE_Q, rate),
            burst_floor: OnePole::new(50.0, rate),
            burst: 0.0,
            burst_decay: 0.99,
            burst_chance: 0.0,
            lopsided: 0.0,
            unit: 0.0,
            swell: Wander::new(STRETCHES[index].swell_hz, rate, seed + 2),
            gain: Glide::default(),
            line: [0.0; SHORT],
            taps: [Glide::default(); 2],
        }
    }

    /// Sets the pitch, and how much of the sound comes in sudden bursts.
    /// Returns the deviation of the result before `gain`.
    fn tune(&mut self, bursts: f32, pitch: f32, crackle: f32, hump_width: f32, rate: f32) -> f32 {
        self.rise.tune(pitch * LOW_EDGE, EDGE_Q, rate);
        self.fall.tune(pitch * HIGH_EDGE, EDGE_Q, rate);
        self.burst_floor.tune(0.5 * pitch, rate);
        let burst_seconds = 0.16 / pitch;
        self.burst_decay = (-1.0 / (burst_seconds * rate)).exp();
        self.burst_chance = crackle * bursts / rate;
        self.lopsided = LOPSIDED * crackle;
        self.unit = (rate / (2.0 * pitch * hump_width)).sqrt();
        let burst_square = crackle * bursts * 0.5 * burst_seconds * BURST_SQUARE;
        (1.0 + 2.0 * self.lopsided * self.lopsided + burst_square).sqrt()
    }

    #[inline]
    fn step(&mut self) -> f32 {
        let noise = self.unit * self.fall.step(self.rise.step(self.white.white()).high).low;
        self.burst *= self.burst_decay;
        if self.chance.unit() < self.burst_chance {
            self.burst += BURST_FLOOR + self.chance.exponential();
        }
        let burst = self.burst_floor.high(self.burst);
        (noise + self.lopsided * (noise * noise - 1.0) + burst) * self.gain.next()
    }
}

/// Area under a hump's power response, in units of its pitch.
fn hump_width() -> f32 {
    let step = 0.01;
    let response = |f: f32| {
        let (up, down) = ((f / LOW_EDGE).powi(2), (f / HIGH_EDGE).powi(2));
        let edge = |x: f32| (1.0 - x).powi(2) + x / (EDGE_Q * EDGE_Q);
        up * up / (edge(up) * edge(down))
    };
    (1..2_000).map(|i| response(i as f32 * step) * step).sum()
}

/// Shock noise of a jet whose pressure doesn't match the air's: a low, wide hump.
struct ShockNoise {
    white: Noise,
    hump: Svf,
    drift: Wander,
    gain: Glide,
}

/// A later, duller way to the same ear.
struct Detour {
    bounce: OnePole,
    delay: Glide,
    gain: Glide,
    shimmer: Wander,
}

struct Ear {
    steepener: Steepener,
    /// Weak shocks are thick: air smears them more than strong ones.
    thickness: OnePole,
    /// Takes out what little steady pressure the lopsided noise leaves.
    rest: OnePole,
    line: Box<[f32; LONG]>,
    detours: [Detour; 5],
    gain: Glide,
}

impl Ear {
    fn new(rate: f32, seed: u32) -> Self {
        let detours = [5_000.0, 3_400.0, 2_400.0, 4_000.0, 5_000.0].map(|hz| Detour {
            bounce: OnePole::new(hz, rate),
            delay: Glide::default(),
            gain: Glide::default(),
            shimmer: Wander::new(3.0, rate, seed + hz as u32),
        });
        Ear { steepener: Steepener::new(rate), thickness: OnePole::new(8_000.0, rate), rest: OnePole::new(4.0, rate), line: Box::new([0.0; LONG]), detours, gain: Glide::default() }
    }

    fn silence(&mut self, rate: f32) {
        self.steepener = Steepener::new(rate);
        self.line.fill(0.0);
    }

    #[inline]
    fn gather(&mut self, pressure: f32, write: usize) -> f32 {
        self.line[write % LONG] = pressure;
        let mut sum = pressure;
        for detour in &mut self.detours {
            let echo = read(&self.line, write, detour.delay.next());
            sum += detour.bounce.low(echo) * detour.gain.next();
        }
        sum * self.gain.next()
    }
}

/// The value a fractional number of samples ago.
#[inline]
fn read<const N: usize>(line: &[f32; N], write: usize, delay: f32) -> f32 {
    let whole = delay as usize;
    let part = delay - whole as f32;
    let newer = line[write.wrapping_sub(whole) % N];
    let older = line[write.wrapping_sub(whole + 1) % N];
    newer + (older - newer) * part
}

/// Large round things near the stand that throw sound back: two tanks, their middle and radius.
const TANKS: [(V3, f32); 2] = [([-15.0, 2.6, -7.0], 2.4), ([10.0, 2.2, -19.0], 2.0)];
/// Heights that stand for the whole spread of the source over the ground.
const GROUND_HEIGHTS: [f32; 3] = [0.5, 1.3, 2.9];
/// How much of the pressure hard-packed desert returns for each height.
const GROUND: f32 = 0.28;
/// Where shocks begin to form, in nozzle diameters from the exhaust.
const SHOCKS_BEGIN: f32 = 6.0;
/// Ratio by which pressure speeds a wave up: 1 + (1.4 - 1) / 2.
const STEEPENING: f32 = 1.2;
/// Deviation of the advance, in seconds, past which air's own losses hold it back.
const MOST_ADVANCE: f32 = 6.5e-4;

/// Shocks of a jet this loud, Pa at 1 m, hold on to frequencies up to this one.
const SHARP_PRESSURE: f32 = 5_000.0;
const SHARP_HZ: f32 = 19_000.0;

pub struct Jet {
    sources: [Source; STRETCHES.len()],
    shock: ShockNoise,
    sputter: Wander,
    air_swell: [Wander; 3],
    ears: [Ear; 2],
    /// Samples of advance per pascal.
    ahead: Glide,
    hump_width: f32,
    /// Exhaust speed over nozzle diameter, 1/s.
    pace: f32,
    write: usize,
    quiet_ticks: u32,
    rate: f32,
}

/// Air's stiffness for the steepening, density times sound speed cubed, Pa/s.
fn stiffness(place: &Place) -> f32 {
    place.pressure.max(0.01) * 353.0 / place.temperature * place.sound_speed.powi(3)
}

impl Jet {
    pub fn new(rate: f32) -> Self {
        Jet {
            sources: std::array::from_fn(|i| Source::new(i, rate)),
            shock: ShockNoise {
                white: Noise::new(150),
                hump: Svf::new(900.0, 1.8, rate),
                drift: Wander::new(5.0, rate, 151),
                gain: Glide::default(),
            },
            sputter: Wander::new(13.0, rate, 152),
            air_swell: [153, 154, 155].map(|seed| Wander::new(0.45, rate, seed)),
            ears: [Ear::new(rate, 1), Ear::new(rate, 2)],
            ahead: Glide::default(),
            hump_width: hump_width(),
            pace: 5_000.0,
            write: 0,
            quiet_ticks: u32::MAX / 2,
            rate,
        }
    }

    /// Forgets all sound under way, for a listener who has just arrived.
    pub fn silence(&mut self) {
        for source in &mut self.sources {
            source.line.fill(0.0);
            source.gain = Glide::default();
        }
        for ear in &mut self.ears {
            ear.silence(self.rate);
        }
        self.quiet_ticks = 0;
    }

    /// Distance to the loudest part of the exhaust, m.
    pub fn distance(place: &Place) -> f32 {
        place.distance([site::BUCKET_EXIT[0] + 4.0, 1.5, 0.0])
    }

    /// Adds the roar to `out`, in pascals.
    pub fn render(&mut self, timeline: &Timeline, place: &Place, out: &mut Stereo) {
        let loudness = self.aim(timeline, place);
        self.quiet_ticks = if loudness > 1.0e-6 { 0 } else { self.quiet_ticks.saturating_add(1) };
        if self.quiet_ticks as usize > LONG / TICK + 8 {
            return;
        }
        for (left, right) in out.left.iter_mut().zip(&mut out.right) {
            let mut sums = [0.0f32; 2];
            let shock = self.shock.hump.step(self.shock.white.white()).band * self.shock.gain.next();
            for (index, source) in self.sources.iter_mut().enumerate() {
                let sample = source.step() + if index == 3 { shock } else { 0.0 };
                source.line[self.write % SHORT] = sample;
                sums[0] += read(&source.line, self.write, source.taps[0].next());
                sums[1] += read(&source.line, self.write, source.taps[1].next());
            }
            let ahead = self.ahead.next();
            for (sum, ear) in sums.iter_mut().zip(&mut self.ears) {
                let pressure = ear.thickness.low(ear.steepener.step(*sum * ahead) / ahead);
                let pressure = ear.rest.high(pressure);
                *sum = ear.gather(pressure, self.write);
            }
            *left += sums[0];
            *right += sums[1];
            self.write = self.write.wrapping_add(1);
        }
    }

    /// Points every parameter at its value one tick from now. Returns the pressure to expect, Pa.
    fn aim(&mut self, timeline: &Timeline, place: &Place) -> f32 {
        let held = self.ears[0].steepener.latency() / self.rate;
        let distance = Self::distance(place);
        let main = timeline.read(distance / place.sound_speed - held);
        if main.velocity > 50.0 && main.diameter > 0.02 {
            self.pace = main.velocity / main.diameter;
        }
        let sputter = (main.rough * (0.8 * self.sputter.tick() - 0.5)).exp().min(1.25);
        let crackle = smoothstep(700.0, 1_900.0, main.velocity) * smoothstep(0.1, 0.6, main.chamber);
        let mut square = 0.0;
        for (stretch, source) in STRETCHES.iter().zip(&mut self.sources) {
            let position = [site::BUCKET_EXIT[0] + stretch.along * main.diameter, stretch.height, 0.0];
            let away = place.distance(position).max(1.5);
            let angle = place.angle_from_jet(position);
            let sent = timeline.read(away / place.sound_speed - held);
            let level = place.pressure_at_1m(sent.power * stretch.share) / away * directivity(angle, stretch.favorite);
            square += level * level;
            let toward = 0.35 + 0.65 * (-((angle - 58.0) / 45.0).powi(2)).exp();
            let pitch = (stretch.strouhal * self.pace).clamp(8.0, 0.2 * self.rate);
            let deviation = source.tune(stretch.bursts, pitch, crackle * toward, self.hump_width, self.rate);
            source.gain.aim(level * sputter * source.swell.swell(stretch.swell) / deviation);
            for (tap, offset) in source.taps.iter_mut().zip(place.ear_offsets(position)) {
                tap.aim(1.0 + (offset + 0.5) / place.sound_speed * self.rate);
            }
        }
        self.aim_shock_noise(square.sqrt() * main.mismatch * sputter);
        let formed = (1.0 + distance / (SHOCKS_BEGIN * main.diameter.max(0.1))).ln();
        let ahead = STEEPENING * formed * distance / stiffness(place) * self.rate;
        self.ahead.aim(ahead.min(MOST_ADVANCE * self.rate / square.sqrt().max(1.0e-9)).clamp(1.0e-5, 1.0e3));
        self.aim_ears(place, distance);
        let sharpness = SHARP_HZ * (square.sqrt() * distance / SHARP_PRESSURE).powf(1.6);
        for ear in &mut self.ears {
            ear.thickness.tune(sharpness.clamp(800.0, 0.45 * self.rate), self.rate);
        }
        square.sqrt()
    }

    fn aim_shock_noise(&mut self, level: f32) {
        // Cells about 2.6 diameters long, passed by turbulence at 0.6 of the exhaust's speed and
        // heard from the side.
        let pitch = (0.6 * self.pace / 2.6 * from_nepers(0.12 * self.shock.drift.tick())).clamp(40.0, 0.2 * self.rate);
        self.shock.hump.tune(pitch, 1.8, self.rate);
        let unit = (self.rate / (2.0 * pitch * 1.57 / 1.8)).sqrt();
        self.shock.gain.aim(0.16 * level * unit);
    }

    fn aim_ears(&mut self, place: &Place, distance: f32) {
        let middle = [site::BUCKET_EXIT[0] + 4.0, 0.0, 0.0];
        let samples = self.rate / place.sound_speed;
        let shared = self.air_swell[2].tick();
        // Moving air between the stand and the ears focuses and blurs the sound.
        let blur = 0.24 * (distance / 1_000.0).sqrt().min(1.5);
        for (side, ear) in self.ears.iter_mut().enumerate() {
            let own = self.air_swell[side].tick();
            ear.gain.aim(from_nepers(blur * (0.8 * shared + 0.6 * own) - blur * blur));
            for (detour, height) in ear.detours.iter_mut().zip(GROUND_HEIGHTS) {
                // Turbulence in the air near the ground keeps these ways from ever being quite steady.
                let height = height * from_nepers(0.12 * detour.shimmer.tick());
                detour.delay.aim(1.0 + place.ground_detour([middle[0], height, 0.0]) * samples);
                detour.gain.aim(GROUND);
            }
            for (detour, (tank, radius)) in ear.detours[3..].iter_mut().zip(TANKS) {
                let there = ((tank[0] - middle[0]).powi(2) + (tank[2] - middle[2]).powi(2)).sqrt();
                let back = place.distance(tank).max(3.0);
                let offset = place.ear_offsets(tank)[side];
                let delay = ((there + back - distance).max(0.0) + offset + 0.5) * samples + 1.0;
                detour.delay.aim(delay.min(LONG as f32 - 4.0));
                // A cylinder scatters about half its radius times the pressure that meets it.
                detour.gain.aim((0.5 * radius * distance / (there * back)).min(0.5));
            }
        }
    }
}

fn from_nepers(x: f32) -> f32 {
    x.exp()
}
