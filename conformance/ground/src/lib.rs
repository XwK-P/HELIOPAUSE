//! What the tests of the 120 AU probe and the first console panel share. They run two programs and never call the game's
//! code, but for the sine and cosine that set the lowest point of a test orbit (`kepler::at_periapsis`). README.md says
//! what the programs must understand and answer.

pub mod gauge;
pub mod kepler;
pub mod known;
pub mod panel;
pub mod probe;
pub mod program;
pub mod table;
pub mod vector;

/// 100 ns ticks of TDB since J2000, as the game counts time.
pub type Ticks = i64;
pub const SECOND: Ticks = 10_000_000;
pub const DAY: Ticks = 86_400 * SECOND;
/// Objects affect each other only at multiples of 10 ms (docs/tech/02, section 3).
pub const GRID: Ticks = SECOND / 100;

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

    /// A direction, evenly spread over the sphere.
    pub fn direction(&mut self) -> vector::Vector {
        let (z, turn) = (self.between(-1.0, 1.0), self.between(0.0, std::f64::consts::TAU));
        let across = (1.0 - z * z).sqrt();
        [across * turn.cos(), across * turn.sin(), z]
    }
}
