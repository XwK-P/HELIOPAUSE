//! From pascals to loudspeakers.
//!
//! The real distance between a desert night and a rocket engine is about 95 dB, and no living room
//! can play it. An ear adapts: a window of loudness follows the loudest sound present, tightens
//! within a few hundredths of a second and relaxes over several seconds. All it ever does to the
//! sound is turn it up or down, so it adds no distortion.

use crate::dsp::{Block, Glide, Stereo, Svf, TICK, from_db, reach};

// The sheet gives the window's three widths and where the roar and the night sit (5.4). The rest is
// Tuned by judgment and open until the first review of the scene (section 11).

/// Loudness of the roar at 60 m and of the undisturbed night, in dB over 20 µPa after the
/// weighting of ITU-R BS.1770, both ears summed.
const ROAR: f32 = 134.0;
const NIGHT: f32 = 38.0;
/// How far below the roar the night sits, beyond the window's own width, dB. Tuned by
/// judgment to the sheet's 35 to 40 loudness units at the default range.
const NIGHT_BELOW_WINDOW: f32 = 7.0;
/// Where the loudest seconds of the roar sit, LUFS. Tuned by judgment to the sheet's -12.
const ROAR_LUFS: f32 = -12.2;
/// The most that a sound may stand above the window, dB. The window jumps the rest of the way.
/// Tuned by judgment.
const MOST_ABOVE_DB: f32 = 14.0;
/// Time constants, s. Tuned by judgment; `RELAX` also to AUD-07's 8 to 15 s.
const TIGHTEN: f32 = 0.025;
/// The last few decibels take longer, so that a sudden roar arrives louder than it stays.
/// Tuned by judgment.
const STARTLE_DB: f32 = 5.0;
const SETTLE: f32 = 0.45;
const RELAX: f32 = 2.1;
/// While the picture has just cut elsewhere. Tuned by judgment.
const REFOCUS: f32 = 0.12;

/// The weighting that loudness meters use: less bass, more presence.
struct Weighting {
    shelf: Svf,
    floor: Svf,
}

impl Weighting {
    fn new(rate: f32) -> Self {
        Weighting { shelf: Svf::new(1_682.0, 0.707, rate), floor: Svf::new(38.1, 0.5, rate) }
    }

    #[inline]
    fn step(&mut self, x: f32) -> f32 {
        let split = self.shelf.step(x);
        self.floor.step(split.low + 1.259 * split.band + 1.585 * split.high).high
    }
}

pub struct Ear {
    weightings: [Weighting; 2],
    square: f32,
    /// Top of the window, dB.
    top: f32,
    gain: Glide,
    refocus: f32,
    limiter: Limiter,
    rate: f32,
}

impl Ear {
    pub fn new(rate: f32) -> Self {
        Ear {
            weightings: [Weighting::new(rate), Weighting::new(rate)],
            square: 0.0,
            top: NIGHT,
            gain: Glide::default(),
            refocus: 0.0,
            limiter: Limiter::new(rate),
            rate,
        }
    }

    /// Lets the ear settle quickly on a new place.
    pub fn refocus(&mut self) {
        self.refocus = 0.5;
    }

    pub fn hear(&mut self, sound: &mut Stereo, window: f32) {
        let mut square = 0.0;
        for (weighting, block) in self.weightings.iter_mut().zip([&sound.left, &sound.right]) {
            square += block.iter().map(|x| weighting.step(*x).powi(2)).sum::<f32>() / TICK as f32;
        }
        let decibels = |square: f32| 10.0 * (square / 4.0e-10).max(1.0).log10();
        let square = square.min(1.0e12);
        self.square += (square - self.square) * reach(0.012, self.rate);
        self.top = self.top.max(decibels(square) - MOST_ABOVE_DB);
        let level = decibels(self.square).max(NIGHT - 6.0);
        self.refocus -= TICK as f32 / self.rate;
        let relax = if self.refocus > 0.0 { REFOCUS } else { RELAX };
        if level > self.top + STARTLE_DB {
            self.top += (level - STARTLE_DB - self.top) * reach(TIGHTEN, self.rate);
        }
        self.top += (level - self.top) * reach(if level > self.top { SETTLE } else { relax }, self.rate);
        self.gain.aim(from_db(speaker_level(self.top, window) - self.top + 94.0 + 0.691));
        for (left, right) in sound.left.iter_mut().zip(&mut sound.right) {
            let gain = self.gain.next();
            *left *= gain;
            *right *= gain;
        }
        self.limiter.apply(sound);
    }
}

