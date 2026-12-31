//! The profiles as the documents give them, as curves in a half-plane: how far along the axis, and how far from it. Nothing
//! here comes from the code that is tested.

use helio_shape::article::Profile;

/// Along the axis, and from it. Meters.
pub type Point = [f64; 2];

/// A piece of a profile. It runs from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub enum Stretch {
    Line(Point, Point),
    /// Around a middle, by the angle from "straight at the axis" toward the axis' direction.
    Arc {
        middle: Point,
        radius: f64,
        until: f64,
    },
    /// From the rim of a dome to its top: how wide and how high it is.
    Dome {
        radius: f64,
        height: f64,
    },
    /// `(1-t)²N + 2t(1-t)Q + t²E` of PRP-M4.
    Parabola(Point, Point, Point),
}

impl Stretch {
    pub fn at(&self, t: f64) -> Point {
        match *self {
            Stretch::Line(a, b) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
            Stretch::Arc { middle, radius, until } => {
                let (sin, cos) = (until * t).sin_cos();
                [middle[0] + radius * sin, middle[1] - radius * cos]
            }
            Stretch::Dome { radius, height } => {
                let (sin, cos) = (t * std::f64::consts::FRAC_PI_2).sin_cos();
                [height * sin, radius * cos]
            }
            Stretch::Parabola(n, q, e) => {
                let mix = |i: usize| (1.0 - t).powi(2) * n[i] + 2.0 * t * (1.0 - t) * q[i] + t * t * e[i];
                [mix(0), mix(1)]
            }
        }
    }

    /// Where it goes there, and how fast by `t`.
    pub fn toward(&self, t: f64) -> Point {
        match *self {
            Stretch::Line(a, b) => [b[0] - a[0], b[1] - a[1]],
            Stretch::Arc { radius, until, .. } => {
                let (sin, cos) = (until * t).sin_cos();
                [until * radius * cos, until * radius * sin]
            }
            Stretch::Dome { radius, height } => {
                let quarter = std::f64::consts::FRAC_PI_2;
                let (sin, cos) = (t * quarter).sin_cos();
                [quarter * height * cos, -quarter * radius * sin]
            }
            Stretch::Parabola(n, q, e) => {
                let mix = |i: usize| 2.0 * (1.0 - t) * (q[i] - n[i]) + 2.0 * t * (e[i] - q[i]);
                [mix(0), mix(1)]
            }
        }
    }

    /// How fast its direction turns by `t`, radians. Below 0 where it turns toward the axis.
    pub fn turning(&self, t: f64) -> f64 {
        let [along, away] = self.toward(t);
        let bend = match *self {
            Stretch::Line(..) => [0.0, 0.0],
            Stretch::Arc { radius, until, .. } => {
                let (sin, cos) = (until * t).sin_cos();
                [-until * until * radius * sin, until * until * radius * cos]
            }
            Stretch::Dome { radius, height } => {
                let quarter = std::f64::consts::FRAC_PI_2;
                let (sin, cos) = (t * quarter).sin_cos();
                [-quarter * quarter * height * sin, -quarter * quarter * radius * cos]
            }
            Stretch::Parabola(n, q, e) => [0, 1].map(|i| 2.0 * (e[i] - 2.0 * q[i] + n[i])),
        };
        (along * bend[1] - away * bend[0]) / (along * along + away * away)
    }

    /// Away from the axis, at right angles to it, one long.
    pub fn outward(&self, t: f64) -> Point {
        let [along, away] = self.toward(t);
        let long = along.hypot(away);
        [-away / long, along / long]
    }

    /// The same place, so far out along the normal.
    pub fn out(&self, t: f64, by: f64) -> Point {
        let (at, normal) = (self.at(t), self.outward(t));
        [at[0] + by * normal[0], at[1] + by * normal[1]]
    }
}

