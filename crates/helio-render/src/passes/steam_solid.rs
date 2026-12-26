//! What the steam cannot enter: the ground, the trench's walls, the bucket. The tower is open steelwork.
//!
//! Each cell stores how much of its three low faces is open, on every level of the pressure solver.
//! A coarse face is as open as the fine faces it covers. Judging coarse cells on their own instead makes
//! walls appear and vanish between levels, and the pressure then grows without end.

use helio_shape::StandLayout;

use super::steam_grid::{SteamGrid, cell_count};

const WALL_THICKNESS: f64 = 0.35;
/// How far the bucket reaches behind the point the jet hits.
const BUCKET_REACH: f64 = 1.6;
/// Marks a cell that is solid throughout. Mirrors `SOLID` in shaders/steam_gates.wgsl.
const SOLID: u32 = 1 << 24;

/// `width` is the cell's size across the trench: a wall is never thinner than one cell.
fn is_solid(l: &StandLayout, [x, y, z]: [f64; 3], width: f64) -> bool {
    let [ix, iy, _] = l.impact;
    if x < ix - BUCKET_REACH || x > l.trench_x[1] {
        return false;
    }
    let from_wall = z.abs() - l.trench_half_width;
    if from_wall >= 0.0 {
        let [near, far] = l.trench_walls[(z < 0.0) as usize];
        let along = (x / l.trench_x[1]).max(0.0);
        return y < near + (far - near) * along && from_wall < WALL_THICKNESS.max(width);
    }
    // The bucket's curved plate turns the jet from down to +x.
    let turn = iy + 0.6;
    let (dx, dy) = (x - (ix + turn - 1.4), y - (turn + 0.1));
    dx < 0.0 && dy < 0.0 && dx * dx + dy * dy > turn * turn
}

struct Gates {
    size: [u32; 3],
    /// Open share of the low face of every cell, per axis.
    open: Vec<[f32; 3]>,
    solid: Vec<bool>,
}

impl Gates {
    fn at(&self, [x, y, z]: [u32; 3]) -> usize {
        (x + self.size[0] * (y + self.size[1] * z)) as usize
    }

    fn finest(grid: &SteamGrid, layout: &StandLayout) -> Gates {
        let size = grid.cells;
        let center = |axis: usize, i: u32| grid.along(axis, (f64::from(i) + 0.5) / f64::from(size[axis]));
        let width = |i: u32| grid.along(2, f64::from(i + 1) / f64::from(size[2])) - grid.along(2, f64::from(i) / f64::from(size[2]));
        let solid = cells(size).map(|[x, y, z]| is_solid(layout, [center(0, x), center(1, y), center(2, z)], width(z))).collect();
        let mut gates = Gates { size, open: vec![], solid };
        gates.open = cells(size)
            .map(|c| {
                std::array::from_fn(|axis| {
                    if c[axis] == 0 {
                        return if axis == 1 { 0.0 } else { 1.0 };
                    }
                    let mut before = c;
                    before[axis] -= 1;
                    if gates.solid[gates.at(c)] || gates.solid[gates.at(before)] { 0.0 } else { 1.0 }
                })
            })
            .collect();
        gates
    }

    fn coarser(&self) -> Gates {
        let size = self.size.map(|n| n / 2);
        let corner = |c: [u32; 3], k: u32| [c[0] * 2 + (k & 1), c[1] * 2 + (k >> 1 & 1), c[2] * 2 + (k >> 2)];
        let open = cells(size)
            .map(|c| {
                std::array::from_fn(|axis| {
                    let faces = (0..8).filter(|k| k >> axis & 1 == 0);
                    faces.map(|k| self.open[self.at(corner(c, k))][axis]).sum::<f32>() / 4.0
                })
            })
            .collect();
        let solid = cells(size).map(|c| (0..8).all(|k| self.solid[self.at(corner(c, k))])).collect();
        Gates { size, open, solid }
    }

    fn packed(&self) -> impl Iterator<Item = u32> {
        self.open.iter().zip(&self.solid).map(|(open, solid)| {
            let [x, y, z] = open.map(|share| (share * 255.0).round() as u32);
            x | y << 8 | z << 16 | if *solid { SOLID } else { 0 }
        })
    }
}

fn cells(size: [u32; 3]) -> impl Iterator<Item = [u32; 3]> {
    (0..cell_count(size)).map(move |i| [i % size[0], i / size[0] % size[1], i / size[0] / size[1]])
}

/// Every level's cells, finest level first, x fastest.
pub fn gates(grid: &SteamGrid, layout: &StandLayout) -> Vec<u32> {
    let mut level = Gates::finest(grid, layout);
    let mut out: Vec<u32> = level.packed().collect();
    for _ in 1..grid.levels().len() {
        level = level.coarser();
        out.extend(level.packed());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_stay_shut_on_coarse_levels_and_the_trench_stays_open() {
        let grid = SteamGrid::new([160, 80, 96], &StandLayout::default());
        let fine = Gates::finest(&grid, &StandLayout::default());
        let find = |gates: &Gates, p: [f64; 3]| -> usize {
            gates.at(std::array::from_fn(|a| (0..gates.size[a]).find(|i| grid.along(a, f64::from(i + 1) / f64::from(gates.size[a])) > p[a]).unwrap()))
        };
        assert!(fine.solid[find(&fine, [8.0, 0.8, -2.3])], "the wall behind");
        assert!(fine.solid[find(&fine, [8.0, 0.1, 2.3])], "the wall before the cameras");
        assert!(!fine.solid[find(&fine, [8.0, 0.8, 2.3])], "the air above it");
        assert!(!fine.solid[find(&fine, [8.0, 0.8, 0.0])], "the trench");
        let coarse = fine.coarser();
        let flow = coarse.open[find(&coarse, [8.0, 0.4, 0.2])];
        assert!(flow[0] > 0.99, "along the trench: {flow:?}");
        assert_eq!(gates(&grid, &StandLayout::default()).len() as u32, grid.levels().iter().map(|l| cell_count(*l)).sum::<u32>());
    }
}
