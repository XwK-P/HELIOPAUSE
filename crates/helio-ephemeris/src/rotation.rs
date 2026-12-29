//! How the bodies turn (ORB-M1), from NASA's constants file pck00011.

use alloc::vec::Vec;

use helio_frames::Axes;
use helio_math::{DVec3, PI, cos, floor, max, sin};
use helio_time::{Moment, SimDuration, SimTime, TICKS_PER_DAY};
use helio_units::{DAYS_PER_CENTURY, degrees};

/// A wobble around the even motion. The angle is θ₀ + θ₁T + θ₂T², with T in Julian centuries from J2000.
pub struct Term {
    /// Degrees, by the power of T.
    pub angle: [f64; 3],
    /// How far it moves the right ascension and the prime meridian with the sine of the angle, and the declination with its
    /// cosine, degrees.
    pub right_ascension: f64,
    pub declination: f64,
    pub meridian: f64,
}

/// Degrees, by the power of the time: centuries from J2000 for the pole, days for the prime meridian.
pub struct Rotation {
    pub right_ascension: [f64; 3],
    pub declination: [f64; 3],
    pub meridian: [f64; 3],
    pub terms: Vec<Term>,
}

fn polynomial(c: &[f64; 3], x: f64) -> f64 {
    c[0] + x * (c[1] + x * c[2])
}

/// Within a turn, so that the sine of a large angle loses nothing more.
fn radians(angle: f64) -> f64 {
    degrees(angle - 360.0 * floor(angle / 360.0))
}

impl Rotation {
    pub fn axes(&self, at: Moment) -> Axes {
        let days = at.ticks_since(SimTime::ZERO) / TICKS_PER_DAY as f64;
        let (right_ascension, declination, meridian) = self.angles(days / DAYS_PER_CENTURY);
        Axes::from_pole(degrees(right_ascension), degrees(declination), radians(polynomial(&self.meridian, days) + meridian))
    }

    pub fn pole(&self, at: Moment) -> DVec3 {
        let (right_ascension, declination, _) = self.angles(at.ticks_since(SimTime::ZERO) / TICKS_PER_DAY as f64 / DAYS_PER_CENTURY);
        let (a, d) = (degrees(right_ascension), degrees(declination));
        DVec3::new(cos(d) * cos(a), cos(d) * sin(a), sin(d))
    }

    /// The right ascension and declination of the pole, and by how much the wobble moves the prime meridian, degrees.
    fn angles(&self, centuries: f64) -> (f64, f64, f64) {
        let even = (polynomial(&self.right_ascension, centuries), polynomial(&self.declination, centuries), 0.0);
        self.terms.iter().fold(even, |(a, d, w), term| {
            let angle = radians(polynomial(&term.angle, centuries));
            (a + term.right_ascension * sin(angle), d + term.declination * cos(angle), w + term.meridian * sin(angle))
        })
    }

    /// For how long the pole is a polynomial of degree 6 to about 1e-13 radians: until its fastest wobble has turned by half a
    /// radian. The largest wobble that is fast enough to matter is 1e-4 radians.
    pub fn smooth_for(&self) -> SimDuration {
        let moves_the_pole = |term: &&Term| term.right_ascension != 0.0 || term.declination != 0.0;
        let fastest = self.terms.iter().filter(moves_the_pole).map(|term| term.angle[1].abs()).fold(0.0, max);
        // Never above a quarter of a year, which also keeps the division from failing.
        let days = 90.0 / PI * DAYS_PER_CENTURY / max(fastest, 36_000.0 / PI);
        SimDuration((days * TICKS_PER_DAY as f64) as i64)
    }
}
