//! How far a picture is shifted against another one, piece by piece.

use glam::DVec2;

use crate::look::mean;

/// Pixels along the side of a piece.
const PIECE: usize = 80;

/// The brightness of every pixel of two pictures of the same scene, `width` pixels wide.
pub struct Pair<'a> {
    pub before: &'a [f64],
    pub after: &'a [f64],
    pub width: usize,
}

/// Where a piece of the picture after was before.
pub struct Found {
    /// How far away, in pixels to the right and down.
    pub shift: DVec2,
    /// How alike the two are. 1 is the same but for brightness and contrast, and 0 has nothing in common.
    pub alike: f64,
}

impl Pair<'_> {
    /// Looks for every piece that shows enough to tell it from others, up to `reach` pixels away in each direction.
    pub fn found(&self, reach: usize) -> Vec<Found> {
        let corners = |side: usize| (reach..side - reach - PIECE).step_by(PIECE / 2);
        let pieces = corners(self.after.len() / self.width).flat_map(|y| corners(self.width).map(move |x| y * self.width + x));
        pieces.filter(|corner| self.shows_enough(*corner)).map(|corner| self.find(corner, reach as isize)).collect()
    }

    /// Whether the values of this piece lie far enough apart, in percent of display white.
    fn shows_enough(&self, corner: usize) -> bool {
        let values = || self.rows(corner).flat_map(|row| self.after[row..row + PIECE].iter().copied());
        let middle = mean(values());
        mean(values().map(|value| (value - middle).powi(2))) > 100.0 // not a limit: a spread of 10 points
    }

    /// The first pixel of each row of the piece with this corner.
    fn rows(&self, corner: usize) -> impl Iterator<Item = usize> {
        (0..PIECE).map(move |row| corner + row * self.width)
    }

    fn find(&self, corner: usize, reach: isize) -> Found {
        let shifts = (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| [x, y]));
        let tried = shifts.map(|[x, y]| Found { shift: DVec2::new(x as f64, y as f64), alike: self.alike(corner, y * self.width as isize + x) });
        tried.max_by(|a, b| a.alike.total_cmp(&b.alike)).expect("at least one place is looked at") // not a limit: the best one
    }

    /// The correlation of the piece after with the one before that lies `off` pixels on.
    fn alike(&self, corner: usize, off: isize) -> f64 {
        let (mut a, mut b, mut aa, mut bb, mut ab) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for row in self.rows(corner) {
            let there = row.strict_add_signed(off);
            for (x, y) in self.before[there..there + PIECE].iter().zip(&self.after[row..row + PIECE]) {
                (a, b, aa, bb, ab) = (a + x, b + y, aa + x * x, bb + y * y, ab + x * y);
            }
        }
        let count = (PIECE * PIECE) as f64;
        (count * ab - a * b) / ((count * aa - a * a) * (count * bb - b * b)).sqrt()
    }
}
