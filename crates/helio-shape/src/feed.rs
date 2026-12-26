//! The engine's own plumbing: turbopump, main valves, steam generator, wiring.
//! Everything here is measured from the center of the nozzle exit, y up.
//! It hangs behind the engine (-z), so that the engine stays in view from the front.

use alloc::vec;
use helio_math::PI;

use crate::engine::EngineShape;
use crate::mesh::{MaterialId, Mesh};
use crate::parts::{dome, vessel};
use crate::sweep::{Section, bend};
use crate::vec::{Dice, Place, UP, V3, add, mix, step};

/// Center of the pump shaft, which runs along x.
const SHAFT: V3 = [0.10, 0.62, -0.66];
/// Where the pump's supply pipes come down through the deck.
pub const OXYGEN_IN: V3 = [-0.62, 2.38, -0.66];
pub const ALCOHOL_IN: V3 = [0.95, 2.38, -0.66];
/// Where the turbine's steam leaves, and its direction.
pub const EXHAUST: V3 = [1.45, -0.35, -1.25];

pub fn feed(m: &mut Mesh, exit: V3, e: &EngineShape) {
    let mut part = Mesh::with_tolerance(crate::engine::CLOSE);
    pump(&mut part);
    supply(&mut part);
    oxygen_line(&mut part, e);
    alcohol_line(&mut part, e);
    exhaust_duct(&mut part);
    steam_generator(&mut part);
    cradle(&mut part);
    screen(&mut part);
    instruments(&mut part, e);
    icicles(&mut part, e);
    m.stamp(&part, &Place::new(exit), 200);
}

/// One shaft: oxygen pump on the left, turbine in the middle, alcohol pump on the right.
fn pump(m: &mut Mesh) {
    let x = [1.0, 0.0, 0.0];
    let at = |dx: f64| [SHAFT[0] + dx, SHAFT[1], SHAFT[2]];
    let steel = MaterialId::BareSteel.of(1);
    let cold = MaterialId::FrostedAluminum.of(2);
    let cast = MaterialId::PaintedSteel.of(3);
    m.revolve(
        at(-0.13),
        x,
        &[
            (0.0, 0.05),
            (0.0, 0.10),
            (0.02, 0.17),
            (0.05, 0.185),
            (0.05, 0.205),
            (0.075, 0.205),
            (0.075, 0.185),
            (0.17, 0.185),
            (0.17, 0.205),
            (0.195, 0.205),
            (0.195, 0.185),
            (0.215, 0.17),
            (0.235, 0.10),
            (0.235, 0.05),
        ],
        40,
        MaterialId::ScorchedSteel.of(4),
    );
    for (dx, way) in [(-0.055, -1.0), (0.065, 1.0)] {
        m.bolt_circle(at(dx), [way, 0.0, 0.0], 0.195, 20, 0.014, steel);
    }
    m.rod(at(-0.36), at(0.46), 0.045, 18, steel);
    // Pump casings: a drum inside each scroll, and a bolted cover on the outer end.
    for (dx, way, skin) in [(-0.30, -1.0, cold), (0.40, 1.0, cast)] {
        let out = [way, 0.0, 0.0];
        m.revolve(
            step(at(dx), out, -0.07),
            out,
            &[(0.0, 0.0), (0.0, 0.10), (0.02, 0.125), (0.11, 0.125), (0.11, 0.15), (0.13, 0.15), (0.13, 0.11), (0.17, 0.075), (0.20, 0.075)],
            32,
            skin,
        );
        m.bolt_circle(step(at(dx), out, 0.06), out, 0.138, 14, 0.014, steel);
        m.flange(step(at(dx), out, 0.14), out, 0.068, skin);
    }
    m.volute(at(-0.30), [-1.0, 0.0, 0.0], 0.10, 0.058, 1.42 * PI, cold);
    m.volute(at(0.40), x, 0.10, 0.058, 0.56 * PI, cast);
    // Gauge lines and a drain wander over the casing.
    for i in 0..5 {
        let a = at(-0.1 + 0.05 * f64::from(i));
        let p = [
            [a[0], a[1] + 0.19, a[2] + 0.03],
            [a[0], a[1] + 0.27, a[2] + 0.08],
            [a[0] - 0.3 + 0.12 * f64::from(i), a[1] + 0.33, a[2] + 0.18],
            [-0.52, 0.98 + 0.02 * f64::from(i), -0.44],
        ];
        m.pipe(&p, 0.004, 0.04, 6, MaterialId::Copper.of(10 + i));
    }
}

