//! What loud sound does to itself on the way to the listener.
//!
//! High pressure travels faster than low pressure, so each rise in a very loud wave catches up
//! with the fall ahead of it and becomes a shock. A rocket's crackle is this. The arrival of
//! each sample is advanced in proportion to its pressure, and where samples would overtake each
//! other the shock is placed by the equal-area rule. That is the exact solution of the lossless
//! Burgers equation (Hopf and Lax), found here as the upper envelope of a set of lines.

const RING: usize = 8_192;

/// The most a sample may be advanced, as a fraction of the samples held back.
const REACH: f32 = 0.94;

pub struct Steepener {
    /// Samples that a pressure of 1 ran ahead when each sample came in, and that the sample itself runs.
    ahead: Box<[f32; RING]>,
    advance: Box<[f32; RING]>,
    integral: Box<[f64; RING]>,
    /// Indices of the samples that can still win, oldest first.
    front: Box<[u32; RING]>,
    head: u32,
    tail: u32,
    written: u32,
    total: f64,
    last: f32,
    held: u32,
}

impl Steepener {
    pub fn new(rate: f32) -> Self {
        let held = ((rate / 120.0) as u32).clamp(32, RING as u32 / 4);
        let mut steepener = Steepener {
            ahead: Box::new([1.0; RING]),
            advance: Box::new([0.0; RING]),
            integral: Box::new([0.0; RING]),
            front: Box::new([0; RING]),
            head: 0,
            tail: 1,
            written: 0,
            total: 0.0,
            last: 0.0,
            held,
        };
        steepener.silence();
        steepener
    }

    /// Forgets everything.
    pub fn silence(&mut self) {
        self.ahead.fill(1.0);
        self.advance.fill(0.0);
        self.integral.fill(0.0);
        self.front.fill(0);
        (self.head, self.tail, self.written, self.total, self.last) = (0, 1, 0, 0.0, 0.0);
        for _ in 0..self.held {
            self.step(0.0, 1.0);
        }
    }

    /// Samples between input and output.
    pub fn latency(&self) -> f32 {
        self.held as f32
    }

    /// Takes and returns a pressure. A pressure of 1 runs `ahead` samples ahead, which may change
    /// from one sample to the next but is never 0.
    #[inline]
    pub fn step(&mut self, pressure: f32, ahead: f32) -> f32 {
        let limit = REACH * self.held as f32;
        let advance = limit * soft_limit(pressure * ahead / limit);
        self.written = self.written.wrapping_add(1);
        self.total += 0.5 * f64::from(advance + self.last);
        self.last = advance;
        let slot = self.written as usize % RING;
        self.ahead[slot] = ahead;
        self.advance[slot] = advance;
        self.integral[slot] = self.total;
        self.add_candidate();
        self.sample(-(self.held as f32))
    }

    #[inline]
    fn candidate(&self, i: u32) -> u32 {
        self.front[i as usize % RING]
    }

    /// Position of a sample relative to the newest one.
    #[inline]
    fn offset(&self, sample: u32) -> f32 {
        sample.wrapping_sub(self.written) as i32 as f32
    }

    /// The moment, relative to the newest sample, from which `b` wins over the older `a`.
    #[inline]
    fn handover(&self, a: u32, b: u32) -> f32 {
        let area = self.integral[b as usize % RING] - self.integral[a as usize % RING];
        let (from, to) = (self.offset(a), self.offset(b));
        0.5 * (from + to) - area as f32 / (to - from)
    }

    #[inline]
    fn add_candidate(&mut self) {
        while self.tail.wrapping_sub(self.head) >= 2 {
            let last = self.candidate(self.tail.wrapping_sub(1));
            let before = self.candidate(self.tail.wrapping_sub(2));
            if self.handover(before, last) < self.handover(last, self.written) {
                break;
            }
            self.tail = self.tail.wrapping_sub(1);
        }
        self.front[self.tail as usize % RING] = self.written;
        self.tail = self.tail.wrapping_add(1);
    }

    #[inline]
    fn sample(&mut self, moment: f32) -> f32 {
        while self.tail.wrapping_sub(self.head) >= 2 && self.handover(self.candidate(self.head), self.candidate(self.head.wrapping_add(1))) <= moment {
            self.head = self.head.wrapping_add(1);
        }
        let winner = self.candidate(self.head);
        let at = |sample: u32| self.advance[sample as usize % RING];
        let here = at(winner);
        // Slide between samples to the exact place whose arrival is `moment`.
        let miss = moment - self.offset(winner) + here;
        let slope = if miss > 0.0 { at(winner.wrapping_add(1)) - here } else { here - at(winner.wrapping_sub(1)) };
        let slope = slope.min(0.75);
        (here + slope * (miss / (1.0 - slope)).clamp(-1.0, 1.0)) / self.ahead[winner as usize % RING]
    }
}

/// Straight up to about half, then bending so that it never passes 1.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    let size = x.abs();
    if size <= 0.5 {
        return x;
    }
    let over = (size - 0.5) * 2.0;
    (0.5 + 0.5 * over / (1.0 + over)).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steepened(amplitude: f32, period: f32, count: usize) -> Vec<f32> {
        let mut steepener = Steepener::new(48_000.0);
        (0..count).map(|i| steepener.step(amplitude * (std::f32::consts::TAU * i as f32 / period).sin(), 1.0)).collect()
    }

    #[test]
    fn quiet_sound_passes_unchanged_but_late() {
        let out = steepened(0.01, 200.0, 3_000);
        for (i, y) in out.iter().enumerate().skip(1_000) {
            let expected = 0.01 * (std::f32::consts::TAU * (i as f32 - 400.0) / 200.0).sin();
            assert!((y - expected).abs() < 1.0e-4, "{i}: {y} {expected}");
        }
    }

    #[test]
    fn loud_sine_becomes_a_sawtooth_with_the_textbook_height() {
        // Weak-shock theory (Blackstock 1966): the shock's height is P sin(phi) with phi = sigma sin(phi).
        let (peak, period) = (60.0, 200.0);
        let out = steepened(peak, period, 6_000);
        let sigma = std::f32::consts::TAU * peak / period;
        let phi = (0..60).fold(2.0f32, |phi, _| 0.5 * (phi + sigma * phi.sin()));
        let expected = peak * phi.sin();
        let top = out[2_000..].iter().fold(0.0f32, |a, b| a.max(*b));
        assert!((top / expected - 1.0).abs() < 0.01, "{top} {expected}");
        let rises = out[2_000..].windows(2).map(|w| w[1] - w[0]).fold(0.0f32, f32::max);
        let falls = out[2_000..].windows(2).map(|w| w[0] - w[1]).fold(0.0f32, f32::max);
        assert!(rises > 20.0 * falls, "{rises} {falls}");
    }

    #[test]
    fn violent_input_stays_finite_and_limited() {
        let mut steepener = Steepener::new(48_000.0);
        let mut noise = crate::dsp::Noise::new(1);
        for _ in 0..200_000 {
            let y = steepener.step(noise.white() * 500.0, 1.0);
            assert!(y.is_finite() && y.abs() <= 800.0);
        }
    }

    #[test]
    fn a_crackle_that_dies_makes_nothing_louder() {
        let mut steepener = Steepener::new(48_000.0);
        for i in 0..4_000 {
            let ahead = 20.0 * (-(i as f32 - 2_000.0).max(0.0) / 100.0).exp() + 1.0e-4;
            let y = steepener.step((std::f32::consts::TAU * i as f32 / 200.0).sin(), ahead);
            assert!(y.abs() <= 1.01, "{i}: {y}");
        }
    }
}
