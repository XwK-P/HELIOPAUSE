//! The noise that the exhaust makes, before distance and direction give it its levels.
//!
//! The exhaust is five stretches of turbulence, one behind the other. Each makes a broad hump of
//! noise whose pitch follows exhaust speed over diameter (Strouhal number, NASA SP-8072), small
//! and high near the nozzle, large and low downstream. Their sum then steepens in proportion to
//! its own pressure, until it crackles as much as PRP-M23 asks.

use crate::dsp::{Glide, Noise, OnePole, Svf, Wander};
use crate::steepen::Steepener;

pub struct Stretch {
    /// Frequency times diameter over exhaust speed.
    pub strouhal: f32,
    /// Part of the sound power.
    share: f32,
    pub height: f32,
    /// How fast and how far its strength swings.
    swell_hz: f32,
    swell: f32,
    /// Sudden bursts per second, when it crackles most.
    bursts: f32,
}

/// The shares, swells and bursts are Tuned by judgment: `jet` brings each band to the page's level.
pub const STRETCHES: [Stretch; 5] = [
    Stretch { strouhal: 0.011, share: 0.07, height: 2.2, swell_hz: 1.6, swell: 0.18, bursts: 6.0 },
    Stretch { strouhal: 0.0195, share: 0.39, height: 1.5, swell_hz: 3.5, swell: 0.21, bursts: 22.0 },
    Stretch { strouhal: 0.060, share: 0.22, height: 1.1, swell_hz: 7.0, swell: 0.24, bursts: 45.0 },
    Stretch { strouhal: 0.200, share: 0.20, height: 1.0, swell_hz: 14.0, swell: 0.26, bursts: 80.0 },
    Stretch { strouhal: 0.600, share: 0.12, height: 1.2, swell_hz: 20.0, swell: 0.28, bursts: 120.0 },
];

impl Stretch {
    /// Way along the exhaust from the nozzle, in diameters: 50 for the lowest notes and 7 for the
    /// highest (PRP-M23).
    pub fn along(&self) -> f32 {
        50.0 - 43.0 * ((self.strouhal / 0.002).log10() / 3.0).clamp(0.0, 1.0)
    }
}

/// Edges of a stretch's hump, over its pitch. Tuned by judgment.
const LOW_EDGE: f32 = 0.62;
const HIGH_EDGE: f32 = 1.35;
const EDGE_Q: f32 = 0.75;
/// Turbulence pushes harder than it pulls. Tuned by judgment.
const LOPSIDED: f32 = 0.15;
/// Mean and mean square of a burst's height: 2.2 plus an exponential. Tuned by judgment.
const BURST_FLOOR: f32 = 2.2;
const BURST_SQUARE: f32 = 11.24;
/// How far a pressure of one deviation runs ahead when it crackles most, in diameters over
/// speeds, and how this grows with the crackle. Tuned to FIR-V14 for PRP-M23, to its skewness.
const MOST_AHEAD: f32 = 9.0;
const AHEAD_GROWTH: f32 = 2.6;

/// Slots of a delay line long enough for the space between two microphones.
const SHORT: usize = 1_024;

/// One stretch of turbulence.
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

/// The value a fractional number of samples ago.
#[inline]
pub fn read<const N: usize>(line: &[f32; N], write: usize, delay: f32) -> f32 {
    let whole = delay as usize;
    let part = delay - whole as f32;
    let newer = line[write.wrapping_sub(whole) % N];
    let older = line[write.wrapping_sub(whole + 1) % N];
    newer + (older - newer) * part
}

/// The whole exhaust, with a deviation of 1 at each ear.
pub struct Turbulence {
    sources: [Source; STRETCHES.len()],
    steepeners: [Steepener; 2],
    /// Samples by which a pressure of 1 runs ahead.
    ahead: Glide,
    hump_width: f32,
    write: usize,
    rate: f32,
}

impl Turbulence {
    pub fn new(rate: f32) -> Self {
        Turbulence {
            sources: std::array::from_fn(|i| Source::new(i, rate)),
            steepeners: [Steepener::new(rate), Steepener::new(rate)],
            ahead: Glide::default(),
            hump_width: hump_width(),
            write: 0,
            rate,
        }
    }

    pub fn silence(&mut self) {
        for source in &mut self.sources {
            source.line.fill(0.0);
            source.gain = Glide::default();
        }
        self.steepeners.iter_mut().for_each(Steepener::silence);
    }

    /// Seconds between input and output.
    pub fn latency(&self) -> f32 {
        self.steepeners[0].latency() / self.rate
    }

