//! The water-cooled steel elbow that turns the jet, and the concrete trench it blows along.

use alloc::vec::Vec;
use helio_math::{PI, cos, max, sin, sqrt};

use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::sweep::Section;
use crate::tower::PLINTH;
use crate::vec::{Dice, Place, UP, V3, mix, noise, rough, step, sub, unit};

/// Outer edges of the pit in the slab: x range and half width. The slab leaves this open.
pub const PIT_X: [f64; 2] = [-2.0, 18.5];
pub const PIT_HALF: f64 = 2.6;
/// Outer faces of the concrete block under the tower.
pub const BLOCK_HALF: f64 = 4.6;
pub const BLOCK_REAR: f64 = -8.3;

/// The line the exhaust follows down the middle of the elbow: a straight face at 45 degrees through
/// the point where the jet's axis lands, then an arc that turns level at the foot.
struct Curve {
    lip: [f64; 2],
    /// Where the arc begins, its radius, and the whole length of the line.
    bend: [f64; 2],
    radius: f64,
    length: f64,
}

/// How far the face reaches up beyond the jet's axis, m, across and up alike.
const LIP: f64 = 0.80;

impl Curve {
    fn new(l: &StandLayout) -> Curve {
        let [x, y, _] = l.impact;
        let foot = [l.bucket_exit[0], l.bucket_exit[1] - l.bucket_half_size[1] + 0.22];
        let half = sqrt(0.5);
        // The arc is as wide as makes it end exactly at the foot.
        let radius = (foot[0] - x - (y - foot[1])) / (2.0 * half - 1.0);
        let start = foot[0] - half * radius;
        let bend = [start, y - (start - x)];
        Curve { lip: [x - LIP, y + LIP], bend, radius, length: (start - x + LIP) / half + 0.25 * PI * radius }
    }

    /// The point a share `t` of the way along, 0 at the lip and 1 at the foot.
    fn at(&self, t: f64) -> [f64; 2] {
        let half = sqrt(0.5);
        let straight = (self.bend[0] - self.lip[0]) / half;
        let s = t * self.length;
        if s <= straight {
            return [self.lip[0] + half * s, self.lip[1] - half * s];
        }
        let a = 0.25 * PI - (s - straight) / self.radius;
        let center = [self.bend[0] + half * self.radius, self.bend[1] + half * self.radius];
        [center[0] - self.radius * sin(a), center[1] - self.radius * cos(a)]
    }

    /// A point `out` meters off the surface, toward the jet if positive.
    fn off(&self, t: f64, out: f64, z: f64) -> V3 {
        let (a, b) = (self.at(max(t - 0.01, 0.0)), self.at((t + 0.01).min(1.0)));
        let d = unit([b[0] - a[0], b[1] - a[1], 0.0]);
        let p = self.at(t);
        [p[0] - d[1] * out, p[1] + d[0] * out, z]
    }
}

pub fn bucket(m: &mut Mesh, l: &StandLayout) {
    let c = Curve::new(l);
    let w = l.bucket_half_size[0];
    plate(m, &c, w);
    ribs(m, &c, w);
    water_holes(m, &c, w);
    legs(m, &c, w, l);
    deluge(m, &c, w);
}