/// The angles of a bell at both ends of its parabola, in degrees, by the logarithm of its area ratio (PRP-M4).
const BELL: [[f64; 3]; 6] = [[4.0, 25.0, 14.0], [10.0, 29.0, 11.0], [20.0, 31.0, 9.0], [40.0, 33.0, 8.0], [80.0, 34.0, 7.0], [200.0, 35.0, 6.0]];
/// The arc behind the throat, in throat radii.
const ARC: f64 = 0.382;
/// The angle of the cone that the length of a bell is counted from.
const CONE: f64 = 15.0;
/// The half-angle of the cone from the chamber to the throat.
const CHAMBER_CONE: f64 = 30.0;

fn angles(ratio: f64) -> [f64; 2] {
    let last = BELL.len() - 1;
    let above = BELL.iter().position(|row| ratio < row[0]); // not a limit: which two rows of the table it lies between
    match above {
        Some(0) => [BELL[0][1], BELL[0][2]],
        None => [BELL[last][1], BELL[last][2]],
        Some(row) => {
            let (low, high) = (BELL[row - 1], BELL[row]);
            let share = (ratio / low[0]).ln() / (high[0] / low[0]).ln();
            [low[1] + (high[1] - low[1]) * share, low[2] + (high[2] - low[2]) * share]
        }
    }
}

/// From the throat to the exit.
fn bell(throat: f64, exit: f64, percent: f64) -> Vec<Stretch> {
    let (small, large) = (throat / 2.0, exit / 2.0);
    let [start, end] = angles((exit / throat).powi(2)).map(f64::to_radians);
    let arc = Stretch::Arc { middle: [0.0, small + ARC * small], radius: ARC * small, until: start };
    let n = arc.at(1.0);
    let e = [percent / 100.0 * (large - small) / CONE.to_radians().tan(), large];
    // Where the tangents at both ends cross.
    let (rise, fall) = (start.tan(), end.tan());
    let along = (e[1] - n[1] + rise * n[0] - fall * e[0]) / (rise - fall);
    let q = [along, n[1] + rise * (along - n[0])];
    let crosses = n[0] < along && along < e[0]; // not a limit: whether PRP-M4 wants a parabola or a straight line
    vec![arc, if crosses { Stretch::Parabola(n, q, e) } else { Stretch::Line(n, e) }]
}

/// How long the cone from the chamber to the throat is.
pub fn cone_length(throat: f64, contraction: f64) -> f64 {
    throat / 2.0 * (contraction.sqrt() - 1.0) / CHAMBER_CONE.to_radians().tan()
}

/// The least characteristic length that a chamber can have: what its cone holds over the area of the throat.
pub fn least_length(throat: f64, contraction: f64) -> f64 {
    cone_length(throat, contraction) * (contraction + contraction.sqrt() + 1.0) / 3.0
}

/// From the injector to the throat, with the volume that the characteristic length asks for (PRP-M4).
pub fn chamber_length(throat: f64, contraction: f64, characteristic: f64) -> f64 {
    cone_length(throat, contraction) + (characteristic - least_length(throat, contraction)) / contraction
}

/// The whole profile, from its first end on. `at` of a piece is the middle of that end.
pub fn stretches(profile: &Profile) -> Vec<Stretch> {
    match *profile {
        Profile::Bell { throat, exit, length_percent } => bell(throat, exit, length_percent),
        Profile::Chamber { throat, contraction, length } => {
            let (wide, narrow) = (throat / 2.0 * contraction.sqrt(), throat / 2.0);
            let straight = length - cone_length(throat, contraction);
            vec![Stretch::Line([0.0, wide], [straight, wide]), Stretch::Line([straight, wide], [length, narrow])]
        }
        Profile::Dome { diameter, aspect } => vec![Stretch::Dome { radius: diameter / 2.0, height: aspect * diameter / 2.0 }],
        Profile::Cylinder { diameter, length } => vec![Stretch::Line([0.0, diameter / 2.0], [length, diameter / 2.0])],
        Profile::Cone { from, to, length } => vec![Stretch::Line([0.0, from / 2.0], [length, to / 2.0])],
        Profile::Points(ref all) => all.windows(2).map(|two| Stretch::Line(two[0], two[1])).collect(),
    }
}

/// How long a profile is along its axis.
pub fn length(profile: &Profile) -> f64 {
    stretches(profile).last().map_or(f64::NAN, |last| last.at(1.0)[0])
}