/// Where the top of the window lands on the speakers, LUFS.
fn speaker_level(top: f32, window: f32) -> f32 {
    let slope = (window + NIGHT_BELOW_WINDOW) / (ROAR - NIGHT);
    let slope = if top > ROAR { 0.4 * slope } else { slope };
    ROAR_LUFS + slope * (top - ROAR)
}

/// Peaks stay under this, between the samples too: 1.3 dB below full scale.
const CEILING: f32 = 0.861;
/// Hard stop at 1 dB below full scale, for what the peak meter's filter can't see.
const STOP: f32 = 0.891;
/// Time in which the limiter lets go, s. Tuned by judgment.
const RELEASE: f32 = 0.09;
const TAPS: usize = 12;
const HOLD: usize = TICK + TAPS / 2;

/// Turns the sound down in time for each peak, looking one tick ahead.
struct Limiter {
    late: [[f32; HOLD]; 2],
    history: [[f32; TAPS]; 2],
    /// Weights that give the values a quarter, a half and three quarters of the way between samples.
    between: [[f32; TAPS]; 3],
    needed: f32,
    gain: f32,
    release: f32,
}

impl Limiter {
    fn new(rate: f32) -> Self {
        let between = [0.25f32, 0.5, 0.75].map(|part| {
            std::array::from_fn(|i| {
                let x = i as f32 - (TAPS / 2 - 1) as f32 - part;
                let angle = std::f32::consts::PI * x;
                let window = (std::f32::consts::PI * x / TAPS as f32).cos();
                if x.abs() < 1.0e-6 { 1.0 } else { angle.sin() / angle * window * window }
            })
        });
        Limiter { late: [[0.0; HOLD]; 2], history: [[0.0; TAPS]; 2], between, needed: 1.0, gain: 1.0, release: reach(RELEASE, rate) }
    }

    fn apply(&mut self, sound: &mut Stereo) {
        let peak = self.true_peak(0, &sound.left).max(self.true_peak(1, &sound.right));
        let next_needed = if peak > CEILING { CEILING / peak } else { 1.0 };
        let recovered = self.gain + (1.0 - self.gain) * self.release;
        let next_gain = recovered.min(self.needed).min(next_needed);
        for (late, block) in self.late.iter_mut().zip([&mut sound.left, &mut sound.right]) {
            let step = (next_gain - self.gain) / TICK as f32;
            let mut gain = self.gain;
            let mut both = [0.0; HOLD + TICK];
            both[..HOLD].copy_from_slice(late);
            both[HOLD..].copy_from_slice(&block[..]);
            for (out, x) in block.iter_mut().zip(&both) {
                gain += step;
                *out = (x * gain).clamp(-STOP, STOP);
            }
            late.copy_from_slice(&both[TICK..]);
        }
        (self.gain, self.needed) = (next_gain, next_needed);
    }

    fn true_peak(&mut self, side: usize, block: &Block) -> f32 {
        let history = &mut self.history[side];
        let mut peak = 0.0f32;
        for x in block {
            history.copy_within(1.., 0);
            history[TAPS - 1] = *x;
            peak = peak.max(x.abs());
            for weights in &self.between {
                let value: f32 = weights.iter().zip(history.iter()).map(|(w, h)| w * h).sum();
                peak = peak.max(value.abs());
            }
        }
        peak
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::Noise;

    #[test]
    fn nothing_passes_the_ceiling() {
        let mut ear = Ear::new(48_000.0);
        let mut noise = Noise::new(9);
        for tick in 0..20_000u32 {
            let loud = 10f32.powi((tick / 300 % 12) as i32 - 5);
            let mut sound = Stereo::SILENT;
            for i in 0..TICK {
                sound.left[i] = noise.white() * loud;
                sound.right[i] = noise.white().powi(3) * loud;
            }
            ear.hear(&mut sound, 30.0);
            for x in sound.left.iter().chain(&sound.right) {
                assert!(x.is_finite() && x.abs() <= STOP);
            }
        }
    }

    #[test]
    fn weighting_follows_bs_1770() {
        // Gains of the standard's two filters, dB.
        for (hz, expected) in [(38.0, -6.1), (100.0, -1.1), (1_000.0, 0.7), (4_000.0, 4.0), (10_000.0, 4.0)] {
            let mut weighting = Weighting::new(48_000.0);
            let mut square = 0.0;
            for i in 0..96_000 {
                let y = weighting.step((std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin());
                square += if i >= 48_000 { f64::from(y * y) } else { 0.0 };
            }
            let db = 10.0 * (square / 24_000.0).log10();
            assert!((db - expected).abs() < 0.6, "{hz} Hz: {db}");
        }
    }
}