/// The hot face, slightly dished, its back, and two cheeks along the sides.
fn plate(m: &mut Mesh, c: &Curve, w: f64) {
    let hot = MaterialId::ScorchedSteel.of(400);
    let dish = |s: f64| 0.10 * s * s * s * s;
    m.sheet(28, 48, hot, |u, v| {
        let s = 2.0 * u - 1.0;
        c.off(v, dish(s) + 0.004 * sin(v * 60.0) * (1.0 - s * s), s * w)
    });
    m.sheet(2, 48, MaterialId::RustySteel.of(401), |u, v| c.off(v, -0.12, (1.0 - 2.0 * u) * w));
    for s in [-1.0, 1.0] {
        let skin = MaterialId::ScorchedSteel.of(402);
        // Low at the lip, so that the end of the jet stays in view from the side.
        let low = |t: f64| 0.13 + 0.09 * (t * 3.0).min(1.0);
        for (z, flip) in [(s * w, s < 0.0), (s * (w + 0.03), s > 0.0)] {
            m.sheet(48, 3, skin, |u, v| c.off(if flip { u } else { 1.0 - u }, -0.14 + (0.14 + low(u)) * v, z));
        }
        m.sheet(48, 1, skin, |u, v| {
            let t = if s > 0.0 { u } else { 1.0 - u };
            c.off(t, low(u), s * w + if s > 0.0 { 0.03 * (1.0 - v) } else { -0.03 * (1.0 - v) })
        });
        // Weld beads where the cheeks meet the plate.
        for k in 0..12 {
            let (t0, t1) = (f64::from(k) / 12.0, f64::from(k + 1) / 12.0);
            m.weld(c.off(t0, dish(1.0) + 0.002, s * (w - 0.004)), c.off(t1, dish(1.0) + 0.002, s * (w - 0.004)), 0.011, 410 + k);
        }
    }
    for t in [0.0, 1.0] {
        let end = if t < 0.5 { 0.002 } else { 0.998 };
        m.beam(
            c.off(end, -0.06, -w),
            c.off(end, -0.06, w),
            Section::Tube(0.13, 0.03),
            sub(c.off(end, 1.0, 0.0), c.off(end, 0.0, 0.0)),
            MaterialId::ScorchedSteel.of(403),
        );
    }
    for t in [0.24, 0.47, 0.72] {
        for k in 0..8 {
            let z = |i: u32| w * (f64::from(i) / 4.0 - 1.0);
            m.weld(c.off(t, 0.004 + dish(z(k) / w), z(k)), c.off(t, 0.004 + dish(z(k + 1) / w), z(k + 1)), 0.009, 430 + k);
        }
    }
}

/// Ribs across the back, and a few along it.
fn ribs(m: &mut Mesh, c: &Curve, w: f64) {
    let skin = MaterialId::RustySteel.of(440);
    for i in 0..13 {
        let t = 0.02 + 0.96 * f64::from(i) / 12.0;
        let (a, b) = (c.off(t, -0.12, -w), c.off(t, -0.12, w));
        m.beam(a, b, Section::Angle(-0.10, 0.07), sub(c.off(t, 1.0, 0.0), c.off(t, 0.0, 0.0)), skin);
    }
    for z in [-w, -0.4, 0.4, w] {
        for i in 0..24 {
            let (t0, t1) = (f64::from(i) / 24.0, f64::from(i + 1) / 24.0);
            let (a, b) = (c.off(t0, -0.17, z), c.off(t1, -0.17, z));
            m.beam(a, b, Section::Tube(0.11, 0.012), sub(c.off(t0, 1.0, z), c.off(t0, 0.0, z)), skin);
        }
    }
}

/// Rows of drilled holes that feed water over the hot face.
fn water_holes(m: &mut Mesh, c: &Curve, w: f64) {
    for (row, t) in [0.035, 0.09, 0.15, 0.30, 0.40, 0.52, 0.66, 0.80].into_iter().enumerate() {
        for i in 0..22 {
            let s = (f64::from(i) + 0.5 + 0.5 * (row % 2) as f64) / 22.5 * 2.0 - 1.0;
            let out = 0.10 * s * s * s * s + 0.004 * sin(t * 60.0) * (1.0 - s * s);
            let p = c.off(t, out + 0.001, s * (w - 0.03));
            let n = sub(c.off(t, 1.0, 0.0), c.off(t, 0.0, 0.0));
            m.revolve(p, n, &[(0.0, 0.016), (0.004, 0.014), (0.004, 0.009)], 10, MaterialId::ScorchedSteel.of(450));
            m.revolve(p, n, &[(0.0015, 0.0095), (0.0015, 0.0)], 10, MaterialId::Rubber.of(451));
        }
    }
}

