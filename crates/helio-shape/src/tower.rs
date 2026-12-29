//! The steel frame: four columns that do not match, beams, braces and the thrust structure.
//! It was welded together from what the scrap yard had, on a block of concrete.

use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::Section;
use crate::vec::{Dice, Place, UP, V3, cross, dot, mix, step, sub, unit};
use alloc::vec;

/// Front and rear column lines. The front line stands behind the jet.
pub const FRONT: f64 = -3.0;
pub const REAR: f64 = -7.4;
/// Top of the concrete block that the columns stand on.
pub const PLINTH: f64 = 1.5;
/// Half the distance between the two cantilevered deck girders.
pub const GIRDER: f64 = 2.3;
/// Height of those girders. Their tops lie 5 cm under the floor.
pub const GIRDER_DEPTH: f64 = 0.62;
/// How far the engine deck reaches toward the cameras.
pub const DECK_FRONT: f64 = 2.7;
/// The upper working platform.
pub const PLATFORM: f64 = 13.4;

/// `thrust` is the height of the plate on top of the engine that pushes against the stand.
pub fn tower(m: &mut Mesh, l: &StandLayout, thrust: f64) {
    let mut dice = Dice::new(11);
    let h = l.tower_half;
    let columns = [[-h, FRONT], [h, FRONT], [h, REAR], [-h, REAR]];
    for (kind, [x, z]) in columns.into_iter().enumerate() {
        column(m, [x, z], kind, l, &mut dice);
    }
    let levels = [PLINTH + 0.25, 5.2, l.deck - 0.24, PLATFORM - 0.2, l.tower_top - 0.5];
    for y in levels {
        for i in 0..4 {
            let (a, b) = (columns[i], columns[(i + 1) % 4]);
            // The front bay stays open just above the block.
            if i == 0 && y < 2.0 {
                continue;
            }
            level_beam(m, [a[0], y, a[1]], [b[0], y, b[1]], &mut dice);
        }
    }
    for (k, w) in levels.windows(2).enumerate() {
        for i in 1..4 {
            let (a, b) = (columns[i], columns[(i + 1) % 4]);
            brace(m, [a[0], w[0], a[1]], [b[0], w[1], b[1]], (i + k) % 3, &mut dice);
        }
    }
    // One odd diagonal and a doubled pipe close the front bay behind the jet.
    let old = MaterialId::RustySteel.of(dice.seed());
    m.beam([-h, 5.1, FRONT - 0.1], [-0.4, PLINTH, FRONT - 0.1], Section::Angle(0.12, 0.12), UP, old);
    m.rod([h, 5.0, FRONT - 0.12], [0.5, PLINTH, FRONT - 0.12], 0.05, 14, MaterialId::Primer.of(3));
    brace(m, [-h, PLATFORM, FRONT], [h, l.tower_top - 0.5, FRONT], 1, &mut dice);
    thrust_structure(m, l, thrust, &mut dice);
}

/// Structural steel from four different jobs.
pub fn salvaged(dice: &mut Dice) -> Skin {
    let material =
        [MaterialId::PaintedSteel, MaterialId::PaintedSteel, MaterialId::Primer, MaterialId::RustySteel, MaterialId::OlivePaint][dice.pick(5) as usize];
    material.of(dice.seed())
}

fn column(m: &mut Mesh, [x, z]: [f64; 2], kind: usize, l: &StandLayout, dice: &mut Dice) {
    let (foot, splice, top) = ([x, PLINTH + 0.03, z], [x, l.deck + 1.1, z], [x, l.tower_top, z]);
    let toward: V3 = [0.0, 0.0, 1.0];
    m.base_plate([x, PLINTH, z], 0.30, MaterialId::RustySteel.of(dice.seed()));
    match kind {
        0 => m.beam(foot, splice, Section::Wide(0.30, 0.30), toward, MaterialId::PaintedSteel.of(20)),
        1 => laced_column(m, foot, splice, 0.34, MaterialId::Primer.of(21)),
        2 => {
            let skin = MaterialId::OlivePaint.of(22);
            m.beam([x - 0.10, foot[1], z], [x - 0.10, splice[1], z], Section::Channel(0.30, 0.09), toward, skin);
            m.beam([x + 0.10, foot[1], z], [x + 0.10, splice[1], z], Section::Channel(0.30, -0.09), toward, skin);
        }
        _ => m.rod(foot, splice, 0.16, 28, MaterialId::RustySteel.of(23)),
    }
    let upper = salvaged(dice);
    m.beam(splice, top, Section::Wide(0.24, 0.24), toward, upper);
    for s in [-1.0, 1.0] {
        let plate = salvaged(dice);
        m.gusset([x, splice[1], z + s * 0.165], [0.0, 0.0, s], [0.26, 0.7], plate);
        m.gusset([x + s * 0.165, splice[1], z], [s, 0.0, 0.0], [0.26, 0.7], plate);
    }
    // Stiffeners welded around the foot.
    for d in [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
        let at = step([x, PLINTH + 0.03, z], d, 0.15);
        let place = Place::facing(at, cross(d, UP), UP);
        let s = if dot(place.x, d) > 0.0 { 1.0 } else { -1.0 };
        let mut outline = [[0.0, 0.0], [s * 0.13, 0.0], [s * 0.13, 0.05], [0.0, 0.32]];
        if s < 0.0 {
            outline.reverse();
        }
        m.plate(&place, &outline, 0.014, MaterialId::RustySteel.of(24));
    }
}