/// Flexible ducts from the deck down to both pump inlets.
fn supply(m: &mut Mesh) {
    for (top, inlet, skin, seed) in [
        (OXYGEN_IN, [SHAFT[0] - 0.50, SHAFT[1], SHAFT[2]], MaterialId::FrostedAluminum, 20),
        (ALCOHOL_IN, [SHAFT[0] + 0.60, SHAFT[1], SHAFT[2]], MaterialId::PaintedSteel, 21),
    ] {
        let skin = skin.of(seed);
        let knee = [top[0], inlet[1], inlet[2]];
        let above = |y: f64| [top[0], y, top[2]];
        m.tube(&bend(&[inlet, knee, above(0.98)], 0.13, 8), 0.068, 24, skin);
        m.flange(above(1.0), UP, 0.068, skin);
        m.bellows(above(1.03), above(1.33), 0.07, 9, if seed == 20 { skin } else { MaterialId::BareSteel.of(seed) });
        m.flange(above(1.36), UP, 0.068, skin);
        m.rod(above(1.38), top, 0.068, 24, skin);
        // Limit rods keep the bellows from stretching.
        for i in 0..3 {
            let a = f64::from(i) / 3.0 * 2.0 * PI + 0.4;
            let o = |y: f64| [top[0] + 0.135 * helio_math::cos(a), y, top[2] + 0.135 * helio_math::sin(a)];
            m.rod(o(0.96), o(1.40), 0.006, 6, MaterialId::BareSteel.of(seed));
            m.bolt(o(1.40), UP, 0.018, MaterialId::BareSteel.of(seed));
        }
    }
}

/// Pump to dome, through the main oxygen valve. Frosted all the way.
fn oxygen_line(m: &mut Mesh, e: &EngineShape) {
    let cold = MaterialId::FrostedAluminum.of(30);
    let top = e.top() + 0.105;
    let r = 0.046;
    let from = [SHAFT[0] - 0.30, SHAFT[1] + 0.12, SHAFT[2] + 0.13];
    let valve = [-0.40, top, -0.30];
    m.tube(&bend(&[from, [from[0], from[1] + 0.12, -0.50], [-0.40, top - 0.02, -0.56], valve], 0.10, 8), r, 20, cold);
    m.main_valve(valve, [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], r, cold);
    m.tube(&bend(&[[-0.40, top, -0.20], [-0.40, top, 0.0], [-0.17, top, 0.0]], 0.13, 8), r, 20, cold);
    m.flange([-0.262, top, 0.0], [1.0, 0.0, 0.0], r, cold);
}

/// Pump to the ring at the nozzle lip, through the main alcohol valve.
fn alcohol_line(m: &mut Mesh, e: &EngineShape) {
    let paint = MaterialId::PaintedSteel.of(40);
    let r = 0.044;
    let from = [SHAFT[0] + 0.40, SHAFT[1] - 0.05, SHAFT[2] + 0.16];
    let valve = [0.50, 0.36, -0.20];
    m.tube(&bend(&[from, [0.50, 0.61, -0.38], [0.50, 0.56, -0.20], valve], 0.10, 8), r, 20, paint);
    m.main_valve(valve, UP, [1.0, 0.0, 0.0], r, paint);
    let ring = e.skin(0.0) + 0.02;
    let end = [ring * 0.86, 0.05, -ring * 0.5];
    m.tube(&bend(&[[0.50, 0.24, -0.20], [0.50, 0.05, -0.20], end], 0.12, 8), r * 0.8, 20, paint);
    m.flange([0.41, 0.05, mix([0.50, 0.0, -0.20], end, 0.33)[2]], [end[0] - 0.50, 0.0, end[2] + 0.20], r * 0.8, paint);
    // A small bypass with its own valve.
    m.pipe(&[[0.50, 0.50, -0.20], [0.66, 0.50, -0.10], [0.66, 0.16, -0.10], [0.50, 0.12, -0.20]], 0.009, 0.05, 8, MaterialId::BareSteel.of(41));
    m.gate_valve([0.66, 0.33, -0.10], UP, [0.3, 0.0, 1.0], 0.010, MaterialId::Copper.of(42), MaterialId::RedPaint.of(42));
}

