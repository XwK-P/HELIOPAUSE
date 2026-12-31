//! Volumes, areas and moments of a wall of the same thickness everywhere along the normal of its profile. The wall runs from
//! the inside of the profile outward, and its ends are cut along the normal.
//!
//! Every number comes from two ways: from the formulas of the document, and from an integral over the profile that knows
//! nothing of them.

use std::f64::consts::PI;

use helio_shape::article::Profile;

use crate::contour::{Point, Stretch, stretches};

/// The points and weights of Gauss and Legendre, for polynomials up to the degree 15.
const GAUSS: [[f64; 2]; 4] = [
    [0.183_434_642_495_649_8, 0.362_683_783_378_362],
    [0.525_532_409_916_329, 0.313_706_645_877_887_3],
    [0.796_666_477_413_626_7, 0.222_381_034_453_374_48],
    [0.960_289_856_497_536_3, 0.101_228_536_290_376_26],
];
/// A stretch is cut into so many parts. A quarter of an ellipse comes out to the last digits then.
const PARTS: usize = 24;

fn integral(parts: usize, from: f64, to: f64, of: impl Fn(f64) -> f64) -> f64 {
    let half = (to - from) / parts as f64 / 2.0;
    let part = |i: usize| {
        let middle = from + (2 * i + 1) as f64 * half;
        GAUSS.iter().map(|[at, weight]| weight * (of(middle - at * half) + of(middle + at * half))).sum::<f64>() * half
    };
    (0..parts).map(part).sum()
}

/// What a wall amounts to, about the axis of its profile.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub volume: f64,
    pub outside: f64,
    pub inside: f64,
    /// How far its middle is from the first end of the profile.
    pub middle: f64,
    /// About that middle: along the axis, and along any line across it.
    pub second: [f64; 2],
}

impl Wall {
    /// From `from` to `to` outside the profile.
    pub fn of(profile: &Profile, from: f64, to: f64) -> Wall {
        let all = stretches(profile);
        // Over the wall: f of the place along the axis and away from it.
        let over = |f: &dyn Fn(Point) -> f64| -> f64 {
            all.iter().map(|stretch| integral(PARTS, 0.0, 1.0, |t| integral(1, from, to, |by| f(stretch.out(t, by)) * swept(stretch, t, by)))).sum()
        };
        let area = |by: f64| -> f64 { all.iter().map(|stretch| integral(PARTS, 0.0, 1.0, |t| swept(stretch, t, by))).sum() };
        let volume = over(&|_| 1.0);
        let middle = over(&|at| at[0]) / volume;
        let second = [over(&|at| (at[0] - middle).powi(2)), over(&|at| at[1] * at[1] / 2.0)];
        Wall { volume, outside: area(to), inside: area(from), middle, second }
    }

    /// By the formulas for a surface with a constant distance (Steiner), as far as there are any for this profile. The
    /// integral of the mean curvature of an ellipsoid of revolution is `2π (b + a² acos(b/a) / √(a² - b²))`.
    pub fn by_formula(profile: &Profile, from: f64, to: f64) -> Option<[f64; 3]> {
        // Of the profile itself: its area, the integral of its mean curvature, and that of its other curvature.
        let [area, mean, gauss] = match *profile {
            Profile::Cylinder { diameter, length } => [PI * diameter * length, PI * length, 0.0],
            Profile::Cone { from, to, length } => {
                let slant = length.hypot((to - from) / 2.0);
                [PI * (from + to) / 2.0 * slant, PI * length, 0.0]
            }
            Profile::Dome { diameter, aspect } => {
                let (a, b) = (diameter / 2.0, aspect * diameter / 2.0);
                if aspect.to_bits() == 1.0_f64.to_bits() {
                    [2.0 * PI * a * a, 2.0 * PI * a, 2.0 * PI]
                } else {
                    let flat = (1.0 - aspect * aspect).sqrt();
                    [PI * a * a * (1.0 + aspect * aspect / flat * flat.atanh()), PI * (b + a * aspect.acos() / flat), 2.0 * PI]
                }
            }
            _ => return None,
        };
        let below = |by: f64| area * by + mean * by.powi(2) + gauss * by.powi(3) / 3.0;
        let at = |by: f64| area + 2.0 * mean * by + gauss * by * by;
        Some([below(to) - below(from), at(to), at(from)])
    }
}

/// The area that a step of the profile sweeps around the axis, this far outside it.
fn swept(stretch: &Stretch, t: f64, by: f64) -> f64 {
    let [along, away] = stretch.toward(t);
    // Where the profile turns toward the axis, the way outside it is the longer one.
    2.0 * PI * stretch.out(t, by)[1] * (along.hypot(away) - by * stretch.turning(t))
}

/// How far from the axis a wall is inside and outside where a flat cut goes through it at right angles, this far along.
/// Nothing where the cut meets an end of the wall.
pub fn cut(profile: &Profile, from: f64, to: f64, along: f64) -> Option<[f64; 2]> {
    let all = stretches(profile);
    let away = |by: f64| {
        all.iter().find_map(|stretch| {
            let place = |t: f64| stretch.out(t, by)[0] - along;
            let is_here = place(0.0) <= 0.0 && place(1.0) >= 0.0; // not a limit: which stretch the cut meets
            let (mut low, mut high) = (0.0, 1.0);
            for _ in 0..80 {
                let middle = (low + high) / 2.0;
                if place(middle) < 0.0 { low = middle } else { high = middle } // not a limit: halves the way to the cut
            }
            is_here.then(|| stretch.out(low, by)[1])
        })
    };
    Some([away(from)?, away(to)?])
}

/// What the inside holds from the first end up to a place along the axis, and how far along the middle of that is. For a
/// profile of one stretch, whose square of the radius is a parabola at most, this has no error but rounding.
pub fn holds(profile: &Profile, from: f64, until: f64) -> [f64; 2] {
    let square = |along: f64| match *profile {
        Profile::Cylinder { diameter, .. } => (diameter / 2.0).powi(2),
        Profile::Cone { from, to, length } => ((from + (to - from) * along / length) / 2.0).powi(2),
        Profile::Dome { diameter, aspect } => (diameter / 2.0).powi(2) - (along / aspect).powi(2),
        _ => f64::NAN,
    };
    let volume = integral(1, from, until, |along| PI * square(along));
    [volume, integral(1, from, until, |along| PI * square(along) * along) / volume]
}
