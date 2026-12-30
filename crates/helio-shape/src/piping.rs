//! Pipes, conduit, cable trays, gauges and boxes on the front of the tower, behind the engine.
//! This is the wall of hardware that the fire lights.

use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::{Section, bend};
use crate::tower::{FRONT, PLATFORM, PLINTH, REAR};
use crate::vec::{Dice, UP, V3, mix, step};
use alloc::vec;

/// Shelves of steel that the pipes are clamped to: height, and how far they stand forward.
const RACKS: [(f64, f64); 3] = [(3.3, FRONT + 0.05), (5.2, FRONT + 0.18), (7.1, FRONT + 0.05)];
const TOWARD: V3 = [0.0, 0.0, 1.0];

pub fn piping(m: &mut Mesh, l: &StandLayout) {
    let mut dice = Dice::new(31);
    let h = l.tower_half;
    for (y, z) in [RACKS[0], RACKS[2]] {
        let skin = MaterialId::RustySteel.of(dice.seed());
        m.beam([-h, y, z - 0.02], [h, y, z - 0.02], Section::Channel(0.12, -0.05), UP, skin);
    }
    risers(m, l, &mut dice);
    conduits(m, l, &mut dice);
    m.cable_tray([0.62, PLINTH + 0.1, FRONT + 0.16], [0.62, l.deck - 0.2, FRONT + 0.16], TOWARD, 0.36, 16, &mut dice);
    m.cable_tray([-h + 0.1, 5.62, FRONT + 0.22], [0.45, 5.62, FRONT + 0.22], TOWARD, 0.30, 12, &mut dice);
    m.cable_tray([2.95, l.deck + 0.3, FRONT + 0.15], [2.95, PLATFORM - 0.3, FRONT + 0.15], TOWARD, 0.30, 9, &mut dice);
    panel(m, [-2.55, 6.25, FRONT + 0.30], &mut dice);
    boxes(m, l, &mut dice);
    headers(m, l, &mut dice);
    loose_wires(m, &mut dice);
    cladding(m, l, &mut dice);
}

/// Corrugated iron nailed to the back of the frame against the wind. Some sheets are gone.
fn cladding(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let wide = 0.76;
    let n = (2.0 * l.tower_half / wide) as u32;
    for row in 0..3 {
        for i in 0..n {
            if dice.roll() < [0.12, 0.45, 0.62][row] {
                continue;
            }
            let material = [MaterialId::Galvanized, MaterialId::RustySteel, MaterialId::Galvanized, MaterialId::Primer][dice.pick(4) as usize];
            let (x0, y0) = (-l.tower_half + wide * f64::from(i), 1.75 + 2.35 * row as f64 + dice.between(-0.06, 0.06));
            let (tilt, z) = (dice.between(-0.012, 0.012), REAR + 0.19 + dice.between(0.0, 0.015));
            m.sheet(80, 1, material.of(dice.seed()), |u, v| {
                let (x, y) = (wide * 1.06 * u, 2.4 * v);
                [x0 + x + tilt * y, y0 + y - tilt * x, z + 0.011 * helio_math::sin(u * 20.0 * helio_math::PI)]
            });
        }
    }
    for y in [2.3, 3.4, 4.6, 5.8, 7.0, 8.2] {
        m.beam([-l.tower_half, y, REAR + 0.14], [l.tower_half, y, REAR + 0.14], Section::Angle(0.06, 0.06), UP, MaterialId::RustySteel.of(dice.seed()));
    }
}

fn pipe_skin(dice: &mut Dice) -> Skin {
    use MaterialId::*;
    [PaintedSteel, WhitePaint, RustySteel, Galvanized, FadedRed, OlivePaint, BareSteel, PaintedSteel][dice.pick(8) as usize].of(dice.seed())
}

