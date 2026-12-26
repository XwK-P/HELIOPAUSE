//! The ground: heights from noise, and which square tiles of it a camera needs (docs/tech/03, section 5).
//!
//! Only additions, multiplications, divisions and square roots, because a sine may differ between processors.

use glam::{DVec2, DVec3, dvec2, dvec3};

pub const EARTH: f64 = 6_371_000.0;
/// Color and slope samples across a tile.
pub const TEXELS: usize = 256;
/// Heights a tile brings for them: one more on every side.
pub const HEIGHTS: usize = TEXELS + 2;
/// Vertices across a tile, and with its skirt.
pub const GRID: usize = 33;
pub const ROW: usize = GRID + 2;
const DEEPEST: u32 = 22;
/// The smallest and the largest bump, as powers of two in meters.
const BUMPS: std::ops::RangeInclusive<i32> = -3..=17;

/// Level 0 is a whole face of the cube around the Earth, and each level halves it.
#[derive(Clone, Copy, Debug)]
pub struct Tile {
    pub level: u32,
    x: u32,
    y: u32,
}

/// Where the camera is and what it sees. Meters from the Earth's center.
pub struct Look {
    pub eye: DVec3,
    /// Forward, right, up.
    pub axes: [DVec3; 3],
    /// Half the picture's width and height at a distance of 1.
    pub half: DVec2,
    /// Angle of one pixel.
    pub pixel: f64,
}

