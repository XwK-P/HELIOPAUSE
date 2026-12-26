//! The night test stand: where everything is, and a first crude build of it.

use crate::mesh::{MaterialId, Mesh};

/// Outer dimensions of one engine, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineShape {
    pub throat_radius: f64,
    pub exit_radius: f64,
    pub chamber_radius: f64,
    pub chamber_length: f64,
    pub nozzle_length: f64,
}

/// The numbers that the steam, the light and the cameras need to agree on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandLayout {
    /// Center of the nozzle exit.
    pub nozzle_exit: [f64; 3],
    /// Where the jet's axis meets the deflector.
    pub impact: [f64; 3],
    /// Center of the opening the deflected exhaust leaves through, and its half width and height.
    pub bucket_exit: [f64; 3],
    pub bucket_half_size: [f64; 2],
    /// The concrete trench the exhaust runs along: x range, half width, depth of its floor.
    pub trench_x: [f64; 2],
    pub trench_half_width: f64,
    pub trench_floor: f64,
    /// Top of the engine deck.
    pub deck: f64,
    /// Half the tower's width.
    pub tower_half: f64,
    pub tower_top: f64,
    /// Center of the liquid oxygen tank's vent.
    pub vent: [f64; 3],
}

impl Default for StandLayout {
    fn default() -> Self {
        StandLayout {
            nozzle_exit: [0.0, 6.6, 0.0],
            impact: [0.0, 2.0, 0.0],
            bucket_exit: [2.6, 0.9, 0.0],
            bucket_half_size: [0.9, 1.3],
            trench_x: [2.6, 16.0],
            trench_half_width: 2.2,
            trench_floor: -0.2,
            deck: 9.0,
            tower_half: 3.0,
            tower_top: 18.0,
            vent: [1.2, 17.0, 0.6],
        }
    }
}

/// A floodlight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampSpec {
    pub position: [f64; 3],
    pub target: [f64; 3],
    /// Half angle of the beam, radians.
    pub half_angle: f64,
    /// Luminous intensity at the center of the beam, candela.
    pub candela: f64,
    /// Color temperature, K.
    pub kelvin: f64,
}

/// Everything solid on the site, and its lamps.
pub fn build_scene(layout: &StandLayout, engine: &EngineShape) -> (Mesh, Vec<LampSpec>) {
    let mut m = Mesh::default();
    // Ground, with a hole nowhere: the trench is drawn as raised walls until the real one is built.
    let g = 400.0;
    m.quad([[-g, 0.0, g], [g, 0.0, g], [g, 0.0, -g], [-g, 0.0, -g]], MaterialId::Ground, 1);
    m.cuboid([-14.0, 0.0, -11.0], [20.0, 0.05, 11.0], MaterialId::Concrete, 2);
    let h = layout.tower_half;
    let mut seed = 10;
    for (x, z) in [(-h, -h), (h, -h), (h, h), (-h, h)] {
        m.cuboid([x - 0.18, 0.05, z - 0.18], [x + 0.18, layout.tower_top, z + 0.18], MaterialId::PaintedSteel, seed);
        seed += 1;
    }
    let mut y = 3.0;
    while y <= layout.tower_top {
        for s in [-h, h] {
            m.cuboid([-h, y - 0.12, s - 0.1], [h, y + 0.12, s + 0.1], MaterialId::PaintedSteel, seed);
            m.cuboid([s - 0.1, y - 0.12, -h], [s + 0.1, y + 0.12, h], MaterialId::PaintedSteel, seed + 1);
            m.rod([-h, y - 3.0, s], [h, y, s], 0.07, 10, MaterialId::PaintedSteel, seed + 2);
            m.rod([s, y - 3.0, h], [s, y, -h], 0.07, 10, MaterialId::PaintedSteel, seed + 3);
            seed += 4;
        }
        y += 3.0;
    }
    engine_mesh(&mut m, layout, engine);
    m.revolve([0.0, layout.deck + 1.0, 0.0], [0.0, 1.0, 0.0], &[(0.0, 0.0), (0.2, 0.7), (0.5, 1.0), (4.0, 1.0), (4.3, 0.7), (4.5, 0.0)], 48, MaterialId::FrostedAluminum, 90);
    deflector(&mut m, layout);
    (m, lamps())
}

fn engine_mesh(m: &mut Mesh, layout: &StandLayout, e: &EngineShape) {
    let [x, y, z] = layout.nozzle_exit;
    let mut profile = vec![];
    let n = 24;
    for i in 0..=n {
        let t = f64::from(i) / f64::from(n);
        // From the exit up to the throat: a bell whose wall is steepest at the throat.
        let r = e.exit_radius - (e.exit_radius - e.throat_radius) * helio_math::pow(t, 1.8);
        profile.push((t * e.nozzle_length, r));
    }
    let top = e.nozzle_length + 0.12;
    profile.push((top, e.chamber_radius));
    profile.push((top + e.chamber_length, e.chamber_radius));
    profile.push((top + e.chamber_length + 0.1, 0.0));
    m.revolve([x, y, z], [0.0, 1.0, 0.0], &profile, 64, MaterialId::NickelAlloy, 80);
}

fn deflector(m: &mut Mesh, layout: &StandLayout) {
    let [ix, iy, _] = layout.impact;
    let w = layout.trench_half_width;
    let n = 16;
    let point = |i: u32| {
        let a = f64::from(i) / f64::from(n) * helio_math::PI / 2.0;
        let r = iy + 0.6;
        [ix - 1.4 + r * (1.0 - helio_math::cos(a)), 0.1 + r * (1.0 - helio_math::sin(a)), 0.0]
    };
    for i in 0..n {
        let (a, b) = (point(i), point(i + 1));
        m.quad([[a[0], a[1], -w], [a[0], a[1], w], [b[0], b[1], w], [b[0], b[1], -w]], MaterialId::RustySteel, 95);
    }
    for s in [-1.0, 1.0] {
        let (a, b) = (s * w, s * (w + 0.35));
        m.cuboid([-1.6, 0.0, a.min(b)], [layout.trench_x[1], 1.5, a.max(b)], MaterialId::Concrete, 96);
    }
}

fn lamps() -> Vec<LampSpec> {
    let lamp = |position, target| LampSpec { position, target, half_angle: 0.55, candela: 60_000.0, kelvin: 4200.0 };
    vec![
        lamp([-16.0, 11.0, 14.0], [0.0, 8.0, 0.0]),
        lamp([14.0, 11.0, 16.0], [0.0, 6.0, 0.0]),
        lamp([-12.0, 11.0, -16.0], [0.0, 9.0, 0.0]),
        lamp([20.0, 11.0, -14.0], [4.0, 3.0, 0.0]),
    ]
}