/// Stools and braces that hold the elbow against the jet.
fn legs(m: &mut Mesh, c: &Curve, w: f64, l: &StandLayout) {
    let floor = l.trench_floor;
    let skin = MaterialId::RustySteel.of(460);
    for z in [-w + 0.12, w - 0.12] {
        for t in [0.06, 0.34] {
            let top = c.off(t, -0.24, z);
            m.beam([top[0], floor, z], top, Section::Wide(0.20, 0.18), [1.0, 0.0, 0.0], skin);
            m.cuboid([top[0] - 0.2, floor, z - 0.2], [top[0] + 0.2, floor + 0.025, z + 0.2], skin);
            for (dx, dz) in [(-0.15, -0.15), (0.15, -0.15), (0.15, 0.15), (-0.15, 0.15)] {
                m.bolt([top[0] + dx, floor + 0.025, z + dz], UP, 0.045, skin);
            }
        }
        let (a, b) = (c.off(0.06, -0.3, z), c.off(0.34, -0.3, z));
        m.beam([a[0], floor + 0.1, z], [b[0], b[1] - 0.1, z], Section::Angle(0.09, 0.09), UP, skin);
        m.beam([-1.9, floor + 0.05, z], [a[0], a[1] - 0.3, z], Section::Tube(0.14, 0.14), UP, MaterialId::Primer.of(461));
        m.cuboid([-2.0, floor, z - 0.16], [-1.8, floor + 0.35, z + 0.16], skin);
    }
    for (t, y) in [(0.06, 0.35), (0.06, 1.7), (0.34, 0.35)] {
        let x = c.off(t, -0.24, 0.0)[0];
        m.beam([x, y, -w + 0.12], [x, y, w - 0.12], Section::Channel(0.14, 0.06), UP, skin);
    }
}

/// Water main, the header behind the lip, side headers and their nozzles.
fn deluge(m: &mut Mesh, c: &Curve, w: f64) {
    let pipe = MaterialId::FadedRed.of(470);
    let brass = MaterialId::Copper.of(471);
    let lip = c.off(0.02, -0.20, 0.0);
    let reach = w + 0.42;
    m.tube(&[[lip[0] - 0.05, lip[1], -reach], [lip[0] - 0.05, lip[1], reach]], 0.105, 22, pipe);
    for s in [-1.0, 1.0] {
        m.flange([lip[0] - 0.05, lip[1], s * (w + 0.2)], [0.0, 0.0, 1.0], 0.105, pipe);
        // Along the outside of each cheek, just under its edge so that the fire stays in view.
        let z = s * (w + 0.16);
        let path: Vec<V3> = (0..=20).map(|i| c.off(0.05 + 0.85 * f64::from(i) / 20.0, 0.02, z)).collect();
        m.tube(&path, 0.048, 14, pipe);
        for i in 0..11 {
            let t = 0.10 + 0.075 * f64::from(i);
            let p = c.off(t, 0.02, z);
            let high = 0.17 + 0.09 * (t * 3.0).min(1.0);
            let q = c.off(t, high, s * (w + 0.11));
            m.tube(&[p, c.off(t, high - 0.07, z), q], 0.012, 8, brass);
            let d = unit([0.15, -0.35, -s]);
            m.revolve(step(q, d, -0.02), d, &[(0.0, 0.0), (0.0, 0.02), (0.03, 0.02), (0.05, 0.012), (0.05, 0.0)], 8, brass);
        }
    }
    for i in 0..16 {
        let z = w * (f64::from(i) / 7.5 - 1.0) * 0.94;
        let p = [lip[0] - 0.05, lip[1] + 0.08, z];
        let tip = c.off(0.0, 0.09, z);
        m.pipe(&[p, [p[0] + 0.02, tip[1] + 0.06, z], tip], 0.013, 0.05, 8, brass);
    }
    // The main comes in along the pit floor from behind, through a big gate valve.
    let x = lip[0] - 0.05;
    let low = -0.02;
    m.pipe(&[[x, lip[1], reach], [x, low, reach], [x, low, -reach], [x, lip[1], -reach]], 0.105, 0.24, 22, pipe);
    m.pipe(
        &[
            [x, low, -0.7],
            [x - 0.75, low, -0.7],
            [x - 0.75, 0.28, -1.5],
            [x - 0.75, 0.28, -2.05],
            [-5.1, 0.28, -2.05],
            [-5.1, 0.28, -10.0],
            [-9.0, 0.28, -14.0],
        ],
        0.125,
        0.3,
        22,
        pipe,
    );
    m.gate_valve([-3.6, 0.28, -2.05], [1.0, 0.0, 0.0], [0.0, 0.8, 0.6], 0.125, pipe, MaterialId::SafetyPaint.of(472));
    m.gauge([-3.0, 0.75, -2.0], [0.0, 0.2, 1.0], 0.07, 473);
    m.rod([-3.0, 0.40, -2.05], [-3.0, 0.70, -2.03], 0.012, 8, brass);
    for x in [-4.6, -2.6] {
        m.cuboid([x - 0.12, 0.0, -2.2], [x + 0.12, 0.15, -1.9], MaterialId::Concrete.of(474));
    }
}