/// Water from the air freezes on the oxygen side and hangs from everything cold.
fn icicles(m: &mut Mesh, e: &EngineShape) {
    let mut dice = Dice::new(78);
    let valve = [-0.40, e.top() + 0.105, -0.30];
    let lines = [
        ([SHAFT[0] - 0.50, SHAFT[1] - 0.066, SHAFT[2]], [OXYGEN_IN[0], SHAFT[1] - 0.05, SHAFT[2]], 9),
        ([SHAFT[0] - 0.42, SHAFT[1] - 0.12, SHAFT[2]], [SHAFT[0] - 0.22, SHAFT[1] - 0.12, SHAFT[2]], 8),
        ([valve[0], valve[1] - 0.075, -0.52], [valve[0], valve[1] - 0.045, -0.06], 12),
        ([-0.35, valve[1] - 0.045, -0.01], [-0.30, valve[1] - 0.045, 0.0], 3),
        ([OXYGEN_IN[0] - 0.09, 0.985, OXYGEN_IN[2] + 0.05], [OXYGEN_IN[0] + 0.09, 0.985, OXYGEN_IN[2] + 0.06], 7),
    ];
    for (a, b, count) in lines {
        for _ in 0..count {
            let p = mix(a, b, dice.roll());
            let long = 0.02 + 0.10 * dice.roll() * dice.roll();
            m.taper(&[p, step(p, UP, -0.5 * long), step(p, UP, -long)], |t| 0.0065 * (1.0 - 0.85 * t), 6, MaterialId::FrostedAluminum.of(dice.seed()));
        }
    }
}

/// A plain steel screen between the engine and the wiring on the tower. It also gives the eye
/// a calm surface to read the engine against.
fn screen(m: &mut Mesh) {
    let (z, low, high) = (-1.60, 0.10, 2.10);
    let skin = MaterialId::PaintedSteel.of(120);
    for (i, (x0, x1)) in [(-2.02, -0.72), (-0.70, 0.62), (0.64, 1.92)].into_iter().enumerate() {
        let drop = 0.02 * i as f64;
        m.cuboid([x0, low + drop, z - 0.004], [x1, high, z], MaterialId::PaintedSteel.of(121 + i as u32));
        for x in [x0 + 0.04, x1 - 0.04] {
            for k in 0..7 {
                m.bolt([x, low + drop + 0.10 + 0.29 * f64::from(k), z], [0.0, 0.0, 1.0], 0.022, MaterialId::RustySteel.of(125));
            }
        }
        m.beam([x0, low + drop, z - 0.03], [x1, low + drop, z - 0.03], Section::Angle(0.05, 0.05), UP, skin);
    }
    for x in [-2.04, -0.71, 0.63, 1.94] {
        m.beam([x, low - 0.03, z - 0.06], [x, 2.42, z - 0.06], Section::Angle(0.06, 0.06), [0.0, 0.0, -1.0], MaterialId::RustySteel.of(126));
    }
}

/// The turbine's steam is led away from the stand through a wide thin pipe.
fn exhaust_duct(m: &mut Mesh) {
    let skin = MaterialId::ScorchedSteel.of(50);
    let start = [SHAFT[0] + 0.0, SHAFT[1] - 0.12, SHAFT[2] - 0.10];
    let path = bend(&[start, [0.10, 0.36, -1.02], [0.78, 0.22, -1.20], [EXHAUST[0], 0.12, EXHAUST[2]], EXHAUST], 0.2, 8);
    m.tube(&path, 0.082, 26, skin);
    let axis = [0.68, -0.14, -0.18];
    m.flange(mix([0.10, 0.36, -1.02], [0.78, 0.22, -1.20], 0.5), axis, 0.082, skin);
    let down = [0.0, -1.0, 0.0];
    m.revolve(step(EXHAUST, down, -0.02), down, &[(0.0, 0.086), (0.02, 0.096), (0.06, 0.096), (0.06, 0.074), (-0.1, 0.07)], 26, skin);
}

