//! What an eye gets to see of a letter that is painted on a part: the part from afar, level with it, from the side to which the letter faces,
//! with everything that stands in front of it.

use helio_math::DVec3;
use helio_shape::article::Level;

use crate::extremes::LEVELS;
use crate::outline::{sides, unit};
use crate::skin::{Skin, painted};

/// Samples along each side of a pixel.
const FINE: usize = 8;
/// Pixels around the letter, enough for one that is far too large.
const AROUND: f64 = 2.0;
/// A surface so far in front of the paint doesn't hide it: it is the one that the paint is on, and rounding has moved one of the two, m.
const SAME: f64 = 1e-4;

/// Between the stroke at the top and the one in the middle, as shares of the height.
const UPPER: std::ops::Range<f64> = 0.6..0.8;

/// How much of each pixel a letter covers, from 0 to 1. The middle of the picture is the middle of the letter.
pub struct Letter {
    /// Of what can be seen of it, in pixels: the longer of its extents along the part and across it.
    pub height: f64,
    /// How far its ink lies above its middle, and to the right of it, as shares of its height.
    pub off_middle: [f64; 2],
    /// The same to the right for the ink of its upper half alone, between the strokes at the top and in the middle. There a 2 has
    /// its ink on the right and a 5 on the left, a 9 on both sides and a 6 on the left.
    pub upper_right: f64,
    across: usize,
    cover: Vec<f64>,
}

/// The coarsest level that is drawn within a pixel of the true surface (docs/tech/03, section 10).
pub fn level(pixel: f64) -> Level {
    // not a limit: the renderer's own rule for which level it shows
    LEVELS.into_iter().rev().find(|level| level.fineness().is_some_and(|(error, _)| error < pixel)).unwrap_or(Level::Touch)
}

/// Which way a triangle faces, as long as twice its area.
fn faces([a, b, c]: &[DVec3; 3]) -> DVec3 {
    (*b - *a).cross(*c - *a)
}

/// Of that many times the area of all the paint, what faces away from the rest is a letter on the other side. Less is a sliver
/// where a stroke was cut, and nobody knows which way that faces.
const SLIVER: f64 = 0.05;

/// Paint that turns less to the side than this, as a share of its area, is read from above or below. There it is one letter, even if
/// the end that it is on is a flat dome, which turns a little to every side.
const TO_THE_SIDE: f64 = 0.3;

/// The paint by the side of the part on which it is, seen level. A number may stand on two sides that look away from each other.
fn by_side(paint: Vec<[DVec3; 3]>, up: DVec3) -> Vec<Vec<[DVec3; 3]>> {
    let level = |one: &[DVec3; 3]| faces(one) - up * faces(one).dot(up);
    let area = |all: &[[DVec3; 3]]| all.iter().map(|one| level(one).length()).sum::<f64>();
    let Some(first) = paint.iter().map(level).max_by(|one, other| one.length().total_cmp(&other.length())) else { return Vec::new() }; // not a limit: any large one will do
    // The middle of all that faces the same way as this, and again, until the edges of the letter don't pull it to one side.
    let toward = (0..8).fold(first, |toward, _| paint.iter().map(level).filter(|one| one.dot(toward) > 0.0).fold(DVec3::ZERO, |sum, one| sum + one)); // not a limit: which side it is on
    let (one, other): (Vec<_>, Vec<_>) = paint.iter().copied().partition(|one| level(one).dot(toward) >= 0.0); // not a limit: which side it is on
    let is_read_level = area(&paint) > TO_THE_SIDE * paint.iter().map(|one| faces(one).length()).sum::<f64>(); // not a limit: from where it is read
    if is_read_level && area(&other) > SLIVER * area(&paint) { vec![one, other] } else { vec![paint] } // not a limit: whether there is a second letter
}

/// The letter that is painted on this part, which stands with this direction up, at so many meters for each pixel. Nothing if
/// there is no paint, or none that can be seen from the side to which it faces. Of two sides the one that shows more ink counts.
pub fn letter(skin: &Skin, up: DVec3, pixel: f64) -> Option<Letter> {
    let sides = by_side(painted(skin), up);
    sides.iter().filter_map(|paint| on_a_side(skin, paint, up, pixel)).max_by(|one, other| one.ink().total_cmp(&other.ink())) // not a limit: from where it is seen best
}

