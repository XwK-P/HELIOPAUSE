//! Reference frames and the changes between them (docs/simulation/00-foundations.md, section 3).
//!
//! All inertial axes are parallel to the International Celestial Reference Frame (ICRF), so two of these frames differ
//! only by where they start and how that point moves.
#![no_std]

use core::ops::{Add, Mul, Sub};

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_math::{DVec3, cos, sin};

/// A body of the sky, by its number in the ephemeris.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BodyId(pub u16);

impl Hashed for BodyId {
    fn walk(&self, d: &mut Digest) {
        self.0.walk(d);
    }
}

/// Where a frame with inertial axes starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FrameId {
    /// The Solar System's barycenter.
    Barycentric,
    /// The center of a body, or of the mass of a planet and its moons.
    Body(BodyId),
}

/// A place and how it moves, m and m/s along the ICRF axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub r: DVec3,
    pub v: DVec3,
}

impl State {
    pub fn is_finite(self) -> bool {
        self.r.is_finite() && self.v.is_finite()
    }
}

impl Hashed for State {
    fn walk(&self, d: &mut Digest) {
        self.r.walk(d);
        self.v.walk(d);
    }
}

impl Add for State {
    type Output = State;
    fn add(self, o: State) -> State {
        State { r: self.r + o.r, v: self.v + o.v }
    }
}

impl Sub for State {
    type Output = State;
    fn sub(self, o: State) -> State {
        State { r: self.r - o.r, v: self.v - o.v }
    }
}

impl Mul<f64> for State {
    type Output = State;
    fn mul(self, s: f64) -> State {
        State { r: self.r * s, v: self.v * s }
    }
}

/// What to add to a `State` in one frame to see the same craft from another. A `State` doesn't say which frame it is in, so
/// whoever holds one changes its frame through this alone, and a debug build compares the frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shift {
    pub from: FrameId,
    pub to: FrameId,
    pub by: State,
}

impl Shift {
    /// The state from the new frame. `held_in` is the frame that its holder knows it to be in.
    pub fn apply(self, state: State, held_in: FrameId) -> State {
        debug_assert!(self.from == held_in, "a state in {held_in:?} was taken for one in {:?}", self.from);
        if self.from == self.to && self.by == State::default() { state } else { state + self.by }
    }
}

/// The axes that turn with a body, each along the ICRF axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    /// Through the prime meridian, on the equator.
    pub prime: DVec3,
    /// A quarter of a turn east of it.
    pub east: DVec3,
    pub pole: DVec3,
}

impl Axes {
    /// Those of the ICRF, for a body that doesn't turn.
    pub const ICRF: Axes = Axes { prime: DVec3::new(1.0, 0.0, 0.0), east: DVec3::new(0.0, 1.0, 0.0), pole: DVec3::new(0.0, 0.0, 1.0) };

    /// From the right ascension and declination of the pole and the angle of the prime meridian, in radians, as the
    /// International Astronomical Union defines them.
    pub fn from_pole(right_ascension: f64, declination: f64, meridian: f64) -> Axes {
        let (sa, ca) = (sin(right_ascension), cos(right_ascension));
        let (sd, cd) = (sin(declination), cos(declination));
        let (sw, cw) = (sin(meridian), cos(meridian));
        // Where the body's equator rises through that of the ICRF, and a quarter of a turn on.
        let node = DVec3::new(-sa, ca, 0.0);
        let beyond = DVec3::new(-sd * ca, -sd * sa, cd);
        Axes { prime: node * cw + beyond * sw, east: beyond * cw - node * sw, pole: DVec3::new(cd * ca, cd * sa, sd) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helio_math::PI;

    fn close(a: DVec3, b: DVec3) -> bool {
        (a - b).largest() < 1e-15
    }

    #[test]
    fn a_shift_adds_what_lies_between_two_frames() {
        let one = State { r: DVec3::new(1.0, 2.0, 3.0), v: DVec3::new(0.5, 0.0, 0.0) };
        let shift = Shift { from: FrameId::Barycentric, to: FrameId::Body(BodyId(3)), by: one };
        assert_eq!(shift.apply(one, FrameId::Barycentric), one * 2.0);
    }

    #[test]
    #[should_panic(expected = "was taken for one in")]
    #[cfg(debug_assertions)]
    fn a_state_in_another_frame_is_refused() {
        let shift = Shift { from: FrameId::Barycentric, to: FrameId::Body(BodyId(3)), by: State::default() };
        shift.apply(State::default(), FrameId::Body(BodyId(4)));
    }

    #[test]
    fn a_pole_above_the_icrf_only_turns() {
        // The node is at right ascension 90° + α, so a prime meridian at 270° − α points along the first axis.
        let axes = Axes::from_pole(0.0, PI / 2.0, -PI / 2.0);
        assert!(close(axes.prime, Axes::ICRF.prime) && close(axes.east, Axes::ICRF.east) && close(axes.pole, Axes::ICRF.pole));
    }

    #[test]
    fn axes_are_square_and_right_handed() {
        let axes = Axes::from_pole(5.0, -0.4, 2.0);
        assert!(close(axes.prime.cross(axes.east), axes.pole) && close(axes.east.cross(axes.pole), axes.prime));
        assert!((axes.prime.length() - 1.0).abs() < 1e-15);
        assert!(close(axes.pole, DVec3::new(cos(-0.4) * cos(5.0), cos(-0.4) * sin(5.0), sin(-0.4))));
    }
}
