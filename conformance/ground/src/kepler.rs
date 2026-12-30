//! Motion around one body in closed form, on an ellipse. The answer that a numerical flight is compared with.

use helio_math::{cos, sin};

use crate::vector::{Vector, dot, length, plus, times};

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub r: Vector,
    pub v: Vector,
}

/// An ellipse through a state, around a body of this GM (m³/s²).
#[derive(Clone, Copy, Debug)]
pub struct Ellipse {
    gm: f64,
    start: State,
    /// Half the long axis, m.
    pub a: f64,
    /// Mean motion, rad/s.
    pub n: f64,
    /// Eccentricity times the cosine and the sine of the eccentric anomaly at the start.
    along: f64,
    across: f64,
}

impl Ellipse {
    pub fn through(start: State, gm: f64) -> Ellipse {
        let distance = length(start.r);
        let a = 1.0 / (2.0 / distance - dot(start.v, start.v) / gm);
        let across = dot(start.r, start.v) / (gm * a).sqrt();
        Ellipse { gm, start, a, n: (gm / (a * a * a)).sqrt(), along: 1.0 - distance / a, across }
    }

    pub fn eccentricity(&self) -> f64 {
        self.along.hypot(self.across)
    }

    pub fn period(&self) -> f64 {
        std::f64::consts::TAU / self.n
    }

    /// Seconds from the start back to the last periapsis, as a positive number or zero, at most one period.
    pub fn since_periapsis(&self) -> f64 {
        let anomaly = self.across.atan2(self.along);
        (anomaly - self.across).rem_euclid(std::f64::consts::TAU) / self.n
    }

    /// The state `seconds` after the start.
    pub fn after(&self, seconds: f64) -> State {
        let (mean, (e_cos, e_sin)) = (self.n * seconds, (self.along, self.across));
        // The change of the eccentric anomaly, by Newton's method. It settles in under ten rounds on every orbit used here.
        let mut change = mean;
        for _ in 0..40 {
            let (sin, cos) = change.sin_cos();
            change -= (change - e_cos * sin + e_sin * (1.0 - cos) - mean) / (1.0 - e_cos * cos + e_sin * sin);
        }
        let (sin, cos) = change.sin_cos();
        let first = length(self.start.r);
        let now = self.a * (1.0 - e_cos * cos + e_sin * sin);
        let f = 1.0 - self.a / first * (1.0 - cos);
        let g = seconds - (change - sin) / self.n;
        let f_rate = -(self.gm * self.a).sqrt() / (now * first) * sin;
        let g_rate = 1.0 - self.a / now * (1.0 - cos);
        let mix = |p: f64, q: f64| plus(times(p, self.start.r), times(q, self.start.v));
        State { r: mix(f, g), v: mix(f_rate, g_rate) }
    }
}

/// A state at periapsis from the lowest and highest distance and three turns in radians: tilt of the orbit, the direction
/// in which it rises through the plane of the first two axes, and the angle from there to periapsis.
///
/// With the sine of `helio-math`, so a flight starts alike on every machine, down to the last bit. The systems' own differ
/// there, and a day later the flight has made micrometers of that (docs/tech/evidence/x08-same-bits.md).
pub fn at_periapsis(low: f64, high: f64, tilt: f64, node: f64, along: f64, gm: f64) -> State {
    let speed = (2.0 * gm * high / (low * (low + high))).sqrt();
    let ((st, ct), (sn, cn), (sa, ca)) = ((sin(tilt), cos(tilt)), (sin(node), cos(node)), (sin(along), cos(along)));
    let out = [cn * ca - sn * sa * ct, sn * ca + cn * sa * ct, sa * st];
    let ahead = [-cn * sa - sn * ca * ct, -sn * sa + cn * ca * ct, ca * st];
    State { r: times(low, out), v: times(speed, ahead) }
}