/// Upright pipes of many sizes that jog sideways between lanes, with flanges, valves and clamps.
fn risers(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let lanes = [-3.05, -2.72, -2.42, -2.05, -1.72, -1.42, -1.1, 1.12, 1.42, 1.78, 2.1, 2.45, 2.75, 3.05];
    for (i, x) in lanes.into_iter().enumerate() {
        let r = [0.03, 0.055, 0.022, 0.075, 0.04, 0.03, 0.05][(i * 3 + 1) % 7];
        let skin = pipe_skin(dice);
        let z = FRONT + 0.16 + r + dice.between(0.0, 0.05);
        let top = if dice.roll() < 0.6 { l.deck + 0.4 } else { dice.between(6.0, 8.0) };
        let mut path = vec![[x, PLINTH - 0.4, z]];
        let mut now = x;
        for y in [2.6, 4.4, 6.4] {
            if dice.roll() < 0.35 {
                let next = now + dice.between(-0.30, 0.30);
                let y = y + dice.between(-0.3, 0.3);
                path.extend([[now, y, z], [next, y + 0.25, z]]);
                now = next;
            }
        }
        path.push([now, top, z]);
        if top < l.deck {
            path.push([now, top, REAR + 1.0]);
        }
        m.pipe(&path, r, r * 3.0, 14, skin);
        fittings(m, &path, r, skin, dice);
    }
}

/// Flanges, valves and clamps on the upright stretches of a pipe.
fn fittings(m: &mut Mesh, path: &[V3], r: f64, skin: Skin, dice: &mut Dice) {
    for w in path.windows(2) {
        let long = w[1][1] - w[0][1];
        if long < 1.0 || (w[0][0] - w[1][0]).abs() > 1e-6 {
            continue;
        }
        m.flange(mix(w[0], w[1], dice.between(0.2, 0.4)), UP, r, skin);
        if long > 1.4 && dice.roll() < 0.75 {
            let at = mix(w[0], w[1], dice.between(0.55, 0.8));
            let wheel = [MaterialId::FadedRed, MaterialId::SafetyPaint, MaterialId::OlivePaint][dice.pick(3) as usize].of(dice.seed());
            m.gate_valve(at, UP, [dice.between(-0.7, 0.7), 0.0, 1.0], r, skin, wheel);
        }
        for (y, back) in RACKS {
            if y > w[0][1] + 0.1 && y < w[1][1] - 0.1 {
                let p = [w[0][0], y, w[0][2]];
                m.clamp(p, UP, [0.0, 0.0, -1.0], r, MaterialId::Galvanized.of(dice.seed()));
                m.cuboid([p[0] - r, y - 0.02, back - 0.02], [p[0] + r, y + 0.02, p[2] - r - 0.02], MaterialId::Galvanized.of(7));
            }
        }
        if dice.roll() < 0.5 {
            let at = mix(w[0], w[1], dice.between(0.1, 0.9));
            m.rod(at, step(at, TOWARD, r + 0.07), 0.008, 6, MaterialId::Copper.of(dice.seed()));
            m.gauge(step(at, TOWARD, r + 0.10), [dice.between(-0.3, 0.3), 0.0, 1.0], 0.045, dice.seed());
        }
    }
}

/// Bundles of thin steel conduit with sweeping bends, side by side.
fn conduits(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    for (x0, x1, y1, count, depth) in [(-3.2, -0.25, 4.1, 6, 0.10), (3.2, 1.05, 6.55, 5, 0.12), (-0.9, -0.45, l.deck - 0.1, 5, 0.12), (1.0, 3.3, 2.5, 4, 0.30)]
    {
        for i in 0..count {
            let k = f64::from(i) * 0.045;
            let s = if x1 > x0 { 1.0 } else { -1.0 };
            let z = FRONT + depth;
            let path = [
                [x0 + s * k, PLINTH, z],
                [x0 + s * k, y1 - k, z],
                [x1 - s * k * 0.3, y1 - k, z],
                [x1, helio_math::min(y1 + 1.5 - 0.3 * f64::from(i % 3), l.deck), z],
            ];
            let path = if y1 > l.deck - 0.5 { vec![path[0], [x0 + s * k, 3.0, z], [x1 + s * k, 3.6, z], [x1 + s * k, y1, z]] } else { path.to_vec() };
            m.tube(&bend(&path, 0.16, 5), 0.0135, 8, MaterialId::Galvanized.of(dice.seed()));
        }
    }
}

