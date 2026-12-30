//! Stenciled lettering, laid on surfaces as thin raised strokes.

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::vec::{Place, UP, V3, step};

type Stroke = [f64; 4];

/// Strokes of a letter in a cell 4 wide and 6 high. Gaps between strokes are the stencil's bridges.
fn strokes(c: char) -> &'static [Stroke] {
    match c {
        'A' => &[[0., 0., 0., 4.5], [4., 0., 4., 4.5], [0.4, 6., 3.6, 6.], [0.9, 2.8, 3.1, 2.8]],
        'B' => &[[0., 0., 0., 6.], [0.9, 6., 3.4, 6.], [0.9, 3., 3.4, 3.], [0.9, 0., 3.4, 0.], [4., 3.8, 4., 5.4], [4., 0.6, 4., 2.4]],
        'C' => &[[0., 0.7, 0., 5.3], [0.6, 6., 4., 6.], [0.6, 0., 4., 0.]],
        'D' => &[[0., 0., 0., 6.], [0.9, 6., 3.3, 6.], [0.9, 0., 3.3, 0.], [4., 0.7, 4., 5.3]],
        'E' => &[[0., 0., 0., 6.], [0.9, 6., 4., 6.], [0.9, 3., 3.4, 3.], [0.9, 0., 4., 0.]],
        'F' => &[[0., 0., 0., 6.], [0.9, 6., 4., 6.], [0.9, 3., 3.4, 3.]],
        'G' => &[[0., 0.7, 0., 5.3], [0.6, 6., 4., 6.], [0.6, 0., 4., 0.], [4., 0.6, 4., 2.7], [2.3, 3., 4., 3.]],
        'H' => &[[0., 0., 0., 6.], [4., 0., 4., 6.], [0.9, 3., 3.1, 3.]],
        'I' => &[[2., 0., 2., 6.]],
        'K' => &[[0., 0., 0., 6.], [0.9, 3., 3.8, 6.], [0.9, 3., 3.8, 0.]],
        'L' => &[[0., 0., 0., 6.], [0.9, 0., 4., 0.]],
        'M' => &[[0., 0., 0., 6.], [4., 0., 4., 6.], [0.6, 5.6, 2., 3.], [3.4, 5.6, 2., 3.]],
        'N' => &[[0., 0., 0., 6.], [4., 0., 4., 6.], [0.6, 5.2, 3.4, 0.8]],
        'O' | '0' => &[[0., 0.7, 0., 5.3], [4., 0.7, 4., 5.3], [0.6, 6., 3.4, 6.], [0.6, 0., 3.4, 0.]],
        'P' => &[[0., 0., 0., 6.], [0.9, 6., 3.4, 6.], [0.9, 3., 3.4, 3.], [4., 3.6, 4., 5.4]],
        'R' => &[[0., 0., 0., 6.], [0.9, 6., 3.4, 6.], [0.9, 3., 3.4, 3.], [4., 3.6, 4., 5.4], [2.2, 2.4, 4., 0.]],
        'S' | '5' => &[[0.5, 6., 4., 6.], [0., 3.7, 0., 5.4], [0.5, 3., 3.5, 3.], [4., 0.6, 4., 2.4], [0., 0., 3.5, 0.]],
        'T' => &[[0., 6., 4., 6.], [2., 0., 2., 5.2]],
        'U' => &[[0., 0.7, 0., 6.], [4., 0.7, 4., 6.], [0.6, 0., 3.4, 0.]],
        'V' => &[[0., 6., 1.8, 0.], [4., 6., 2.2, 0.]],
        'W' => &[[0., 6., 0.9, 0.], [4., 6., 3.1, 0.], [1.1, 0.3, 2., 4.], [2.9, 0.3, 2., 4.]],
        'X' => &[[0., 0., 4., 6.], [0., 6., 1.6, 3.6], [2.4, 2.4, 4., 0.]],
        'Y' => &[[0., 6., 2., 3.2], [4., 6., 2., 3.2], [2., 0., 2., 2.6]],
        'Z' => &[[0., 6., 4., 6.], [0., 0., 4., 0.], [0.3, 0.7, 3.7, 5.3]],
        '1' => &[[2., 0., 2., 6.], [1., 5., 1.6, 5.6]],
        '2' => &[[0., 6., 3.4, 6.], [4., 3.6, 4., 5.4], [0.6, 3., 3.4, 3.], [0., 0.6, 0., 2.4], [0., 0., 4., 0.]],
        '3' => &[[0., 6., 3.4, 6.], [4., 3.6, 4., 5.4], [0.8, 3., 3.4, 3.], [4., 0.6, 4., 2.4], [0., 0., 3.4, 0.]],
        '4' => &[[0., 2.6, 0., 6.], [0.9, 2., 4., 2.], [3., 0., 3., 1.4], [3., 2.6, 3., 6.]],
        '6' => &[[0., 0.7, 0., 5.3], [0.6, 6., 4., 6.], [0.9, 3., 3.4, 3.], [4., 0.6, 4., 2.4], [0.6, 0., 3.4, 0.]],
        '7' => &[[0., 6., 4., 6.], [3.8, 5.2, 1.6, 0.]],
        '8' => &[[0., 0.6, 0., 2.4], [0., 3.6, 0., 5.4], [4., 0.6, 4., 2.4], [4., 3.6, 4., 5.4], [0.6, 6., 3.4, 6.], [0.6, 3., 3.4, 3.], [0.6, 0., 3.4, 0.]],
        '9' => &[[0., 3.6, 0., 5.4], [4., 0.7, 4., 5.3], [0.6, 6., 3.4, 6.], [0.6, 3., 3.1, 3.], [0., 0., 3.4, 0.]],
        '-' => &[[0.6, 3., 3.4, 3.]],
        '%' => &[[0., 0., 4., 6.], [0., 5., 1., 5.], [3., 1., 4., 1.]],
        '/' => &[[0., 0., 4., 6.]],
        '.' => &[[1.6, 0., 2.4, 0.]],
        _ => &[],
    }
}

