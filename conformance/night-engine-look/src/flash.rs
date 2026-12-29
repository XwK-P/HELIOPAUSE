//! Flashes in a film, as the web's accessibility rule defines them (WCAG 2.2, 2.3.1).

use conformance_register::largest;
use conformance_views::picture::{Picture, light};

use crate::screen::value;

/// The rule looks at 341 by 256 pixels of a page that is 1,024 pixels wide, which stand for a field of view of 10°. It
/// allows any flashing that covers no more than a quarter of every such field.
const PAGE: f64 = 1024.0;
const FIELD: [f64; 2] = [341.0, 256.0];
/// The share of a field that may flash.
const QUARTER: f64 = 0.25;

/// Light that a screen gives off where it shows black, as a share of display white: 0.2 of 80 cd/m² (IEC 61966-2-1).
/// The rule doesn't have it. It keeps what is nearly black from counting as a saturated red.
const BLACK: f64 = 0.0025;

/// What was shown from the first picture to the last.
pub struct Film {
    pub pictures: Vec<Picture>,
    /// When each is shown, s.
    pub times: Vec<f64>,
}

/// A number that changes from picture to picture, and another that says whether a change of it counts.
type Reading = [f32; 2];

/// What one place of the picture has shown since it last went up or down.
#[derive(Clone, Copy)]
struct Swing {
    low: Reading,
    high: Reading,
    rose: Option<bool>,
}

impl Swing {
    fn new(first: Reading) -> Swing {
        Swing { low: first, high: first, rose: None }
    }

    /// Whether the place has now gone up or down far enough to count, the other way than the last time. `counts` gets
    /// the lower and the higher end of the change.
    fn follow(&mut self, now: Reading, counts: impl Fn(Reading, Reading) -> bool) -> bool {
        // not a limit: finds the lowest and the highest so far
        if now[0] < self.low[0] {
            self.low = now;
        }
        // not a limit: the same
        if now[0] > self.high[0] {
            self.high = now;
        }
        if self.rose != Some(true) && counts(self.low, now) {
            (self.rose, self.high) = (Some(true), now);
            return true;
        }
        let falls = self.rose != Some(false) && counts(now, self.high);
        if falls {
            (self.rose, self.low) = (Some(false), now);
        }
        falls
    }
}

impl Film {
    /// Calls `look` for every second that begins with a picture, with how many flashes each place shows in it: a swing
    /// there and the one back. `read` gives the places of one picture in turn.
    fn every_second(&self, read: impl Fn(&Picture) -> Vec<Reading>, counts: impl Fn(Reading, Reading) -> bool, mut look: impl FnMut(&[u16])) {
        let mut places: Vec<Swing> = Vec::new();
        let mut follow = |picture: &Picture| {
            let now = read(picture);
            if places.is_empty() {
                places = now.iter().map(|first| Swing::new(*first)).collect();
            }
            places.iter_mut().zip(now).map(|(place, now)| place.follow(now, &counts)).collect::<Vec<bool>>()
        };
        let swings: Vec<_> = self.pictures.iter().map(&mut follow).collect();
        let mut in_it = vec![0u16; places.len()];
        let mut end = 0;
        for start in 0..swings.len() {
            // not a limit: a second is what the rule asks about
            while end < swings.len() && self.times[end] - self.times[start] < 1.0 {
                in_it.iter_mut().zip(&swings[end]).for_each(|(sum, swing)| *sum += u16::from(*swing));
                end += 1;
            }
            look(&in_it.iter().map(|swings| swings / 2).collect::<Vec<_>>());
            in_it.iter_mut().zip(&swings[start]).for_each(|(sum, swing)| *sum -= u16::from(*swing));
        }
    }

