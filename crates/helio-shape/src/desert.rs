//! Open ground, hills on the horizon, stones and scrub.

use alloc::vec;
use alloc::vec::Vec;
use helio_math::{PI, cos, max, min, pow, sin};

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::turn;
use crate::vec::{Dice, Place, V3, add, cross, length, rough, scale, step, sub, unit};

/// The slab around the stand: x range and z range.
pub const APRON_X: [f64; 2] = [-18.0, 24.0];
pub const APRON_Z: [f64; 2] = [-15.0, 22.0];
/// The observation point, 1,000 m from the engine, on a low rise.
pub const OBSERVATION: [f64; 2] = [259.0, 966.0];

fn ease(t: f64) -> f64 {
    let t = helio_math::clamp(t, 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Meters outside the slab. Negative inside.
fn outside(x: f64, z: f64) -> f64 {
    max(max(APRON_X[0] - x, x - APRON_X[1]), max(APRON_Z[0] - z, z - APRON_Z[1]))
}

/// Height of the surface a person would stand on, for placing cameras and things.
pub fn ground_height(x: f64, z: f64) -> f64 {
    let d = outside(x, z);
    if d <= 0.0 {
        return 0.0;
    }
    let bumps = 0.10 * (rough(x / 2.6, z / 2.6, 3, 41) - 0.5) * (0.6 + 0.4 * ease(d / 3.0));
    let swells = 1.6 * (rough(x / 70.0, z / 70.0, 3, 42) - 0.5) * ease((d - 10.0) / 120.0);
    let plain = 16.0 * (rough(x / 900.0, z / 900.0, 3, 43) - 0.5) * ease(d / 2500.0);
    let (dx, dz) = (x - OBSERVATION[0], z - OBSERVATION[1]);
    let rise = 9.0 * helio_math::exp(-(dx * dx + dz * dz) / (2.0 * 240.0 * 240.0));
    // The blast has swept a shallow apron of its own beyond the end of the trench.
    let swept = 0.12 * helio_math::exp(-((x - 27.0) * (x - 27.0) / 40.0 + z * z / 14.0));
    bumps + swells + plain + rise - swept - 0.015
}

pub fn desert(m: &mut Mesh, bunker: V3) {
    ground(m);
    hills(m);
    stones(m, bunker);
    scrub(m, bunker);
}

/// Lines of the ground's grid in each direction.
const LINES: u32 = 172;
/// Each gap is wider than the last by this factor beyond the site.
const WIDER: f64 = 1.13;

/// Grid lines 1.5 m apart near the stand and ever farther apart beyond: 120 m at the observation point, where wider
/// ones would show as straight edges between light and dark.
fn spread(t: f64) -> f64 {
    let i = (t - 0.5) * f64::from(LINES);
    let a = i.abs();
    let far = 1.5 * if a <= 34.0 { a } else { 34.0 + (pow(WIDER, a - 34.0) - 1.0) / (WIDER - 1.0) };
    if i < 0.0 { -far } else { far }
}

fn ground(m: &mut Mesh) {
    m.sheet(LINES, LINES, MaterialId::Ground.of(700), |u, v| {
        let (x, z) = (spread(u) + 3.0, 3.5 - spread(v));
        // Sand laps over the slab's edge here and there; farther in, the ground drops out of sight.
        let d = outside(x, z);
        let y = if d < -1.6 {
            -0.9
        } else if d < 0.0 {
            0.09 * (rough(x / 1.7, z / 1.7, 2, 44) - 0.5) + 0.03 * d - 0.01
        } else {
            ground_height(x, z)
        };
        [x, y, z]
    });
}

/// Three rows of ridges, each farther and higher than the one before.
fn hills(m: &mut Mesh) {
    for (row, (radius, height)) in [(4200.0, 95.0), (6000.0, 210.0), (8200.0, 380.0)].into_iter().enumerate() {
        let seed = 50 + row as u64;
        let crest = |a: f64| {
            let (x, z) = (cos(a) * 7.0, sin(a) * 7.0);
            let ridge = 1.0 - (2.0 * rough(x * 1.3, z * 1.3, 5, seed) - 1.0).abs() * 2.2;
            // Lower toward the observation point's side of the plain.
            let behind = 0.55 + 0.45 * ease(0.5 - 0.6 * sin(-a));
            height * behind * (0.25 + 0.75 * max(0.0, ridge)) * (0.5 + rough(x * 0.5, z * 0.5, 2, seed + 9))
        };
        m.sheet(480, 2, MaterialId::Hill.of(710 + row as u32), |u, v| {
            // Most of the columns stand where the cameras look, behind the stand.
            let a = turn(1.0 - u);
            let a = a - 0.62 * sin(a - 0.5 * PI);
            let r = radius + 900.0 * v + 160.0 * (rough(cos(a) * 30.0, sin(a) * 30.0 + v * 2.0, 2, seed + 3) - 0.5);
            [r * cos(a), -20.0 + (crest(a) + 20.0) * pow(v, 0.8), -r * sin(a)]
        });
    }
}

/// A lumpy stone of radius 1 with this many corners around and rows from bottom to top.
fn stone(seed: u64, around: u32, rows: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut dice = Dice::new(seed);
    let squash = [dice.between(0.8, 1.25), dice.between(0.45, 0.8), dice.between(0.7, 1.1)];
    m.sheet(around, rows, MaterialId::Rock.of(0), |u, v| {
        // The lowest ring lies in the ground, so no bottom is needed.
        let (a, b) = (turn(u), PI * (0.72 * v - 0.22));
        let ring = if v >= 1.0 { 0.0 } else { cos(b) };
        let d = [ring * cos(a), sin(b), -ring * sin(a)];
        let r = 0.72 + 0.55 * rough(d[0] * 1.4 + d[1] * 2.0, d[2] * 1.4 - d[1], 2, seed);
        [d[0] * r * squash[0], d[1] * r * squash[1], d[2] * r * squash[2]]
    });
    m
}

fn stones(m: &mut Mesh, bunker: V3) {
    let large: Vec<Mesh> = (0..8).map(|i| stone(800 + i, 8, 4)).collect();
    let small: Vec<Mesh> = (0..8).map(|i| stone(810 + i, 5, 2)).collect();
    let mut dice = Dice::new(61);
    let place = |m: &mut Mesh, x: f64, z: f64, size: f64, dice: &mut Dice| {
        if near(x, z, bunker) < 7.0 {
            return;
        }
        let at = [x, ground_height(x, z) + 0.12 * size, z];
        let shapes = if size > 0.0035 * watched_from(x, z, bunker) { &large } else { &small };
        m.stamp(&shapes[dice.pick(8) as usize], &Place::turned(at, dice.between(0.0, 2.0 * PI)).scaled(size), dice.seed());
    };
    for _ in 0..900 {
        let (a, r) = (dice.between(0.0, 2.0 * PI), 20.0 + 75.0 * pow(dice.roll(), 1.4));
        let (x, z) = (3.0 + r * cos(a) * 1.15, 3.0 + r * sin(a));
        if outside(x, z) > 0.4 {
            let size = 0.035 + 0.22 * pow(dice.roll(), 5.0);
            place(m, x, z, size, &mut dice);
        }
    }
    // Rubble thrown out beyond the end of the trench.
    for _ in 0..260 {
        let (x, z) = (24.4 + 14.0 * pow(dice.roll(), 1.5), dice.between(-6.0, 6.0));
        let size = 0.04 + 0.16 * pow(dice.roll(), 3.0);
        place(m, x, z, size, &mut dice);
    }
}

fn near(x: f64, z: f64, p: V3) -> f64 {
    length([x - p[0], 0.0, z - p[2]])
}

/// Meters to the closest camera that is set up on the ground.
fn watched_from(x: f64, z: f64, bunker: V3) -> f64 {
    [[30.0, 0.0, 52.0], [-15.0, 0.0, 30.0], bunker].into_iter().map(|c| near(x, z, c)).fold(f64::MAX, f64::min)
}

/// How much of a bush is drawn.
struct Growth {
    stems: u32,
    leaves: u32,
    /// Length of a leaf, or of the clump of leaves that one triangle stands for.
    leaf: f64,
    /// Round stems, or two triangles each.
    round: bool,
}

/// A creosote bush about 1 m high: bare stems that fan out, small leaves near their ends.
fn bush(seed: u64, g: &Growth) -> Mesh {
    let mut m = Mesh::with_tolerance(0.004);
    let mut dice = Dice::new(seed);
    let skin = MaterialId::Foliage.of(1);
    let mut tips = vec![];
    for i in 0..g.stems {
        let a = f64::from(i) * 2.399 + dice.between(-0.3, 0.3);
        let lean = dice.between(0.15, 0.85);
        let tall = dice.between(0.6, 1.05);
        let out = [cos(a), 0.0, sin(a)];
        let p = |t: f64, wobble: f64| add(scale(out, 0.05 + lean * t * (0.7 + 0.3 * t) + wobble), [wobble, tall * t * (1.15 - 0.25 * lean * t), wobble]);
        let path = [p(0.0, 0.0), p(0.4, dice.between(-0.03, 0.03)), p(0.75, dice.between(-0.05, 0.05)), p(1.0, 0.0)];
        if g.round {
            m.taper(&path, |t| 0.009 * (1.0 - 0.7 * t), 4, MaterialId::Wood.of(2));
        } else {
            // One blade, widest two thirds of the way up, where the leaves are.
            let wide = scale(unit(cross(sub(path[3], path[0]), [0.3, 0.2, 1.0])), 0.06);
            leafy(&mut m, &[path[0], add(path[2], wide), path[3], sub(path[2], wide)], skin);
        }
        tips.push(path);
    }
    for _ in 0..g.leaves {
        let path = tips[dice.pick(g.stems) as usize];
        let k = 1 + dice.pick(2) as usize;
        let on = step(path[k], sub(path[k + 1], path[k]), dice.roll());
        let jitter = |dice: &mut Dice, s: f64| [dice.between(-s, s), dice.between(-s, s), dice.between(-s, s)];
        let c = add(on, jitter(&mut dice, 0.09));
        let d = scale(unit(add(jitter(&mut dice, 1.0), [0.0, 0.4, 0.0])), g.leaf);
        let side = scale(unit(add(jitter(&mut dice, 1.0), [0.01, 0.0, 0.0])), g.leaf * 0.45);
        if length(cross(side, d)) > 1e-6 {
            leafy(&mut m, &[sub(c, side), add(c, side), add(c, d)], skin);
        }
    }
    m
}

/// Foliage shaded as part of a round crown, so that a bush reads as one soft shape.
fn leafy(m: &mut Mesh, corners: &[V3], skin: Skin) {
    let base = m.vertices.len() as u32;
    for p in corners {
        m.vertex(*p, unit(add(*p, [0.0, -0.15, 0.0])), [p[0], p[1]], skin);
    }
    for i in 1..corners.len() as u32 - 1 {
        m.indices.extend([base, base + i, base + i + 1]);
    }
}

/// Bushes in three makes, for how far away the closest camera is.
struct Scrub {
    close: Vec<Mesh>,
    middle: Vec<Mesh>,
    distant: Vec<Mesh>,
}

impl Scrub {
    fn new() -> Scrub {
        let kinds = |seed: u64, g: Growth| -> Vec<Mesh> { (0..5).map(|i| bush(seed + i, &g)).collect() };
        Scrub {
            close: kinds(900, Growth { stems: 18, leaves: 170, leaf: 0.06, round: true }),
            middle: kinds(920, Growth { stems: 11, leaves: 34, leaf: 0.13, round: false }),
            distant: kinds(940, Growth { stems: 15, leaves: 0, leaf: 0.0, round: false }),
        }
    }

    fn plant(&self, m: &mut Mesh, [x, z]: [f64; 2], size: f64, watched: f64, dice: &mut Dice) {
        let shapes = if watched < 24.0 {
            &self.close
        } else if watched < 60.0 {
            &self.middle
        } else {
            &self.distant
        };
        let at = [x, ground_height(x, z) - 0.02, z];
        m.stamp(&shapes[dice.pick(shapes.len() as u32) as usize], &Place::turned(at, dice.between(0.0, 2.0 * PI)).scaled(size), dice.seed());
    }
}

/// What the observer on the rise sees between the rise and the stand: the slope's edge is not a bare line.
fn scrub_on_the_rise(m: &mut Mesh, kinds: &Scrub) {
    let [x, z] = OBSERVATION;
    let toward = helio_math::atan2(-z, -x);
    let mut dice = Dice::new(73);
    for _ in 0..420 {
        let (a, r) = (toward + dice.between(-0.7, 0.7), 14.0 + 520.0 * pow(dice.roll(), 1.4));
        let at = [x + r * cos(a), z + r * sin(a)];
        if rough(at[0] / 14.0, at[1] / 14.0, 2, 72) > 0.42 {
            let size = dice.between(0.5, 1.15);
            kinds.plant(m, at, size, r, &mut dice);
        }
    }
}

fn scrub(m: &mut Mesh, bunker: V3) {
    let kinds = Scrub::new();
    scrub_on_the_rise(m, &kinds);
    let mut dice = Dice::new(71);
    let mut placed = 0;
    while placed < 620 {
        let (a, r) = (dice.between(0.0, 2.0 * PI), 26.0 + 210.0 * pow(dice.roll(), 1.3));
        let (x, z) = (3.0 + r * cos(a), 3.0 + r * sin(a));
        let sparse = rough(x / 14.0, z / 14.0, 2, 72);
        let watched = watched_from(x, z, bunker);
        // Nothing grows where the exhaust blows, on the road, or in front of the cameras.
        let blown = x > 20.0 && z.abs() < 5.0 + 0.25 * (x - 20.0) && x < 75.0;
        if outside(x, z) < 2.0 || sparse < 0.42 || blown || watched < 8.0 || on_road(x, z) {
            placed += u32::from(dice.roll() < 0.02);
            continue;
        }
        placed += 1;
        let size = dice.between(0.45, 1.0) * min(1.0, 0.55 + r / 150.0);
        kinds.plant(m, [x, z], size, watched, &mut dice);
    }
}

/// The dirt road from the slab's left edge to the gate. The ground material draws the same line.
pub fn on_road(x: f64, z: f64) -> bool {
    x < -16.0 && (z - road(x)).abs() < 3.4
}

/// Middle of the road, z for a given x.
pub fn road(x: f64) -> f64 {
    -8.0 - 9.0 * sin((x + 18.0) * 0.022)
}