/// Peroxide tank, catalyst pot and the small valve between them.
fn steam_generator(m: &mut Mesh) {
    let white = MaterialId::WhitePaint.of(60);
    let foot = [0.96, 1.02, -1.02];
    m.revolve(foot, UP, &vessel(0.36, 0.17, 0.10, 8), 32, white);
    for y in [0.04, 0.32] {
        let r = 0.172;
        m.revolve(step(foot, UP, y), UP, &[(-0.015, r), (-0.015, r + 0.006), (0.015, r + 0.006), (0.015, r)], 32, MaterialId::BareSteel.of(61));
    }
    m.stencil_around(step(foot, UP, 0.18), [0.25, 0.0, 1.0], 0.17, "H2O2", 0.075, MaterialId::RedPaint.of(62));
    let pot = [0.30, 0.98, -0.80];
    let hot = MaterialId::ScorchedSteel.of(63);
    m.revolve(pot, UP, &vessel(0.20, 0.07, 0.045, 6), 24, hot);
    m.flange(step(pot, UP, 0.10), UP, 0.055, hot);
    m.pipe(&[step(pot, UP, -0.03), [0.30, 0.84, -0.80], [0.16, 0.80, -0.76], [0.13, 0.72, -0.74]], 0.024, 0.06, 12, hot);
    let brass = MaterialId::Copper.of(64);
    m.pipe(
        &[step(foot, UP, -0.09), [0.96, 0.84, -1.02], [0.62, 0.84, -0.94], [0.62, 1.30, -0.88], [0.30, 1.32, -0.80], step(pot, UP, 0.24)],
        0.012,
        0.05,
        10,
        brass,
    );
    m.gate_valve([0.80, 0.84, -0.98], [-0.34, 0.0, 0.08], [0.0, 0.0, 1.0], 0.014, brass, MaterialId::RedPaint.of(65));
    m.main_valve([0.62, 1.06, -0.91], UP, [0.2, 0.0, 1.0], 0.016, MaterialId::BareSteel.of(66));
    // Two spheres of nitrogen that push everything along.
    for (i, x) in [-0.92, -0.62].into_iter().enumerate() {
        let skin = MaterialId::PaintedSteel.of(70 + i as u32);
        m.ball([x, 0.42, -1.05], 0.145, 28, skin);
        m.ring([x, 0.42, -1.05], UP, 0.145, 0.006, 32, 6, skin);
        m.pipe(&[[x, 0.56, -1.05], [x, 0.72, -1.05], [x + 0.1, 0.78, -0.9], [-0.40, 0.90, -0.80]], 0.007, 0.05, 8, MaterialId::BareSteel.of(72));
    }
}

/// The welded frame of pipe and angle that carries the pump, hung from the stand above.
fn cradle(m: &mut Mesh) {
    let tube = MaterialId::Primer.of(80);
    let posts = [[-0.80, -0.42], [1.16, -0.42], [1.16, -1.22], [-1.10, -1.22]];
    for (i, [x, z]) in posts.into_iter().enumerate() {
        m.beam([x, 0.20, z], [x, 2.38, z], Section::Angle(0.05, 0.05), [if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0, 0.3], tube);
    }
    for y in [0.28, 0.90] {
        for i in 0..4 {
            // The front stays open at the lower level, where the engine's pipes come through.
            if i == 0 && y < 0.5 {
                continue;
            }
            let (a, b) = (posts[i], posts[(i + 1) % 4]);
            m.beam([a[0], y, a[1]], [b[0], y, b[1]], Section::Angle(0.05, 0.05), UP, tube);
            m.weld([a[0], y + 0.05, a[1]], [a[0], y - 0.01, a[1]], 0.007, 81 + i as u32);
        }
    }
    for x in [-0.30, 0.46] {
        m.beam([x, 0.36, -1.22], [x, 0.36, -0.40], Section::Channel(0.08, 0.04), UP, tube);
        m.cuboid([x - 0.05, 0.40, -0.74], [x + 0.05, 0.50, -0.58], tube);
    }
    m.rod([-0.80, 0.90, -0.42], [-1.10, 0.28, -1.22], 0.012, 8, tube);
    m.rod([1.16, 0.90, -0.42], [1.16, 0.28, -1.22], 0.012, 8, tube);
}