/// Four angles tied together by crossing flat bars.
fn laced_column(m: &mut Mesh, foot: V3, top: V3, width: f64, skin: Skin) {
    let w = width * 0.5;
    let at = |x: f64, y: f64, z: f64| [foot[0] + x * w, y, foot[2] + z * w];
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        m.beam(at(x, foot[1], z), at(x, top[1], z), Section::Angle(0.075 * -z, 0.075 * x), [0.0, 0.0, 1.0], skin);
    }
    let n = ((top[1] - foot[1]) / 0.36) as u32;
    for i in 0..n {
        let y = |k: u32| foot[1] + (top[1] - foot[1]) * f64::from(k) / f64::from(n);
        for (a, b) in [((-1.0, 1.0), (1.0, 1.0)), ((1.0, -1.0), (-1.0, -1.0)), ((1.0, 1.0), (1.0, -1.0)), ((-1.0, -1.0), (-1.0, 1.0))] {
            let (a, b) = if i % 2 == 0 { (a, b) } else { (b, a) };
            let out = [(a.0 + b.0) * 0.5, 0.0, (a.1 + b.1) * 0.5];
            let (p, q) = (step(at(a.0, y(i), a.1), out, 0.006), step(at(b.0, y(i + 1), b.1), out, 0.006));
            m.beam(p, q, Section::Tube(0.008, 0.05), out, skin);
            m.bolt(step(mix(p, q, 0.03), out, 0.004), out, 0.03, skin);
        }
    }
}

/// A horizontal beam between two columns, with end plates and bolts.
fn level_beam(m: &mut Mesh, a: V3, b: V3, dice: &mut Dice) {
    let skin = salvaged(dice);
    let section = [Section::Wide(0.30, 0.16), Section::Wide(0.24, 0.20), Section::Channel(0.28, 0.09)][dice.pick(3) as usize];
    m.beam(a, b, section, UP, skin);
    let d = unit(sub(b, a));
    let out = unit(cross(UP, d));
    for (p, s) in [(a, 1.0), (b, -1.0)] {
        for side in [-1.0, 1.0] {
            let at = step(step(p, d, s * 0.30), out, side * 0.022);
            m.gusset(at, [out[0] * side, 0.0, out[2] * side], [0.30, 0.22], skin);
        }
    }
    for t in [0.25, 0.5, 0.75] {
        m.weld(step(step(mix(a, b, t), UP, -0.12), out, 0.012), step(step(mix(a, b, t), UP, 0.12), out, 0.012), 0.008, dice.seed());
    }
}

/// Diagonal bracing between the opposite corners of a bay, in one of three makes.
fn brace(m: &mut Mesh, low: V3, high: V3, make: usize, dice: &mut Dice) {
    let skin = salvaged(dice);
    let other = ([high[0], low[1], high[2]], [low[0], high[1], low[2]]);
    let d = unit(sub([high[0], 0.0, high[2]], [low[0], 0.0, low[2]]));
    let out = unit(cross(UP, d));
    match make {
        0 => {
            for ((a, b), s) in [((low, high), 0.03), (other, -0.05)] {
                m.beam(step(a, out, s), step(b, out, s), Section::Angle(0.09, 0.09), UP, skin);
            }
        }
        1 => {
            for ((a, b), s) in [((low, high), 0.02), (other, -0.02)] {
                m.wire(&[step(a, out, s), step(b, out, s)], 0.014, 8, skin);
                m.rod(step(mix(a, b, 0.40), out, s), step(mix(a, b, 0.44), out, s), 0.03, 8, MaterialId::RustySteel.of(skin.seed));
            }
            m.ring(mix(low, high, 0.5), out, 0.14, 0.016, 20, 6, skin);
        }
        _ => m.rod(low, high, 0.057, 14, skin),
    }
    let mut corners = vec![low, high];
    if make < 2 {
        corners.extend([other.0, other.1]);
    }
    for c in corners {
        let inward = unit(sub(mix(low, high, 0.5), c));
        for s in [-1.0, 1.0] {
            m.gusset(step(step(c, inward, 0.30), out, s * 0.05), [out[0] * s, 0.0, out[2] * s], [0.36, 0.42], skin);
        }
    }
}

