//! What the tests of the Stand's core share. README.md says what the program must do to pass them.
//!
//! A test takes what it expects from the documents themselves, so a cell that changes there reaches the test without a change
//! here. The game's own code is only asked, never used to work out what it should have answered.

pub mod anew;
pub mod doc;
pub mod found;
pub mod measure;
pub mod pack;
pub mod words;

/// Repeatable chance for the tests, from the 64-bit mixer of Steele, Lea and Flood (SplitMix).
pub struct Dice(pub u64);

impl Dice {
    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Evenly spread from `low` to `high`.
    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * (self.bits() >> 11) as f64 / (1_u64 << 53) as f64
    }

    pub fn pick(&mut self, count: usize) -> usize {
        (self.bits() % count as u64) as usize
    }
}