/// Transducer rack, terminal boxes and the loose wiring between them and the engine.
fn instruments(m: &mut Mesh, e: &EngineShape) {
    let mut dice = Dice::new(77);
    let grey = MaterialId::PaintedSteel.of(90);
    let front = [0.0, 0.0, 1.0];
    m.junction_box([-0.66, 1.05, -0.36], front, [0.26, 0.34, 0.12], grey);
    m.junction_box([1.02, 0.66, -0.36], front, [0.20, 0.26, 0.10], MaterialId::OlivePaint.of(91));
    m.block(&Place::new([-0.62, 0.70, -0.40]), [0.17, 0.12, 0.012], MaterialId::BareSteel.of(92));
    for i in 0..6u32 {
        let p = [-0.74 + 0.12 * f64::from(i % 3), 0.76 - 0.12 * f64::from(i / 3), -0.385];
        m.revolve(p, front, &[(0.0, 0.0), (0.0, 0.026), (0.045, 0.026), (0.045, 0.014), (0.08, 0.014), (0.08, 0.0)], 14, MaterialId::BareSteel.of(93 + i));
        let up = -0.66 + 0.02 * f64::from(i);
        m.pipe(&[step(p, front, 0.08), step(p, front, 0.13), [up, 0.80, p[2] + 0.12], [up, 0.89, -0.33]], 0.004, 0.03, 5, MaterialId::Rubber.of(100 + i));
    }
    // Pressure lines: thin copper with a coil in each, so that the engine can move.
    for i in 0..4u32 {
        let a = 2.6 + 0.42 * f64::from(i);
        let y = [0.10, 0.45, 0.72, e.top() + 0.02][i as usize];
        let r = e.skin(y) + 0.01;
        let tap = [r * helio_math::cos(a), y, -r * helio_math::sin(a)];
        let rack = [-0.74 + 0.12 * f64::from(i % 3), 0.70 - 0.12 * f64::from(i / 3), -0.36];
        coil(m, tap, rack, 0.028 + 0.004 * f64::from(i), 110 + i);
    }
    let boxes = [[-0.66, 0.87, -0.32], [1.02, 0.52, -0.32]];
    let ends: [(usize, V3); 9] = [
        (0, [-0.20, 0.96, 0.06]),
        (0, [-0.16, 0.62, 0.12]),
        (0, [-0.60, 1.07, -0.28]),
        (0, [-0.24, 0.66, -0.55]),
        (0, [-0.17, 0.42, -0.05]),
        (1, [0.24, 0.92, 0.02]),
        (1, [0.72, 0.36, -0.20]),
        (1, [0.22, 0.70, 0.06]),
        (1, [0.48, 0.72, -0.56]),
    ];
    for (from, to) in ends {
        let sag = dice.between(0.05, 0.16);
        let count = 2 + dice.pick(3);
        m.harness(boxes[from], to, sag, count, &mut dice);
    }
    for (from, x) in [(-0.60, -0.74), (1.04, 1.10)] {
        let y0 = if x < 0.0 { 1.22 } else { 0.79 };
        for _ in 0..7 {
            let (a, b) = (from + dice.between(-0.07, 0.07), x + dice.between(-0.06, 0.06));
            let path = [[a, y0, -0.36], [a, y0 + 0.16, -0.37], [b, y0 + 0.40, -0.44], [b + dice.between(-0.03, 0.03), 2.48, -0.46]];
            m.pipe(&path, dice.between(0.005, 0.011), 0.12, 6, MaterialId::Rubber.of(dice.seed()));
        }
    }
}

/// A thin line from `a` to `b` with two loops in the middle.
fn coil(m: &mut Mesh, a: V3, b: V3, radius: f64, seed: u32) {
    let middle = add(mix(a, b, 0.5), [0.0, 0.07, 0.0]);
    let mut path = vec![a, add(mix(a, middle, 0.6), [0.0, radius * 0.7, 0.0])];
    path.extend((0..=28).map(|i| {
        let t = f64::from(i) / 14.0 * 2.0 * PI;
        add(middle, [-radius * helio_math::sin(t), radius * helio_math::cos(t), 0.012 * t / PI])
    }));
    path.extend([add(mix(middle, b, 0.5), [0.0, radius * 0.7, 0.0]), b]);
    m.tube(&path, 0.0035, 6, MaterialId::Copper.of(seed));
    m.revolve(a, UP, &dome(0.0, 0.01, 0.01, 3), 8, MaterialId::BareSteel.of(seed));
}
