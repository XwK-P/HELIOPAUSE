//! The campaign clock (docs/tech/02, section 3).
#![no_std]

mod utc;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
pub use utc::from_utc;

/// 100 ns ticks since the scene's epoch. In a campaign the epoch is J2000 in TDB.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimTime(pub i64);

/// A length of time in the same ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SimDuration(pub i64);

pub const TICKS_PER_SECOND: i64 = 10_000_000;
/// The 10 ms grid on which commands take hold and objects affect each other.
pub const GRID_TICKS: i64 = TICKS_PER_SECOND / 100;
pub const TICKS_PER_DAY: i64 = 86_400 * TICKS_PER_SECOND;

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

    /// The last grid time at or before this one.
    pub fn floor_to_grid(self) -> SimTime {
        SimTime(self.0.div_euclid(GRID_TICKS) * GRID_TICKS)
    }

    pub fn is_on_grid(self) -> bool {
        self.0 % GRID_TICKS == 0
    }

    pub const fn plus_ticks(self, ticks: i64) -> SimTime {
        SimTime(self.0 + ticks)
    }

    pub const fn plus(self, d: SimDuration) -> SimTime {
        SimTime(self.0 + d.0)
    }

    pub const fn since(self, earlier: SimTime) -> SimDuration {
        SimDuration(self.0 - earlier.0)
    }
}

impl SimDuration {
    pub const fn from_seconds(s: i64) -> SimDuration {
        SimDuration(s * TICKS_PER_SECOND)
    }

    pub fn seconds(self) -> f64 {
        self.0 as f64 / TICKS_PER_SECOND as f64
    }
}

impl Hashed for SimTime {
    fn walk(&self, d: &mut Digest) {
        d.word(self.0 as u64);
    }
}

impl Hashed for SimDuration {
    fn walk(&self, d: &mut Digest) {
        d.word(self.0 as u64);
    }
}

/// A time between two ticks, for the inner stages of an integrator step. No precision is lost however far J2000 is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub tick: SimTime,
    /// The part of a tick that has passed since, from 0 to below 1.
    pub part: f64,
}

impl Moment {
    /// Some way into a stretch of time that starts at `start`.
    pub fn within(start: SimTime, length: SimDuration, way: f64) -> Moment {
        let ticks = way * length.0 as f64;
        let whole = helio_math::floor(ticks);
        Moment { tick: start.plus_ticks(whole as i64), part: ticks - whole }
    }

    /// Ticks since an earlier time.
    pub fn ticks_since(self, earlier: SimTime) -> f64 {
        (self.tick.0 - earlier.0) as f64 + self.part
    }
}

impl From<SimTime> for Moment {
    fn from(tick: SimTime) -> Moment {
        Moment { tick, part: 0.0 }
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
        assert_eq!([-1, 0, 1].map(|t| SimTime(t).floor_to_grid()), [SimTime(-GRID_TICKS), SimTime(0), SimTime(0)]);
        assert!(SimTime(-GRID_TICKS).is_on_grid() && !SimTime(1 - GRID_TICKS).is_on_grid());
    }

    #[test]
    fn the_end_of_a_stretch_is_a_whole_tick() {
        let (start, length) = (SimTime(-15_463_440_000_000_001), SimDuration(777_777_777_777));
        assert_eq!(Moment::within(start, length, 1.0), Moment::from(start.plus(length)));
        let middle = Moment::within(start, length, 0.5);
        assert_eq!((middle.ticks_since(start), middle.part), (388_888_888_888.5, 0.5));
    }
}