/// The two girders that carry the deck out over the pit, with everything that hangs between them.
fn thrust_structure(m: &mut Mesh, l: &StandLayout, thrust: f64, dice: &mut Dice) {
    let top = l.deck - 0.05;
    let deep = GIRDER_DEPTH;
    for s in [-1.0, 1.0] {
        let x = s * GIRDER;
        let skin = if s < 0.0 { MaterialId::PaintedSteel.of(31) } else { MaterialId::Primer.of(32) };
        m.beam([x, top - deep * 0.5, REAR], [x, top - deep * 0.5, DECK_FRONT - 0.1], Section::Wide(deep, 0.28), UP, skin);
        let mut z = REAR + 0.5;
        while z < DECK_FRONT - 0.2 {
            for side in [-1.0, 1.0] {
                m.cuboid([x + side * 0.075 - 0.06, top - deep + 0.03, z - 0.006], [x + side * 0.075 + 0.06, top - 0.03, z + 0.006], skin);
            }
            z += 0.75;
        }
        let foot = [s * l.tower_half, 5.6, FRONT + 0.16];
        let head = [x, top - deep, 0.75];
        let strut = salvaged(dice);
        m.beam(foot, head, Section::Tube(0.16, 0.16), UP, strut);
        m.gusset([foot[0] - s * 0.09, foot[1] + 0.12, foot[2] + 0.1], [-s, 0.0, 0.0], [0.4, 0.5], strut);
        m.cuboid([x - 0.14, top - deep - 0.02, 0.5], [x + 0.14, top - deep, 1.05], strut);
        // A tension rod from the tower takes the rest of the overhang.
        let (a, b) = ([s * l.tower_half, PLATFORM + 0.3, FRONT + 0.13], [x, top + 0.02, DECK_FRONT - 0.35]);
        m.rod(a, b, 0.022, 10, MaterialId::RustySteel.of(33));
        m.rod(mix(a, b, 0.80), mix(a, b, 0.86), 0.04, 6, MaterialId::RustySteel.of(34));
        m.gusset([x, top + 0.14, DECK_FRONT - 0.33], [s, 0.0, 0.0], [0.2, 0.3], skin);
    }
    thrust_beams(m, thrust, top - deep);
    joists(m, l, dice);
}

/// The pair of beams that the engine pushes up against. They push on the girders from below.
fn thrust_beams(m: &mut Mesh, low: f64, high: f64) {
    let (middle, deep) = (0.5 * (low + high), high - low);
    let skin = MaterialId::PaintedSteel.of(35);
    let end = GIRDER + 0.16;
    for z in [-0.12, 0.12] {
        m.beam([-end, middle, z], [end, middle, z], Section::Wide(deep, 0.2), UP, skin);
        // Four bolts and a packing plate at each girder.
        for s in [-1.0, 1.0] {
            m.cuboid([s * GIRDER - 0.15, high - 0.001, z - 0.1], [s * GIRDER + 0.15, high + 0.012, z + 0.1], MaterialId::RustySteel.of(41));
            for (dx, dz) in [(-0.07, -0.055), (0.07, -0.055), (0.07, 0.055), (-0.07, 0.055)] {
                m.bolt([s * GIRDER + dx, high - 0.024, z + dz], [0.0, -1.0, 0.0], 0.038, MaterialId::BareSteel.of(42));
            }
        }
    }
    for x in [-1.6, -0.8, -0.22, 0.22, 0.8, 1.6] {
        for z in [-0.23, 0.23] {
            m.cuboid([x - 0.008, low + 0.03, z - 0.085], [x + 0.008, high - 0.03, z + 0.085], MaterialId::PaintedSteel.of(36));
        }
    }
    m.cuboid([-0.32, low, -0.24], [0.32, low + 0.022, 0.24], MaterialId::BareSteel.of(37));
    for x in [-0.27, 0.27] {
        for z in [-0.19, 0.19] {
            m.bolt([x, low, z], [0.0, -1.0, 0.0], 0.045, MaterialId::BareSteel.of(38));
        }
    }
}

/// The light channels under the floor, open around the engine.
fn joists(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let mut z = REAR + 0.7;
    while z < DECK_FRONT {
        let hatch = z > -1.6 && z < 0.55;
        let skin = salvaged(dice);
        let y = l.deck - 0.115;
        for (a, b) in if hatch { [(-3.7, -1.15), (1.45, 3.7)] } else { [(-3.7, 0.0), (0.0, 3.7)] } {
            m.beam([a, y, z], [b, y, z], Section::Channel(0.14, 0.06), UP, skin);
        }
        z += 0.8;
    }
    for (x0, x1, z) in [(-3.7, 3.7, DECK_FRONT), (-1.15, 1.45, 0.5), (-1.15, 1.45, -1.55)] {
        m.beam([x0, l.deck - 0.115, z], [x1, l.deck - 0.115, z], Section::Channel(0.18, 0.07), UP, MaterialId::PaintedSteel.of(39));
    }
    for x in [-3.7f64, 3.7, -1.15, 1.45] {
        let (z0, z1) = if x.abs() > 2.0 { (REAR, DECK_FRONT) } else { (-1.55, 0.5) };
        m.beam([x, l.deck - 0.115, z0], [x, l.deck - 0.115, z1], Section::Channel(0.18, 0.07), UP, MaterialId::PaintedSteel.of(40));
    }
}
