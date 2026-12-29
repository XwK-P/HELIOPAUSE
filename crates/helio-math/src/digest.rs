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

    pub fn text(&mut self, text: &str) {
        self.word(text.len() as u64);
        for bytes in text.as_bytes().chunks(8) {
            self.word(bytes.iter().fold(0, |sum, byte| sum << 8 | u64::from(*byte)));
        }
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}
