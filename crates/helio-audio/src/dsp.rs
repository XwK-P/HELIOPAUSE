//! Small building blocks: noise, filters and ramps.

use std::f32::consts::{PI, TAU};

/// Samples rendered in one go. Every slow parameter moves in a straight line across a tick.
pub const TICK: usize = 64;
pub type Block = [f32; TICK];

#[derive(Clone, Copy, Debug)]
pub struct Noise {
    state: u32,
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        let mut noise = Noise { state: seed.wrapping_mul(0x9E37_79B9) | 1 };
        for _ in 0..8 {
            noise.bits();
        }
        noise
    }

    #[inline]
    pub fn bits(&mut self) -> u32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state
    }

    /// White noise with a standard deviation of 1.
    #[inline]
    pub fn white(&mut self) -> f32 {
        const SCALE: f32 = 1.732_050_8 / 2_147_483_648.0;
        self.bits() as i32 as f32 * SCALE
    }

    /// Even over 0 to 1.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        self.bits() as f32 / 4_294_967_296.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }

    /// Exponentially distributed with a mean of 1, at most 6.
    pub fn exponential(&mut self) -> f32 {
        -self.unit().max(0.0025).ln()
    }
}

/// Two-pole filter that stays stable while its frequency moves.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    s1: f32,
    s2: f32,
}

pub struct Split {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Svf {
    pub fn new(hz: f32, q: f32, rate: f32) -> Self {
        let mut svf = Svf::default();
        svf.tune(hz, q, rate);
        svf
    }

    pub fn tune(&mut self, hz: f32, q: f32, rate: f32) {
        let g = (PI * (hz / rate).clamp(1.0e-5, 0.47)).tan();
        self.k = 1.0 / q;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    pub fn silence(&mut self) {
        (self.s1, self.s2) = (0.0, 0.0);
    }

    #[inline]
    pub fn step(&mut self, x: f32) -> Split {
        let v3 = x - self.s2;
        let band = self.a1 * self.s1 + self.a2 * v3;
        let low = self.s2 + self.a2 * self.s1 + self.a3 * v3;
        self.s1 = 2.0 * band - self.s1;
        self.s2 = 2.0 * low - self.s2;
        Split { low, band: band * self.k, high: x - self.k * band - low }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    a: f32,
    pub value: f32,
}

impl OnePole {
    pub fn new(hz: f32, rate: f32) -> Self {
        let mut pole = OnePole::default();
        pole.tune(hz, rate);
        pole
    }

    pub fn tune(&mut self, hz: f32, rate: f32) {
        self.a = 1.0 - (-TAU * hz / rate).exp();
    }

    /// What `low` makes of a steady tone: the part in step with it, and the part a quarter turn ahead.
    pub fn response(&self, hz: f32, rate: f32) -> [f32; 2] {
        let kept = 1.0 - self.a;
        let (sin, cos) = (TAU * hz / rate).sin_cos();
        let [x, y] = [1.0 - kept * cos, kept * sin];
        [x, -y].map(|part| self.a * part / (x * x + y * y))
    }

    #[inline]
    pub fn low(&mut self, x: f32) -> f32 {
        self.value += self.a * (x - self.value);
        self.value
    }

    #[inline]
    pub fn high(&mut self, x: f32) -> f32 {
        x - self.low(x)
    }
}

/// Moves in a straight line to its target over one tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glide {
    pub now: f32,
    step: f32,
}

impl Glide {
    pub const ZERO: Glide = Glide { now: 0.0, step: 0.0 };

    pub fn aim(&mut self, target: f32) {
        self.step = (target - self.now) / TICK as f32;
    }

    #[inline]
    pub fn next(&mut self) -> f32 {
        self.now += self.step;
        self.now
    }
}

/// A slow random swing with a standard deviation of 1, stepped once per tick.
#[derive(Clone, Copy, Debug)]
pub struct Wander {
    noise: Noise,
    fast: f32,
    slow: f32,
    a: f32,
    drive: f32,
}

impl Wander {
    pub fn new(hz: f32, rate: f32, seed: u32) -> Self {
        let a = 1.0 - (-TAU * hz * TICK as f32 / rate).exp();
        Wander { noise: Noise::new(seed), fast: 0.0, slow: 0.0, a, drive: (2.0 * a - a * a).sqrt() }
    }

    pub fn tick(&mut self) -> f32 {
        self.fast += self.drive * self.noise.white() - self.a * self.fast;
        self.slow += self.a * (self.fast - self.slow);
        self.slow * std::f32::consts::SQRT_2
    }

    /// An amplitude factor whose mean square is 1. `spread` is its standard deviation in nepers.
    pub fn swell(&mut self, spread: f32) -> f32 {
        (spread * self.tick() - spread * spread).exp()
    }
}

/// Sine of a phase counted in turns, good to one part in a thousand.
#[inline]
pub fn sine(turns: f32) -> f32 {
    let x = turns - (turns + 0.5).floor();
    let y = 8.0 * x - 16.0 * x * x.abs();
    y * (0.775 + 0.225 * y.abs())
}

pub fn from_db(db: f32) -> f32 {
    (db * 0.115_129_255).exp()
}

pub fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far a tick reaches toward a target with the given time constant, 0 to 1.
pub fn reach(seconds: f32, rate: f32) -> f32 {
    1.0 - (-(TICK as f32) / (rate * seconds)).exp()
}

pub struct Stereo {
    pub left: Block,
    pub right: Block,
}

impl Stereo {
    pub const SILENT: Stereo = Stereo { left: [0.0; TICK], right: [0.0; TICK] };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_noise_has_unit_deviation_and_no_offset() {
        let mut noise = Noise::new(3);
        let n = 200_000;
        let (mut sum, mut squares) = (0.0f64, 0.0f64);
        for _ in 0..n {
            let x = f64::from(noise.white());
            sum += x;
            squares += x * x;
        }
        assert!((sum / f64::from(n)).abs() < 0.01);
        assert!((squares / f64::from(n) - 1.0).abs() < 0.01);
    }

    #[test]
    fn wander_has_unit_deviation() {
        let mut wander = Wander::new(4.0, 48_000.0, 5);
        let n = 400_000;
        let squares: f64 = (0..n).map(|_| f64::from(wander.tick()).powi(2)).sum();
        assert!((squares / f64::from(n) - 1.0).abs() < 0.12, "{}", squares / f64::from(n));
    }

    #[test]
    fn sine_is_close() {
        for i in -300..300 {
            let t = i as f32 * 0.013;
            assert!((sine(t) - (TAU * t).sin()).abs() < 1.2e-3);
        }
    }
}
