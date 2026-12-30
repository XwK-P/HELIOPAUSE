//! The stretched grid the steam lives on, and what the shaders need to know about it.

use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use helio_shape::{EngineShape, StandLayout};

use crate::scene::v3;

/// Mirrors `Steam` in shaders/steam_grid.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct SteamUniform {
    pub center: Vec3,
    pub dt: f32,
    pub stretch: Vec3,
    pub time: f32,
    pub first: Vec3,
    pub level: f32,
    pub span: Vec3,
    pub deluge: f32,
    pub cells: Vec3,
    pub vent: f32,
    pub light_cells: Vec3,
    pub chill: f32,
    pub wind: Vec3,
    pub tick: f32,
    pub nozzle: Vec3,
    pub nozzle_radius: f32,
    pub impact: Vec3,
    pub trench_half: f32,
    pub exit: Vec3,
    pub trench_floor: f32,
    pub vent_place: Vec3,
    /// How far from the bucket the exhaust has got since it began to flow, m.
    pub reach: f32,
    pub trench_x: [f32; 2],
    pub exit_half: [f32; 2],
    pub layer_age: [f32; 2],
    pub layer_weight: [f32; 2],
    pub layer_shift: [Vec4; 2],
    /// Time from the last step to this picture, s.
    pub since: f32,
    /// Time from the last picture to this one, s.
    pub passed: f32,
    pub spare: [f32; 2],
    pub turbine: Vec4,
    pub clusters: [Vec4; 4],
    pub flow_cells: Vec3,
    pub spare_end: f32,
}

/// Cells get larger with the distance from `center`, along each axis on its own.
#[derive(Clone, Copy, Debug)]
pub struct SteamGrid {
    pub cells: [u32; 3],
    pub center: Vec3,
    pub stretch: Vec3,
    pub first: Vec3,
    pub span: Vec3,
}

impl SteamGrid {
    pub fn new(cells: [u32; 3], layout: &StandLayout) -> SteamGrid {
        // The trench is hardly deeper than the ground, so the box starts at the ground.
        let ground = 0.0;
        let exit = v3(layout.bucket_exit);
        let center = Vec3::new(exit.x + 1.0, ground, exit.z);
        let stretch = Vec3::new(13.0, 8.0, 8.0);
        let low = Vec3::new(-24.0, ground, -60.0);
        let high = Vec3::new(150.0, 135.0, 44.0);
        let place = |p: Vec3| ((p - center) / stretch).map(f32::asinh);
        SteamGrid { cells, center, stretch, first: place(low), span: place(high) - place(low) }
    }

    /// Where the share `s` of the way along `axis` lies, m.
    pub fn along(&self, axis: usize, s: f64) -> f64 {
        let at = f64::from(self.first[axis]) + s * f64::from(self.span[axis]);
        f64::from(self.center[axis]) + f64::from(self.stretch[axis]) * at.sinh()
    }

    /// Sizes of this grid and every coarser one that halves it exactly, finest first.
    pub fn levels(&self) -> Vec<[u32; 3]> {
        let mut out = vec![self.cells];
        while let Some(n) = out.last().copied().filter(|n| n.iter().all(|c| c % 2 == 0 && *c >= 10)) {
            out.push(n.map(|c| c / 2));
        }
        out
    }

    /// For each level and axis, each cell's center, width, and coupling to the cell before and after it.
    pub fn axes(&self) -> Vec<[f32; 4]> {
        let mut out = vec![];
        for size in self.levels() {
            for (axis, &n) in size.iter().enumerate() {
                let at = |i: f64| self.along(axis, i / f64::from(n));
                for i in 0..n {
                    let i = f64::from(i);
                    let (width, center) = (at(i + 1.0) - at(i), at(i + 0.5));
                    // The neighbor of the outermost cell is the box's side itself. Every level must see it
                    // in the same place, or the coarse levels overshoot and the pressure grows without end.
                    let low = 1.0 / (width * (center - at((i - 0.5).max(0.0))));
                    let high = 1.0 / (width * (at((i + 1.5).min(f64::from(n))) - center));
                    // Nothing flows through the ground.
                    let low = if axis == 1 && i == 0.0 { 0.0 } else { low };
                    out.push([center, width, low, high].map(|v| v as f32));
                }
            }
        }
        out
    }

    /// What the shaders know when the air moves in this grid, and light and the rest lie in one of `cells`.
    pub fn uniform(&self, cells: [u32; 3], layout: &StandLayout, engine: &EngineShape) -> SteamUniform {
        let count = |cells: [u32; 3]| Vec3::from_array(cells.map(|c| c as f32));
        let cells = count(cells);
        SteamUniform {
            center: self.center,
            stretch: self.stretch,
            first: self.first,
            span: self.span,
            cells,
            light_cells: cells * 0.5,
            flow_cells: count(self.cells),
            nozzle: v3(layout.nozzle_exit),
            nozzle_radius: engine.exit_radius as f32,
            impact: v3(layout.impact),
            trench_half: layout.trench_half_width as f32,
            exit: v3(layout.bucket_exit),
            trench_floor: layout.trench_floor as f32,
            vent_place: v3(layout.vent),
            trench_x: layout.trench_x.map(|x| x as f32),
            turbine: v3(layout.turbine_exhaust).extend(0.0),
            exit_half: layout.bucket_half_size.map(|x| x as f32),
            ..Default::default()
        }
    }
}

pub fn cell_count(size: [u32; 3]) -> u32 {
    size.iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_fill_the_box_and_grow_away_from_the_bucket() {
        let grid = SteamGrid::new([192, 96, 112], &StandLayout::default());
        let axes = grid.axes();
        let x = &axes[..192];
        let width: f32 = x.iter().map(|c| c[1]).sum();
        assert!((width - 174.0).abs() < 0.02, "{width}");
        let near = x.iter().find(|c| c[0] > 3.6).unwrap()[1];
        assert!(near < 0.32 && x[191][1] > 2.5 && x[191][1] < 4.0, "{near} {}", x[191][1]);
        assert_eq!(grid.levels(), [[192, 96, 112], [96, 48, 56], [48, 24, 28], [24, 12, 14], [12, 6, 7]]);
    }
}