/// A sheet steel board full of dials, with a hood, valves under it and copper lines behind.
fn panel(m: &mut Mesh, at: V3, dice: &mut Dice) {
    let [x, y, z] = at;
    let board = MaterialId::OlivePaint.of(600);
    m.cuboid([x - 0.62, y - 0.42, z - 0.02], [x + 0.62, y + 0.45, z], board);
    m.cuboid([x - 0.66, y + 0.45, z - 0.04], [x + 0.66, y + 0.47, z + 0.20], board);
    for i in 0..12u32 {
        let r = if i < 4 { 0.095 } else { 0.062 };
        let (gx, gy) = if i < 4 { (x - 0.45 + 0.30 * f64::from(i), y + 0.26) } else { (x - 0.52 + 0.148 * f64::from(i - 4), y + 0.02) };
        m.gauge([gx, gy, z + r * 0.4], TOWARD, r, dice.seed());
        m.cuboid([gx - 0.03, gy - r - 0.04, z], [gx + 0.03, gy - r - 0.018, z + 0.002], MaterialId::WhitePaint.of(601));
    }
    for i in 0..6u32 {
        let gx = x - 0.45 + 0.18 * f64::from(i);
        m.rod([gx, y - 0.25, z], [gx, y - 0.25, z + 0.07], 0.010, 8, MaterialId::Copper.of(602));
        m.handwheel(
            [gx, y - 0.25, z + 0.08],
            TOWARD,
            0.042,
            [MaterialId::FadedRed, MaterialId::BareSteel, MaterialId::SafetyPaint][(i % 3) as usize].of(603 + i),
        );
        m.pipe(
            &[
                [gx, y - 0.42, z - 0.05],
                [gx, y - 0.7 - 0.05 * f64::from(i), z - 0.05],
                [x + 1.6, y - 0.7 - 0.05 * f64::from(i), z - 0.05],
                [x + 2.0, y - 0.2, z + 0.6],
            ],
            0.006,
            0.05,
            6,
            MaterialId::Copper.of(610 + i),
        );
    }
    for s in [-0.58, 0.58] {
        m.beam([x + s, 5.2, z - 0.05], [x + s, y + 0.5, z - 0.05], Section::Angle(0.05, 0.05), TOWARD, MaterialId::RustySteel.of(604));
    }
}

fn boxes(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let z = FRONT + 0.27;
    let grey = |dice: &mut Dice| [MaterialId::PaintedSteel, MaterialId::OlivePaint, MaterialId::Galvanized][dice.pick(3) as usize].of(dice.seed());
    for (x, y, w, h) in [
        (-0.1, 4.55, 0.42, 0.55),
        (-0.62, 4.45, 0.22, 0.30),
        (1.35, 7.55, 0.30, 0.38),
        (0.15, 7.35, 0.34, 0.30),
        (2.6, 3.9, 0.46, 0.62),
        (-1.6, 2.35, 0.36, 0.46),
        (-3.1, 4.3, 0.26, 0.34),
        (2.0, 6.0, 0.24, 0.24),
        (3.1, 6.6, 0.22, 0.34),
        (-1.3, 7.9, 0.25, 0.22),
    ] {
        let skin = grey(dice);
        m.junction_box([x, y, z], TOWARD, [w, h, 0.18], skin);
        for i in 0..3 {
            let cx = x - 0.3 * w + 0.3 * w * f64::from(i);
            m.pipe(
                &[[cx, y - 0.5 * h, z], [cx, y - 0.5 * h - 0.25, z - 0.04], [cx + dice.between(-0.4, 0.4), y - 0.5 * h - 0.6, FRONT + 0.1]],
                0.011,
                0.08,
                7,
                MaterialId::Galvanized.of(dice.seed()),
            );
        }
    }
    // Seen past the jet from both sides, so the fire itself lights it.
    m.sign([-0.18, 6.08, FRONT + 0.34], TOWARD, &["ENGINE", "SN 001"], 0.125, MaterialId::WhitePaint.of(619), MaterialId::Rubber);
    m.sign([1.95, 7.95, FRONT + 0.30], TOWARD, &["LIQUID OXYGEN", "NO OIL"], 0.075, MaterialId::WhitePaint.of(620), MaterialId::RedPaint);
    m.sign([-1.55, 3.15, FRONT + 0.32], TOWARD, &["DANGER", "KEEP CLEAR"], 0.085, MaterialId::RedPaint.of(621), MaterialId::WhitePaint);
    m.sign([2.62, 4.52, FRONT + 0.30], TOWARD, &["440 V"], 0.08, MaterialId::SafetyPaint.of(622), MaterialId::Rubber);
    m.hose_coil([3.15, 2.9, FRONT + 0.32], TOWARD, 0.24, 8, MaterialId::Rubber.of(623));
    // Clocks and a horn above the deck, where the operators would look before leaving.
    m.gauge([-2.6, l.deck + 1.9, FRONT + 0.25], TOWARD, 0.16, 624);
    m.revolve(
        [3.15, l.deck + 2.2, FRONT + 0.25],
        [0.3, -0.1, 1.0],
        &[(0.0, 0.0), (0.0, 0.07), (0.12, 0.07), (0.16, 0.03), (0.30, 0.05), (0.42, 0.10), (0.48, 0.17), (0.48, 0.16), (0.40, 0.08)],
        24,
        MaterialId::PaintedSteel.of(625),
    );
}