fn hash(x: i64, y: i64, seed: i32) -> f64 {
    let mut h =
        (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (seed as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    (h >> 40) as f64 / 16_777_216.0
}

/// Smooth noise from -1 to 1 with a bump per unit.
fn noise(p: DVec2, seed: i32) -> f64 {
    let cell = p.floor();
    let f = p - cell;
    let (x, y) = (cell.x as i64, cell.y as i64);
    let s = f * f * f * (f * (f * 6.0 - DVec2::splat(15.0)) + DVec2::splat(10.0));
    let row = |y| {
        let (a, b) = (hash(x, y, seed), hash(x + 1, y, seed));
        a + (b - a) * s.x
    };
    let (low, high) = (row(y), row(y + 1));
    (low + (high - low) * s.y) * 2.0 - 1.0
}

/// Height over the sphere, with no bump narrower than `finest` meters.
fn height(direction: DVec3, finest: f64) -> f64 {
    let at = dvec2(direction.x, direction.z) * EARTH;
    let (mut size, mut rise, mut sum) = (0.125, 0.0029, 0.0);
    for k in BUMPS {
        if size >= finest {
            let n = noise(at / size + dvec2(0.37, 0.61) * f64::from(k + 9), k);
            // Large bumps end in ridges.
            sum += rise * if k > 7 { 0.6 - 1.6 * n.abs() } else { n };
        }
        size *= 2.0;
        rise *= if k > 13 { 1.3 } else { 1.88 };
    }
    sum
}

fn direction(uv: DVec2) -> DVec3 {
    dvec3(uv.x, 1.0, uv.y).normalize()
}

pub fn ground(uv: DVec2, over: f64) -> DVec3 {
    let d = direction(uv);
    d * (EARTH + height(d, 0.0) + over)
}

impl Tile {
    pub fn width(self) -> f64 {
        2.0 * EARTH / f64::from(1u32 << self.level)
    }

    /// Place on the face, -1 to 1, of a point `at` 0 to 1 across the tile.
    fn uv(self, at: DVec2) -> DVec2 {
        (dvec2(f64::from(self.x), f64::from(self.y)) + at) * 2.0 / f64::from(1u32 << self.level) - DVec2::ONE
    }

    /// From the eye to the closest part of the tile.
    fn distance(self, eye: DVec3) -> f64 {
        let under = dvec2(eye.x, eye.z) / eye.y;
        let closest = direction(under.clamp(self.uv(DVec2::ZERO), self.uv(DVec2::ONE)));
        (eye - closest * (EARTH + height(closest, self.width() / 8.0))).length()
    }

    fn in_sight(self, look: &Look) -> bool {
        let middle = direction(self.uv(DVec2::splat(0.5)));
        let center = middle * (EARTH + height(middle, self.width() / 8.0));
        let to = center - look.eye;
        let reach = self.width() * 0.75 + 4_000.0f64.min(self.width());
        let over = look.eye.length() - EARTH;
        let horizon = (2.0 * EARTH * over.max(1.0)).sqrt() + 200_000.0;
        let side = |axis: DVec3, half: f64| {
            let half = half * 1.25;
            (to.dot(axis).abs() - half * to.dot(look.axes[0])) / (1.0 + half * half).sqrt() < reach
        };
        to.length() - reach < horizon && side(look.axes[1], look.half.x) && side(look.axes[2], look.half.y)
    }

    /// Farther away than this its parent is enough.
    pub fn range(self, look: &Look) -> f64 {
        2.0 * self.width() / (TEXELS as f64 * look.pixel)
    }

    /// Everything the graphics card needs of a tile: heights for its texels, and its vertices on two levels.
    pub fn fill(self, eye: DVec3) -> (Vec<f32>, Vec<[f32; 8]>) {
        let texel = self.width() / TEXELS as f64;
        let base = height(direction(self.uv(DVec2::splat(0.5))), texel * 2.0);
        let across = |i: usize| (i as f64 - 0.5) / TEXELS as f64;
        let heights = (0..HEIGHTS * HEIGHTS).map(|i| {
            let d = direction(self.uv(dvec2(across(i % HEIGHTS), across(i / HEIGHTS))));
            (height(d, texel * 2.0) - base) as f32
        });
        (heights.collect(), self.vertices(eye))
    }

    /// Relative to the eye. The second place is where the parent's coarser grid has the vertex.
    fn vertices(self, eye: DVec3) -> Vec<[f32; 8]> {
        let step = self.width() / (GRID - 1) as f64;
        let point = |x: usize, y: usize, finest: f64| {
            let d = direction(self.uv(dvec2(x as f64, y as f64) / (GRID - 1) as f64));
            d * (EARTH + height(d, finest)) - eye
        };
        let coarse = |x: usize, y: usize| {
            let (left, right, near, far) = (x & !1, (x + 1) & !1, y & !1, (y + 1) & !1);
            (point(left, near, step * 4.0) + point(right, far, step * 4.0)) * 0.5
        };
        let place = |i: usize| {
            let on = |i: usize| i.clamp(1, GRID) - 1;
            let (x, y) = (i % ROW, i / ROW);
            let skirt = if on(x) + 1 == x && on(y) + 1 == y { 0.0 } else { step * 1.5 };
            let down = direction(self.uv(DVec2::splat(0.5))) * skirt;
            let [a, b] = [point(on(x), on(y), step * 2.0) - down, coarse(on(x), on(y)) - down].map(|p| p.as_vec3());
            [a.x, a.y, a.z, on(x) as f32 / (GRID - 1) as f32, b.x, b.y, b.z, on(y) as f32 / (GRID - 1) as f32]
        };
        (0..ROW * ROW).map(place).collect()
    }

    /// Along the tile's two sides, and up.
    pub fn axes(self) -> [DVec3; 3] {
        let up = direction(self.uv(DVec2::splat(0.5)));
        let u = up.cross(DVec3::NEG_Z).normalize();
        [u, u.cross(up), up]
    }
}

/// The tiles this view needs, coarse before fine.
pub fn select(look: &Look) -> Vec<Tile> {
    let mut open = vec![Tile { level: 0, x: 0, y: 0 }];
    let mut chosen = Vec::new();
    while let Some(tile) = open.pop() {
        if !tile.in_sight(look) {
            continue;
        }
        let fine = tile.width() / TEXELS as f64 <= tile.distance(look.eye) * look.pixel;
        if fine || tile.level == DEEPEST {
            chosen.push(tile);
        } else {
            open.extend((0..4).map(|k| Tile { level: tile.level + 1, x: tile.x * 2 + k % 2, y: tile.y * 2 + k / 2 }));
        }
    }
    chosen.sort_by_key(|t| (t.level, t.y, t.x));
    chosen
}
