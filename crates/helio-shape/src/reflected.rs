//! Picks the triangles that are worth drawing a second time, for what wet ground reflects.

use crate::mesh::{MaterialId, Mesh, Vertex};
use alloc::vec;
use alloc::vec::Vec;
use helio_math::sqrt;

/// How far from the stand things still show in its puddles, m.
const REACH: f32 = 40.0;
/// Smallest area of a piece, m², and its smallest girth: a tube 4.5 cm thick, a strip 14 cm wide.
const AREA: f32 = 0.08;
const GIRTH: f32 = 0.14;

/// Triangles that share vertices: one face of a box, one tube, one lathed shape.
#[derive(Clone, Copy)]
struct Piece {
    low: [f32; 3],
    high: [f32; 3],
    area: f32,
    ground: bool,
}

impl Mesh {
    /// Sorts the triangles so that the first `reflected` indices are the ones to draw in a reflection:
    /// large pieces, not the ground itself, close to the stand.
    pub(crate) fn put_reflected_first(&mut self) {
        let owner = self.pieces();
        let mut pieces = vec![Piece { low: [f32::MAX; 3], high: [f32::MIN; 3], area: 0.0, ground: false }; self.vertices.len()];
        for t in self.indices.as_chunks::<3>().0 {
            pieces[owner[t[0] as usize] as usize].add(t.map(|i| &self.vertices[i as usize]));
        }
        let (mut first, second): (Vec<[u32; 3]>, Vec<[u32; 3]>) =
            self.indices.as_chunks::<3>().0.iter().partition(|t| pieces[owner[t[0] as usize] as usize].shows());
        self.reflected = first.len() as u32 * 3;
        first.extend(second);
        self.indices = first.into_flattened();
    }

    /// For every vertex, the first vertex of the piece that it belongs to.
    fn pieces(&self) -> Vec<u32> {
        let mut owner: Vec<u32> = (0..self.vertices.len() as u32).collect();
        fn root(owner: &mut [u32], mut i: u32) -> u32 {
            while owner[i as usize] != i {
                owner[i as usize] = owner[owner[i as usize] as usize];
                i = owner[i as usize];
            }
            i
        }
        for t in self.indices.as_chunks::<3>().0 {
            let roots = t.map(|i| root(&mut owner, i));
            let least = roots.into_iter().min().unwrap_or(0);
            for r in roots {
                owner[r as usize] = least;
            }
        }
        for i in 0..owner.len() as u32 {
            owner[i as usize] = root(&mut owner, i);
        }
        owner
    }
}

impl Piece {
    fn add(&mut self, t: [&Vertex; 3]) {
        for v in t {
            for k in 0..3 {
                self.low[k] = if v.position[k] < self.low[k] { v.position[k] } else { self.low[k] };
                self.high[k] = if v.position[k] > self.high[k] { v.position[k] } else { self.high[k] };
            }
        }
        let [a, b, c] = t.map(|v| v.position);
        let (u, w) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
        let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
        self.area += 0.5 * length(n);
        self.ground = [MaterialId::Ground, MaterialId::Apron, MaterialId::Hill].iter().any(|m| t[0].material == *m as u32);
    }

    fn shows(&self) -> bool {
        let long = length([0, 1, 2].map(|k| self.high[k] - self.low[k]));
        let away = |k: usize| {
            if self.low[k] > 0.0 {
                self.low[k]
            } else if self.high[k] < 0.0 {
                -self.high[k]
            } else {
                0.0
            }
        };
        !self.ground && self.high[1] > 0.3 && self.area > AREA && self.area > GIRTH * long && length([away(0), 0.0, away(2)]) < REACH
    }
}

fn length(a: [f32; 3]) -> f32 {
    sqrt(f64::from(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])) as f32
}