/// How deep the surface has broken away at a point along a wall.
fn spall(x: f64, y: f64, seed: u64) -> f64 {
    let broken = max(0.0, rough(x * 0.8, y * 1.6, 3, seed) - 0.66) * 0.55;
    broken + 0.006 * noise(x * 6.0, y * 6.0, seed + 9)
}

struct Wall {
    x: [f64; 2],
    /// Inner face toward the exhaust, and which way is out.
    z: f64,
    out: f64,
    bottom: f64,
    top: [f64; 2],
    seed: u64,
}

/// A cast wall whose hot side and top edge have crumbled.
fn wall(m: &mut Mesh, w: &Wall) {
    let skin = MaterialId::Concrete.of(w.seed as u32);
    let long = w.x[1] - w.x[0];
    let n = (long / 0.15) as u32;
    let x = |u: f64| w.x[0] + long * u;
    let top = |u: f64| w.top[0] + (w.top[1] - w.top[0]) * u - 0.5 * max(0.0, rough(x(u) * 0.9, 3.7, 3, w.seed + 5) - 0.6);
    let flip = |u: f64| if w.out > 0.0 { 1.0 - u } else { u };
    let inner = |u: f64, y: f64| [x(u), y, w.z + w.out * spall(x(u), y, w.seed)];
    m.sheet(n, 10, skin, |u, v| {
        let u = flip(u);
        inner(u, w.bottom + (top(u) - w.bottom) * v)
    });
    let outer = w.z + w.out * 0.4;
    m.sheet(n, 3, skin, |u, v| {
        let u = flip(u);
        mix(inner(u, top(u)), [x(u), top(u) - 0.015 * noise(x(u) * 3.0, 9.0, w.seed), outer], v)
    });
    m.sheet(n / 4, 2, skin, |u, v| {
        let u = flip(u);
        [x(u), top(u) - 0.015 * noise(x(u) * 3.0, 9.0, w.seed) - (top(u) + 0.3) * v, outer]
    });
    for (i, end) in w.x.into_iter().enumerate() {
        let u = i as f64;
        let c = [[end, -0.3, outer], [end, w.bottom, w.z], [end, top(u), w.z], [end, top(u), outer]];
        let face = if (i == 1) == (w.out > 0.0) { [c[0], c[1], c[2], c[3]] } else { [c[3], c[2], c[1], c[0]] };
        m.face(&face, skin);
    }
    // Reinforcing bars show where the edge broke away.
    let mut dice = Dice::new(w.seed);
    for _ in 0..10 {
        let u = dice.roll();
        let y = top(u) - dice.between(0.03, 0.10);
        let half = dice.between(0.15, 0.4) / long;
        m.rod(
            [x((u - half).max(0.0)), y, w.z + w.out * 0.012],
            [x((u + half).min(1.0)), y - 0.01, w.z + w.out * 0.012],
            0.008,
            6,
            MaterialId::RustySteel.of(dice.seed()),
        );
    }
}

