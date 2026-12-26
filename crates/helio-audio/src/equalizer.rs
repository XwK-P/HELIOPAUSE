//! Gives a sound a level of its own in every octave.
//!
//! A chain of shelves, one between each two neighboring nodes. Shelves overlap, so their
//! gains are found together, through a matrix that is worked out once.

use std::f32::consts::{PI, SQRT_2};

use crate::dsp::from_db;
use crate::roar::{NODES, node_hz};

const SHELVES: usize = NODES - 1;
/// Gain at which the overlap of the shelves is measured, dB.
const PROBE_DB: f32 = 5.0;
const MOST_DB: f32 = 24.0;

/// Raises or lowers everything above its middle (Simper's trapezoidal state-variable form).
#[derive(Clone, Copy, Debug, Default)]
struct Shelf {
    /// Square root of the gain above the middle.
    root: f32,
    /// Tangent of half the middle's turn per sample.
    tangent: f32,
    a: [f32; 3],
    m: [f32; 2],
}

impl Shelf {
    fn new(middle: f32, db: f32, rate: f32) -> Self {
        let root = from_db(0.5 * db);
        let tangent = (PI * (middle / rate).min(0.47)).tan();
        let g = tangent * root.sqrt();
        let a1 = 1.0 / (1.0 + g * (g + SQRT_2));
        Shelf { root, tangent, a: [a1, g * a1, g * g * a1], m: [SQRT_2 * (1.0 - root) * root, 1.0 - root * root] }
    }

    /// Gain at a frequency, dB.
    fn response(&self, hz: f32, rate: f32) -> f32 {
        let w = (PI * hz / rate).tan() / self.tangent;
        let side = 2.0 * self.root * w * w;
        let (above, below) = ((1.0 - self.root * w * w).powi(2) + side, (self.root - w * w).powi(2) + side);
        10.0 * (self.root * self.root * above / below).log10()
    }

    #[inline]
    fn step(&self, held: &mut [f32; 2], x: f32) -> f32 {
        let v3 = x - held[1];
        let band = self.a[0] * held[0] + self.a[1] * v3;
        let low = held[1] + self.a[1] * held[0] + self.a[2] * v3;
        *held = [2.0 * band - held[0], 2.0 * low - held[1]];
        self.root * self.root * x + self.m[0] * band + self.m[1] * low
    }
}

/// What one ear's chain remembers.
pub type Memory = [[f32; 2]; SHELVES];

pub struct Equalizer {
    shelves: [Shelf; SHELVES],
    /// Turns wanted levels at the nodes into an overall gain and the shelves' gains.
    solve: [[f32; NODES]; NODES],
    rate: f32,
}

impl Equalizer {
    pub fn new(rate: f32) -> Self {
        let overlap =
            std::array::from_fn(|node| {
                std::array::from_fn(|column| {
                    if column == 0 { 1.0 } else { Shelf::new(middle(column - 1), PROBE_DB, rate).response(audible(node, rate), rate) / PROBE_DB }
                })
            });
        Equalizer { shelves: [Shelf::new(1_000.0, 0.0, rate); SHELVES], solve: inverse(overlap), rate }
    }

    /// Aims at a gain for each node, dB. Returns the part that is the same for all, dB.
    pub fn tune(&mut self, wanted: &[f32; NODES]) -> f32 {
        let gain = |row: &[f32; NODES]| row.iter().zip(wanted).map(|(a, b)| a * b).sum::<f32>();
        for (i, shelf) in self.shelves.iter_mut().enumerate() {
            *shelf = Shelf::new(middle(i), gain(&self.solve[i + 1]).clamp(-MOST_DB, MOST_DB), self.rate);
        }
        gain(&self.solve[0])
    }

    #[inline]
    pub fn step(&self, memory: &mut Memory, x: f32) -> f32 {
        self.shelves.iter().zip(memory).fold(x, |x, (shelf, held)| shelf.step(held, x))
    }
}

fn middle(shelf: usize) -> f32 {
    node_hz(shelf) * SQRT_2
}

/// Nodes too high for the sample rate count as the highest that it can carry.
fn audible(node: usize, rate: f32) -> f32 {
    node_hz(node).min(0.45 * rate)
}

/// Gauss and Jordan's elimination. A row without a pivot stays zero.
fn inverse(mut m: [[f32; NODES]; NODES]) -> [[f32; NODES]; NODES] {
    let mut inverse: [[f32; NODES]; NODES] = std::array::from_fn(|i| std::array::from_fn(|j| f32::from(u8::from(i == j))));
    for column in 0..NODES {
        let pivot = (column..NODES).max_by(|a, b| m[*a][column].abs().total_cmp(&m[*b][column].abs())).unwrap_or(column);
        m.swap(column, pivot);
        inverse.swap(column, pivot);
        let scale = if m[column][column].abs() > 1.0e-4 { 1.0 / m[column][column] } else { 0.0 };
        m[column].iter_mut().chain(&mut inverse[column]).for_each(|x| *x *= scale);
        let (pivot_row, pivot_inverse) = (m[column], inverse[column]);
        for row in (0..NODES).filter(|row| *row != column) {
            let part = m[row][column];
            m[row].iter_mut().zip(pivot_row).for_each(|(x, p)| *x -= part * p);
            inverse[row].iter_mut().zip(pivot_inverse).for_each(|(x, p)| *x -= part * p);
        }
    }
    inverse
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_node_gets_the_level_it_asks_for() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut equalizer = Equalizer::new(rate);
            for wanted in [[3.0; NODES], [0.0, 2.0, 1.0, -1.0, 0.0, 3.0, 4.0, 2.0, 2.0, -4.0], [5.0, 1.0, 0.0, 0.0, -2.0, -4.0, -9.0, -15.0, -17.0, -19.0]] {
                let overall = equalizer.tune(&wanted);
                for (node, wanted) in wanted.iter().enumerate() {
                    let given = overall + equalizer.shelves.iter().map(|s| s.response(node_hz(node), rate)).sum::<f32>();
                    assert!((given - wanted).abs() < 0.6, "{} Hz at {rate}: {given:.1} dB, wanted {wanted}", node_hz(node));
                }
            }
        }
    }

    #[test]
    fn a_sine_comes_out_at_its_level() {
        let mut equalizer = Equalizer::new(48_000.0);
        let gain = equalizer.tune(&[0.0, 0.0, 0.0, 0.0, 0.0, -6.0, -12.0, -12.0, -12.0, -12.0]);
        let mut memory = Memory::default();
        let peak = (0..48_000).map(|i| equalizer.step(&mut memory, (2.0 * PI * 1_280.0 * i as f32 / 48_000.0).sin())).skip(24_000).fold(0.0f32, f32::max);
        let level = 20.0 * peak.log10() + gain;
        assert!((level + 12.0).abs() < 0.6, "{level}");
    }
}