    /// `pace` is exhaust speed over diameter, 1/s, `crackle` the skewness of the pressure's rate
    /// of change, and `offsets` how much later each stretch reaches each ear, s.
    pub fn aim(&mut self, pace: f32, crackle: f32, offsets: [[f32; 2]; STRETCHES.len()]) {
        let crackle = 0.1 * crackle;
        // The first signs of crackle are too rare to hear as such.
        let bursts = crackle * (crackle / 0.3).min(1.0);
        for ((stretch, source), offsets) in STRETCHES.iter().zip(&mut self.sources).zip(offsets) {
            let pitch = (stretch.strouhal * pace).clamp(8.0, 0.2 * self.rate);
            let deviation = source.tune(stretch.bursts, pitch, bursts, self.hump_width, self.rate);
            source.gain.aim(stretch.share.sqrt() * source.swell.swell(stretch.swell) / deviation);
            for (tap, offset) in source.taps.iter_mut().zip(offsets) {
                tap.aim(1.0 + (offset * self.rate).clamp(0.0, SHORT as f32 - 4.0));
            }
        }
        self.ahead.aim((MOST_AHEAD * crackle.powf(AHEAD_GROWTH) / pace * self.rate).max(1.0e-4));
    }

    #[inline]
    pub fn step(&mut self) -> [f32; 2] {
        let mut sums = [0.0f32; 2];
        for source in &mut self.sources {
            source.line[self.write % SHORT] = source.step();
            for (sum, tap) in sums.iter_mut().zip(&mut source.taps) {
                *sum += read(&source.line, self.write, tap.next());
            }
        }
        self.write = self.write.wrapping_add(1);
        let ahead = self.ahead.next().max(1.0e-4);
        for (sum, steepener) in sums.iter_mut().zip(&mut self.steepeners) {
            *sum = steepener.step(*sum, ahead);
        }
        sums
    }
}

/// Strouhal number of the first column of `SHAPE`. Each next one is twice the last.
const FIRST_COLUMN: f32 = 0.002;
const COLUMNS: usize = 11;
/// Skewness of each row.
const ROWS: [f32; 4] = [0.0, 3.0, 6.0, 9.6];
/// Level of a third octave of `Turbulence`, dB below the whole. Steepening moves sound upward, so
/// this is measured. The test below fails when it no longer fits, and prints the right one.
const SHAPE: [[f32; COLUMNS]; ROWS.len()] = [
    [-44.9, -30.0, -18.3, -11.5, -12.0, -12.9, -14.5, -13.8, -15.4, -18.0, -28.0],
    [-41.4, -29.3, -18.4, -11.7, -12.2, -13.0, -14.6, -14.3, -16.2, -19.1, -22.8],
    [-37.7, -28.7, -18.3, -12.0, -12.8, -14.2, -16.3, -18.5, -21.3, -24.2, -26.8],
    [-35.0, -27.7, -18.5, -13.2, -15.0, -17.3, -20.2, -23.1, -26.0, -29.0, -31.5],
];

/// Level of the third octave at a Strouhal number, dB below the whole.
pub fn shape(strouhal: f32, crackle: f32) -> f32 {
    let row = ROWS[1..ROWS.len() - 1].iter().position(|r| crackle < *r).unwrap_or(ROWS.len() - 2);
    let down = ((crackle - ROWS[row]) / (ROWS[row + 1] - ROWS[row])).clamp(0.0, 1.0);
    let place = (strouhal / FIRST_COLUMN).max(1.0e-6).log2();
    let column = place.clamp(0.0, COLUMNS as f32 - 2.0) as usize;
    let across = place - column as f32;
    let along = |row: &[f32; COLUMNS]| row[column] + (row[column + 1] - row[column]) * across;
    (along(&SHAPE[row]) * (1.0 - down) + along(&SHAPE[row + 1]) * down).max(-60.0)
}

#[cfg(test)]
#[path = "../tests/common/measure.rs"]
mod measure;

#[cfg(test)]
mod tests {
    use super::*;

    const PACE: f32 = 4_740.0;

    fn measured(crackle: f32) -> Vec<f64> {
        let mut turbulence = Turbulence::new(48_000.0);
        let mut sound = Vec::new();
        for _ in 0..90 * 750 {
            turbulence.aim(PACE, crackle, [[0.0; 2]; STRETCHES.len()]);
            sound.extend((0..crate::dsp::TICK).map(|_| f64::from(turbulence.step()[0])));
        }
        let power = measure::spectrum(&sound[48_000..]);
        (0..COLUMNS).map(|i| measure::third_octave(&power, f64::from(FIRST_COLUMN * PACE) * f64::from(1u32 << i)) - 94.0).collect()
    }

    #[test]
    fn the_shape_table_describes_the_sound() {
        let table: Vec<Vec<f64>> = ROWS.iter().map(|crackle| measured(*crackle)).collect();
        for row in &table {
            println!("    [{}],", row.iter().map(|db| format!("{db:.1}")).collect::<Vec<_>>().join(", "));
        }
        let worst = table.iter().flatten().zip(SHAPE.iter().flatten()).map(|(a, b)| (a - f64::from(*b)).abs()).fold(0.0, f64::max);
        assert!(worst < 1.0, "the table is {worst:.1} dB off");
    }
}