fn on_a_side(skin: &Skin, paint: &[[DVec3; 3]], up: DVec3, pixel: f64) -> Option<Letter> {
    let toward = paint.iter().map(faces).fold(DVec3::ZERO, |sum, one| sum + one);
    if toward == DVec3::ZERO {
        return None;
    }
    let toward = unit(toward);
    // Whoever looks stands level with the part, also where it is painted on something that leans. The picture's sides are upward
    // and to the left.
    let level = toward - up * toward.dot(up);
    let is_on_an_end = level.length() < 0.1; // not a limit: then it can only be seen from above or below
    let (toward, along) = if is_on_an_end { (toward, sides(toward).0) } else { (unit(level), up) };
    let across = toward.cross(along);
    let flat = |point: DVec3| [point.dot(along), point.dot(across), point.dot(toward)];
    let corners: Vec<[f64; 3]> = paint.iter().flatten().map(|point| flat(*point)).collect(); // not a limit: the ends of the letter
    let [middle_along, middle_across] = [0, 1].map(|i| {
        let ends = corners.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], corner| [low.min(corner[i]), high.max(corner[i])]); // not a limit: the ends of the letter
        [(ends[0] + ends[1]) / 2.0, ends[1] - ends[0]]
    });
    let reach = middle_along[1].max(middle_across[1]) / pixel; // not a limit: how large a picture holds the letter
    let pixels = 2 * (reach / 2.0 + AROUND) as usize + 1;
    let fine = pixels * FINE;
    let step = pixel / FINE as f64;
    let place = |n: usize| (n as f64 + 0.5 - fine as f64 / 2.0) * step;

    // How near the nearest surface is at each sample, and the paint.
    let draw = |triangles: &mut dyn Iterator<Item = [DVec3; 3]>| {
        let mut near = vec![f64::NEG_INFINITY; fine * fine];
        for triangle in triangles {
            let [a, b, c] = triangle.map(flat).map(|[x, y, z]| [x - middle_along[0], y - middle_across[0], z]);
            let whole = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            // not a limit: a triangle that is seen from its edge
            if whole == 0.0 {
                continue;
            }
            // not a limit: the samples that the triangle can cover
            let range = |i: usize| {
                let (low, high) = (a[i].min(b[i]).min(c[i]), a[i].max(b[i]).max(c[i])); // not a limit: the same
                let sample = |x: f64| (x / step + fine as f64 / 2.0).clamp(0.0, fine as f64) as usize; // not a limit: the same
                sample(low)..(sample(high) + 1).min(fine) // not a limit: the same
            };
            for i in range(0) {
                for j in range(1) {
                    let [x, y] = [place(i), place(j)];
                    let u = ((b[0] - x) * (c[1] - y) - (b[1] - y) * (c[0] - x)) / whole;
                    let v = ((c[0] - x) * (a[1] - y) - (c[1] - y) * (a[0] - x)) / whole;
                    let w = 1.0 - u - v;
                    // not a limit: whether the sample lies in the triangle, and which surface is in front
                    if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                        let at = &mut near[i * fine + j];
                        *at = at.max(u * a[2] + v * b[2] + w * c[2]); // not a limit: the nearest is seen
                    }
                }
            }
        }
        near
    };
    let front = draw(&mut (0..skin.triangles.len()).map(|i| skin.triangles[i].map(|point| skin.points[point])));
    let letter = draw(&mut paint.iter().copied());
    // not a limit: whether something stands before the paint
    let is_seen = |n: usize| letter[n] > f64::NEG_INFINITY && front[n] - letter[n] <= SAME;
    of_samples(pixels, is_seen)
}

/// By the samples of a square picture that show the letter's ink.
fn of_samples(pixels: usize, is_seen: impl Fn(usize) -> bool) -> Option<Letter> {
    let fine = pixels * FINE;
    let mut cover = vec![0.0; pixels * pixels];
    let mut seen = [[usize::MAX, 0]; 2];
    for n in (0..fine * fine).filter(|n| is_seen(*n)) {
        let place = [n / fine, n % fine];
        cover[place[0] / FINE * pixels + place[1] / FINE] += 1.0 / (FINE * FINE) as f64;
        seen.iter_mut().zip(place).for_each(|(ends, at)| *ends = [ends[0].min(at), ends[1].max(at + 1)]); // not a limit: the ends of what is seen
    }
    let height = seen.iter().map(|[low, high]: &[usize; 2]| high.saturating_sub(*low)).max()?; // not a limit: a digit is higher than wide
    let off_middle = |i: usize| {
        let all = cover.iter().enumerate().map(|(n, ink)| ink * ([n / pixels, n % pixels][i] as f64 + 0.5));
        (all.sum::<f64>() / cover.iter().sum::<f64>() * FINE as f64 - (seen[i][0] + seen[i][1]) as f64 / 2.0) / height as f64
    };
    let is_upper = |n: usize| UPPER.contains(&(((n / fine) as f64 + 0.5 - seen[0][0] as f64) / height as f64)); // not a limit: which part of the letter is looked at
    let upper: Vec<f64> = (0..fine * fine).filter(|n| is_seen(*n) && is_upper(*n)).map(|n| (n % fine) as f64 + 0.5).collect();
    let upper_right = ((seen[1][0] + seen[1][1]) as f64 / 2.0 - upper.iter().sum::<f64>() / upper.len() as f64) / height as f64;
    let off_middle = [off_middle(0), -off_middle(1)];
    (height != 0).then(|| Letter { height: height as f64 / FINE as f64, off_middle, upper_right, across: pixels, cover })
}

impl Letter {
    /// How much of it is seen, in pixels.
    fn ink(&self) -> f64 {
        self.cover.iter().sum()
    }

    fn cover(&self, along: i64, across: i64) -> f64 {
        let half = self.across as i64 / 2;
        let inside = |at: i64| usize::try_from(at + half).ok().filter(|at| (0..self.across).contains(at)); // not a limit: outside of the picture is no ink
        match (inside(along), inside(across)) {
            (Some(i), Some(j)) => self.cover[i * self.across + j],
            _ => 0.0,
        }
    }

    /// How much of the ink of two letters lies where the other has none: 0 for the same letter, 2 for two that share nothing.
    /// One of them is moved by up to a pixel to where they differ least, because an eye doesn't know where a letter begins.
    pub fn differs(&self, other: &Letter) -> f64 {
        let reach = (self.across.max(other.across) / 2) as i64 + 1; // not a limit: the larger picture
        let moved = |by: [i64; 2]| {
            let all = (-reach..=reach).flat_map(|i| (-reach..=reach).map(move |j| [i, j]));
            all.map(|[i, j]| (self.cover(i, j) - other.cover(i + by[0], j + by[1])).abs()).sum::<f64>() / ((self.ink() + other.ink()) / 2.0)
        };
        conformance_register::smallest((-1..=1).flat_map(|i| (-1..=1).map(move |j| moved([i, j]))))
    }
}