pub fn trench(m: &mut Mesh, l: &StandLayout) {
    let half = l.trench_half_width;
    let floor = l.trench_floor;
    let end = l.trench_x[1];
    // The side toward the cameras is low, so that the exhaust stays in view.
    wall(m, &Wall { x: [-1.6, end], z: half, out: 1.0, bottom: floor, top: [0.27, 0.22], seed: 500 });
    wall(m, &Wall { x: [BLOCK_HALF, end], z: -half, out: -1.0, bottom: floor, top: [1.45, 0.95], seed: 501 });
    let skin = MaterialId::Concrete.of(502);
    m.cuboid([PIT_X[0], -0.5, -PIT_HALF], [-1.6, 0.24, PIT_HALF], skin);
    // The floor falls toward a gutter along each side, then climbs out to the desert.
    // Rows stand close together at the gutters and far apart between them.
    let across = |v: f64| {
        let s = 2.0 * v - 1.0;
        s.signum() * (1.0 - helio_math::pow(1.0 - s.abs(), 1.6))
    };
    m.sheet(90, 24, MaterialId::Apron.of(503), |u, v| {
        let x = -1.6 + (PIT_X[1] + 1.6) * u;
        let z = -half * across(v);
        let near = (half - z.abs()) / 0.18;
        let gutter = if (0.4..1.6).contains(&near) { 0.05 * sin((near - 0.4) / 1.2 * PI) } else { 0.0 };
        let climb = max(0.0, (x - end) / (PIT_X[1] - end));
        [x, floor * (1.0 - climb) - gutter * (1.0 - climb) - 0.05 * max(0.0, rough(x, z, 3, 504) - 0.6) - 0.012 * climb, z]
    });
    for s in [-1.0, 1.0] {
        let z = [s * half, s * (PIT_HALF + 0.02)];
        m.cuboid([end, -0.3, z[0].min(z[1])], [PIT_X[1], -0.004, z[0].max(z[1])], skin);
    }
    block(m, l);
}

