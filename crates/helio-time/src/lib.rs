//! The campaign clock (docs/tech/02, section 3).
//! (Practice of the merge job, twice.)
#![no_std]

/// 100 ns ticks since the scene's epoch. In a campaign the epoch is J2000 in TDB.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimTime(pub i64);

pub const TICKS_PER_SECOND: i64 = 10_000_000;
/// The 10 ms grid on which commands take hold and objects affect each other.
pub const GRID_TICKS: i64 = TICKS_PER_SECOND / 100;

impl SimTime {
    pub const ZERO: SimTime = SimTime(0);

    /// Seconds since the epoch. For models and drawing, never for bookkeeping.
    pub fn seconds(self) -> f64 {
        self.0 as f64 / TICKS_PER_SECOND as f64
    }

    pub const fn from_millis(ms: i64) -> SimTime {
        SimTime(ms * (TICKS_PER_SECOND / 1000))
    }

    /// The first grid time at or after this one.
    pub fn ceil_to_grid(self) -> SimTime {
        SimTime(-(-self.0).div_euclid(GRID_TICKS) * GRID_TICKS)
    }

    pub const fn plus_ticks(self, ticks: i64) -> SimTime {
        SimTime(self.0 + ticks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_up_to_the_grid() {
        assert_eq!(SimTime(1).ceil_to_grid(), SimTime(GRID_TICKS));
        assert_eq!(SimTime(GRID_TICKS).ceil_to_grid(), SimTime(GRID_TICKS));
        assert_eq!(SimTime(-1).ceil_to_grid(), SimTime(0));
    }
}