/// How wide `text` is when its letters are `height` tall.
fn width(text: &str, height: f64) -> f64 {
    (text.chars().count() as f64 * 5.6 - 1.6) * height / 6.0
}

impl Mesh {
    /// One line of stencil, centered on the place's origin, reading along its x and facing its z.
    pub fn stencil(&mut self, place: &Place, text: &str, height: f64, skin: Skin) {
        self.stencil_on(text, height, 1.0, skin, |x, y| place.point([x, y, 0.0015]));
    }

    /// One line of stencil around an upright cylinder, its middle facing `front`.
    pub fn stencil_around(&mut self, center: V3, front: V3, radius: f64, text: &str, height: f64, skin: Skin) {
        let place = Place::facing(center, front, UP);
        let r = radius + 0.0015;
        // Pieces so short that their flat faces stay above the curved surface.
        let piece = helio_math::sqrt(r * 0.006);
        self.stencil_on(text, height, piece, skin, |x, y| place.point([r * helio_math::sin(x / r), y, r * helio_math::cos(x / r)]));
    }

    /// Strokes are cut into pieces no longer than `piece`, and `on` puts each point on the surface.
    fn stencil_on(&mut self, text: &str, height: f64, piece: f64, skin: Skin, on: impl Fn(f64, f64) -> V3) {
        let s = height / 6.0;
        let half = 0.45 * s;
        for (i, c) in text.chars().enumerate() {
            let left = -0.5 * width(text, height) + i as f64 * 5.6 * s;
            for [x0, y0, x1, y1] in strokes(c) {
                let (a, b) = ([left + x0 * s, (y0 - 3.0) * s], [left + x1 * s, (y1 - 3.0) * s]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let l = helio_math::sqrt(dx * dx + dy * dy);
                let (ux, uy) = (dx / l, dy / l);
                let p = |along: f64, across: f64| on(a[0] + ux * along - uy * across, a[1] + uy * along + ux * across);
                let n = helio_math::floor((l + 2.0 * half) / piece) as u32 + 1;
                let at = |i: u32| -half + (l + 2.0 * half) * f64::from(i) / f64::from(n);
                for i in 0..n {
                    self.face(&[p(at(i), -half), p(at(i + 1), -half), p(at(i + 1), half), p(at(i), half)], skin);
                }
            }
        }
    }

    /// A sheet metal sign with lines of stencil, and a bolt at each corner.
    pub fn sign(&mut self, at: V3, front: V3, lines: &[&str], height: f64, board: Skin, ink: MaterialId) {
        let place = Place::facing(at, front, UP);
        let w = lines.iter().map(|l| width(l, height)).fold(0.0, helio_math::max) * 0.5 + height * 0.7;
        let h = (lines.len() as f64 * 1.6 + 0.4) * height * 0.5;
        self.block(&place, [w, h, 0.0015], board);
        for (i, line) in lines.iter().enumerate() {
            let y = h - height * (1.0 + 1.6 * i as f64);
            self.stencil(&Place { at: place.point([0.0, y, 0.0015]), ..place }, line, height, ink.of(board.seed));
        }
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = place.point([x * (w - 0.02), y * (h - 0.02), 0.0]);
            self.bolt(step(p, place.z, 0.0015), place.z, 0.014, MaterialId::BareSteel.of(board.seed));
        }
    }
}