    /// The most flashes in any second, over an area large enough to count: the number that each pixel of more than a
    /// quarter of some field reaches. The rule leaves out patterns finer than a tenth of a degree, which is a pixel of a
    /// picture 307 pixels wide.
    fn most(&self, read: impl Fn([f64; 3]) -> Reading, counts: impl Fn(Reading, Reading) -> bool) -> f64 {
        let light: [f64; 256] = std::array::from_fn(|code| light(code as u8));
        let all = |picture: &Picture| picture.pixels.iter().map(|p| read(p.map(|c| light[usize::from(c)]))).collect();
        let mut most = None;
        self.every_second(all, counts, |flashes| {
            let width = self.pictures[0].width;
            let field = FIELD.map(|n| (n / PAGE * width as f64) as usize);
            let allowed = QUARTER * (field[0] * field[1]) as f64;
            // not a limit: the pixels that show more than n
            let covers = |n: u16| largest(Sums::new(width, flashes.iter().map(|here| f64::from(u8::from(*here > n)))).windows(field, 1));
            let mut n = most.unwrap_or(0); // not a limit: counts up from nothing
            // not a limit: the rule's definition of the area that counts
            while covers(n) > allowed {
                n += 1;
            }
            most = Some(n);
        });
        most.map_or(f64::NAN, f64::from) // not a limit: a film without pictures says nothing
    }

    /// The most flashes in any second. Of light a swing takes a tenth of display white, with the darker state under four
    /// fifths of it. Of color it takes 0.2 on the color chart, with a saturated red at either end, so at least one axis of
    /// the chart changes by that over √2.
    pub fn flashes(&self) -> f64 {
        // not a limit: the rule's definitions
        let bright = self.most(|p| [brightness(p) as f32, 0.0], |low, high| high[0] - low[0] >= 0.1 && low[0] < 0.8);
        let axis = |k: usize| {
            let counts = |low: Reading, high: Reading| high[0] - low[0] > 0.2 * std::f32::consts::FRAC_1_SQRT_2 && (low[1] >= 0.8 || high[1] >= 0.8); // not a limit: the same
            self.most(|p| [hue(p)[k] as f32, redness(p) as f32], counts)
        };
        largest([bright, axis(0), axis(1)])
    }

    /// How often in any second an area goes up by more than this many points of value and back down, or down and back up.
    /// An area is as large as those at which the rule begins to count, a quarter of a field, and its value is the mean of
    /// its pixels.
    pub fn swings_of_areas(&self, points: f32) -> f64 {
        let areas = |picture: &Picture| {
            let side = (helio_math::sqrt(QUARTER * FIELD[0] * FIELD[1]) / PAGE * picture.width as f64) as usize;
            let sums = Sums::new(picture.width, picture.pixels.iter().map(value));
            sums.windows([side, side], side / 6).map(|sum| [(sum / (side * side) as f64) as f32, 0.0]).collect()
        };
        let mut most = Vec::new();
        // not a limit: the size of a swing is the caller's
        self.every_second(areas, |low, high| high[0] - low[0] > points, |swings| most.push(largest(swings.iter().copied().map(f64::from))));
        largest(most)
    }
}

/// The light of this color as a share of display white.
fn brightness([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The share of red in a color.
fn redness(color: [f64; 3]) -> f64 {
    let [r, g, b] = color.map(|c| c + BLACK);
    r / (r + g + b)
}

/// Where a color lies on the chart of CIE 1976, with the numbers of the web's rule.
fn hue(color: [f64; 3]) -> [f64; 2] {
    let [r, g, b] = color.map(|c| c + BLACK);
    let x = 0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b;
    let z = 0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b;
    let sum = x + 15.0 * y + 3.0 * z;
    [4.0 * x / sum, 9.0 * y / sum]
}

/// The sum of every rectangle of an image that has a corner at its upper left.
struct Sums {
    /// One more than the image is wide.
    row: usize,
    sums: Vec<f64>,
}

impl Sums {
    fn new(width: usize, values: impl Iterator<Item = f64>) -> Sums {
        let row = width + 1;
        let mut sums = vec![0.0; row];
        for value in values {
            // not a limit: every row begins with nothing
            if sums.len().is_multiple_of(row) {
                sums.push(0.0);
            }
            let i = sums.len();
            sums.push(value + sums[i - 1] + sums[i - row] - sums[i - row - 1]);
        }
        Sums { row, sums }
    }

    /// The sums of all windows of this size, each `step` pixels from the next.
    fn windows(&self, [width, height]: [usize; 2], step: usize) -> impl Iterator<Item = f64> {
        let corners =
            (0..self.sums.len() / self.row - height).step_by(step).flat_map(move |y| (0..self.row - width).step_by(step).map(move |x| y * self.row + x));
        corners.map(move |i| self.sums[i] + self.sums[i + height * self.row + width] - self.sums[i + width] - self.sums[i + height * self.row])
    }
}