/// Wide pipes that cross the tower level, and nitrogen bottles standing on the block.
fn headers(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let h = l.tower_half;
    for (y, z, r, skin) in [
        (2.35, FRONT + 0.42, 0.085, MaterialId::FadedRed.of(630)),
        (4.85, FRONT - 0.35, 0.11, MaterialId::PaintedSteel.of(631)),
        (7.65, FRONT - 0.30, 0.07, MaterialId::RustySteel.of(632)),
    ] {
        m.pipe(&[[-h - 0.5, y, z], [h + 0.35, y, z], [h + 0.35, y, REAR + 0.6], [h + 0.35, 0.5, REAR + 0.4]], r, 0.25, 20, skin);
        for x in [-2.3, 0.1, 2.0] {
            m.flange([x + dice.between(-0.3, 0.3), y, z], [1.0, 0.0, 0.0], r, skin);
        }
        m.gate_valve([1.25 + dice.between(-0.4, 0.2), y, z], [1.0, 0.0, 0.0], [0.0, 0.7, 0.7], r, skin, MaterialId::SafetyPaint.of(dice.seed()));
    }
    for i in 0..7u32 {
        let x = -2.75 + 0.26 * f64::from(i);
        let paint = [MaterialId::OlivePaint, MaterialId::PaintedSteel, MaterialId::RustySteel][(i % 3) as usize].of(640 + i);
        m.gas_bottle([x, PLINTH, FRONT - 0.55], UP, 0.115, 1.45, paint);
        m.pipe(
            &[[x, PLINTH + 1.55, FRONT - 0.55], [x, PLINTH + 1.72, FRONT - 0.48], [x + 0.13, PLINTH + 1.80, FRONT - 0.42]],
            0.006,
            0.04,
            6,
            MaterialId::Copper.of(650 + i),
        );
    }
    m.rod([-2.9, PLINTH + 1.80, FRONT - 0.42], [-0.9, PLINTH + 1.80, FRONT - 0.42], 0.018, 10, MaterialId::BareSteel.of(651));
    m.beam([-2.95, PLINTH + 1.0, FRONT - 0.42], [-1.0, PLINTH + 1.0, FRONT - 0.42], Section::Tube(0.05, 0.02), UP, MaterialId::RustySteel.of(652));
}

/// Cables that someone meant to tidy up.
fn loose_wires(m: &mut Mesh, dice: &mut Dice) {
    let z = FRONT + 0.36;
    let points = [[-3.2, 7.0], [-2.55, 5.8], [-1.6, 6.6], [-0.62, 4.4], [-0.1, 4.8], [0.62, 6.0], [1.35, 7.3], [2.0, 5.9], [2.6, 4.2], [3.1, 6.4]];
    for w in points.windows(2) {
        let p = |q: [f64; 2], dice: &mut Dice| [q[0] + dice.between(-0.1, 0.1), q[1], z + dice.between(-0.05, 0.05)];
        let (a, b) = (p(w[0], dice), p(w[1], dice));
        let sag = dice.between(0.10, 0.45);
        let count = 1 + dice.pick(3);
        m.harness(a, b, sag, count, dice);
    }
    // A few run forward under the deck to the engine's frame.
    for (from, to) in [
        ([-3.0, 7.9, z], [-1.10, 7.95, -1.25]),
        ([0.62, 8.2, z], [0.46, 8.0, -1.22]),
        ([2.0, 7.8, z], [1.16, 7.9, -1.22]),
        ([-1.3, 8.1, z], [-0.80, 8.15, -0.45]),
    ] {
        m.harness(from, to, 0.22, 5, dice);
    }
}
