//! The fingerprint of a state: equal states give equal numbers on every machine.

use crate::chance::mix;

#[derive(Clone, Copy, Debug, Default)]
pub struct Digest(u64);

impl Digest {
    #[inline]
    pub fn word(&mut self, x: u64) {
        self.0 = mix(self.0 ^ x);
    }

    /// Takes in the exact bits, so even the last digit counts.
    #[inline]
    pub fn number(&mut self, x: f64) {
        self.word(x.to_bits());
    }

    pub fn numbers(&mut self, xs: &[f64]) {
        for &x in xs {
            self.number(x);
        }
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}