/// The heavy block under the tower: most of what the stand cost.
fn block(m: &mut Mesh, l: &StandLayout) {
    let front = -l.trench_half_width;
    let skin = MaterialId::Concrete.of(510);
    let wide = 2.0 * BLOCK_HALF;
    let x = |u: f64| BLOCK_HALF * (2.0 * u - 1.0);
    let dent = |u: f64, y: f64| spall(x(u), y, 511) * 0.8 * (1.0 - 0.6 * (y / PLINTH));
    let edge = |u: f64| 0.05 * max(0.0, rough(x(u) * 1.5, 8.0, 3, 512) - 0.5);
    m.sheet((wide / 0.13) as u32, 13, skin, |u, v| {
        let y = l.trench_floor + (PLINTH - edge(u) - l.trench_floor) * v;
        [x(u), y, front - dent(u, y)]
    });
    m.sheet((wide / 0.13) as u32, 2, skin, |u, v| {
        let y = PLINTH - edge(u);
        mix([x(u), y, front - dent(u, y)], [x(u), PLINTH, front - 0.4], v)
    });
    m.face(&[[-BLOCK_HALF, PLINTH, front - 0.4], [BLOCK_HALF, PLINTH, front - 0.4], [BLOCK_HALF, PLINTH, BLOCK_REAR], [-BLOCK_HALF, PLINTH, BLOCK_REAR]], skin);
    for s in [-1.0, 1.0] {
        let x = s * BLOCK_HALF;
        let c = [[x, -0.3, front], [x, -0.3, BLOCK_REAR], [x, PLINTH, BLOCK_REAR], [x, PLINTH - 0.02, front]];
        m.face(&if s > 0.0 { c } else { [c[3], c[2], c[1], c[0]] }, skin);
    }
    m.face(&[[BLOCK_HALF, -0.3, BLOCK_REAR], [-BLOCK_HALF, -0.3, BLOCK_REAR], [-BLOCK_HALF, PLINTH, BLOCK_REAR], [BLOCK_HALF, PLINTH, BLOCK_REAR]], skin);
    // An angle iron nosing, bent and torn in places, and iron rungs up the face.
    let iron = MaterialId::RustySteel.of(513);
    for (a, b, lift) in [(-4.6, -3.1, 0.0), (-3.05, -1.3, 0.012), (1.4, 2.9, 0.02), (2.95, 4.6, 0.0)] {
        m.beam([a, PLINTH + 0.006, front + 0.008], [b, PLINTH + 0.006 + lift, front + 0.008 + lift], Section::Angle(-0.07, 0.07), UP, iron);
    }
    for i in 0..5 {
        let y = 0.25 + 0.27 * f64::from(i);
        m.pipe(&[[-4.2, y, front - 0.05], [-4.2, y, front + 0.12], [-3.85, y, front + 0.12], [-3.85, y, front - 0.05]], 0.010, 0.03, 6, iron);
    }
    let paint = MaterialId::WhitePaint.of(514);
    m.stencil(&Place::new([3.05, 1.12, front + 0.006]), "TEST STAND", 0.27, paint);
    m.stencil(&Place::new([3.05, 0.62, front + 0.006]), "1", 0.42, paint);
    // Drains with their long stains, and a conduit that somebody added later.
    for x in [-3.3, 1.75, 4.3] {
        m.rod([x, 0.72, front - 0.05], [x, 0.70, front + 0.10], 0.045, 14, iron);
        m.rod([x, 0.70, front + 0.1005], [x, 0.70, front + 0.102], 0.036, 12, MaterialId::Rubber.of(516));
    }
    m.pipe(
        &[[1.35, PLINTH + 0.1, front + 0.03], [1.35, 0.30, front + 0.03], [4.55, 0.22, front + 0.03], [4.55, PLINTH + 0.1, front + 0.03]],
        0.017,
        0.12,
        8,
        MaterialId::Galvanized.of(515),
    );
    for x in [2.0, 2.9, 3.8] {
        m.clamp([x, 0.284 - 0.025 * (x - 1.35), front + 0.03], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], 0.017, MaterialId::Galvanized.of(517));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Height of the plate above a given x.
    fn height_at(c: &Curve, x: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let t = 0.5 * (lo + hi);
            if c.at(t)[0] < x { lo = t } else { hi = t }
        }
        c.at(lo)[1]
    }

    #[test]
    fn the_plate_meets_the_jet_where_the_layout_says() {
        let l = StandLayout::default();
        let c = Curve::new(&l);
        assert!((height_at(&c, l.impact[0]) - l.impact[1]).abs() < 1e-3);
        assert!((height_at(&c, l.impact[0] - 0.1) - height_at(&c, l.impact[0] + 0.1) - 0.2).abs() < 1e-3, "45 degrees where the axis lands");
        assert!((l.nozzle_exit[1] - l.impact[1] - 9.0 * 0.48).abs() < 1e-9, "nine exit diameters of free jet");
        let end = c.at(1.0);
        assert!((end[0] - l.bucket_exit[0]).abs() < 1e-9 && c.radius > 0.5, "ends at the foot, {end:?}, bend {}", c.radius);
        assert!((0..20).all(|i| c.at(f64::from(i) / 20.0)[1] > c.at(f64::from(i + 1) / 20.0)[1] - 1e-9), "always downhill");
    }
}
