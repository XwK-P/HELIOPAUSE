//! Floors, railings, the outside stair, ladders, and what people left lying on the decks.

use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::sweep::Section;
use crate::tower::{DECK_FRONT, FRONT, PLATFORM, REAR};
use crate::vec::{Dice, Place, UP, V3, step};
use alloc::vec::Vec;

const EDGE: f64 = 3.7;
/// Where the outside stair meets the engine deck.
const STAIR_X: f64 = -4.72;

pub fn decks(m: &mut Mesh, l: &StandLayout) {
    let mut dice = Dice::new(21);
    let y = l.deck;
    let hatch = |x: f64, z: f64| x > -1.15 && x < 1.45 && z > -1.55 && z < 0.5;
    floor(m, [-EDGE, REAR], [EDGE, DECK_FRONT], y, hatch, &mut dice);
    let grey = MaterialId::SafetyPaint.of(40);
    m.handrail(&[[EDGE, y, REAR], [EDGE, y, DECK_FRONT], [-EDGE, y, DECK_FRONT], [-EDGE, y, -2.9]], grey);
    m.handrail(&[[-EDGE, y, -4.1], [-EDGE, y, REAR], [EDGE, y, REAR]], grey);
    // Around the hatch, as far as the tanks' legs, which close its rear.
    m.handrail(&[[-1.15, y, -0.2], [-1.15, y, 0.5], [1.45, y, 0.5], [1.45, y, -0.8]], grey);

    let front = FRONT + 0.2;
    // The ladder from below comes up through the floor; one steps off toward the left.
    let (left, right, fore) = (2.25, 3.15, REAR + 1.2);
    floor(m, [-EDGE, REAR], [EDGE, front], PLATFORM, |x, z| x > left && x < right && z < fore, &mut dice);
    m.handrail(&[[left, PLATFORM, fore], [right, PLATFORM, fore], [right, PLATFORM, REAR]], MaterialId::Galvanized.of(41));
    for z in [REAR + 1.4, REAR + 2.8, REAR + 4.2] {
        m.beam([-EDGE, PLATFORM - 0.12, z], [EDGE, PLATFORM - 0.12, z], Section::Channel(0.15, 0.06), UP, MaterialId::RustySteel.of(dice.seed()));
    }
    m.handrail(
        &[[-EDGE, PLATFORM, REAR], [-EDGE, PLATFORM, front], [EDGE, PLATFORM, front], [EDGE, PLATFORM, REAR], [-EDGE, PLATFORM, REAR]],
        MaterialId::Galvanized.of(41),
    );

    outside_stair(m, l);
    let iron = MaterialId::Galvanized.of(43);
    m.ladder([2.7, y, REAR + 0.35], PLATFORM - y + 1.0, [0.0, 0.0, 1.0], true, iron);
    m.ladder([-2.6, PLATFORM, REAR + 0.3], l.tower_top - PLATFORM, [0.0, 0.0, 1.0], true, iron);
    clutter(m, l, &mut dice);
}

/// Grating panels with gaps between them, left out where `hole` says so.
fn floor(m: &mut Mesh, lo: [f64; 2], hi: [f64; 2], y: f64, hole: impl Fn(f64, f64) -> bool, dice: &mut Dice) {
    let (nx, nz) = (helio_math::floor((hi[0] - lo[0]) / 1.85 + 0.5) as u32, helio_math::floor((hi[1] - lo[1]) / 0.92 + 0.5) as u32);
    let (w, d) = ((hi[0] - lo[0]) / f64::from(nx), (hi[1] - lo[1]) / f64::from(nz));
    for i in 0..nx {
        for k in 0..nz {
            let (x, z) = (lo[0] + w * f64::from(i), lo[1] + d * f64::from(k));
            let drop = dice.between(0.0, 0.006);
            // A panel that touches the hole is cut into four, and only the pieces in the way go.
            let parts = if hole(x + 0.5 * w, z + 0.5 * d) || [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)].iter().any(|(a, b)| hole(x + a * w, z + b * d)) {
                4
            } else {
                1
            };
            for p in 0..parts {
                let pw = w / f64::from(parts);
                let x = x + pw * f64::from(p);
                if hole(x + 0.5 * pw, z + 0.5 * d) || hole(x + 0.5 * pw, z + 0.15 * d) || hole(x + 0.5 * pw, z + 0.85 * d) {
                    continue;
                }
                m.grating([x + 0.004, z + 0.004], [x + pw - 0.004, z + d - 0.004], y - drop, 0.041, MaterialId::Grating.of(dice.seed()));
            }
        }
    }
}

/// Three flights up the left side, away from the exhaust.
fn outside_stair(m: &mut Mesh, l: &StandLayout) {
    let steel = MaterialId::RustySteel.of(50);
    let rail = MaterialId::SafetyPaint.of(51);
    let (near, far) = (STAIR_X, STAIR_X - 1.0);
    let (z0, z1) = (0.3, -3.05);
    let rise = l.deck / 3.0;
    m.stairs([near, 0.0, z0], [near, rise, z1], 0.86, steel, rail);
    m.stairs([far, rise, z1], [far, 2.0 * rise, z0], 0.86, steel, rail);
    m.stairs([near, 2.0 * rise, z0], [near, 3.0 * rise, z1], 0.86, steel, rail);
    let mut dice = Dice::new(22);
    for (y, z_lo, z_hi) in [(rise, z1 - 1.0, z1), (2.0 * rise, z0, z0 + 1.0), (3.0 * rise, z1 - 1.0, z1)] {
        m.grating([far - 0.46, z_lo], [near + 0.46, z_hi], y, 0.041, MaterialId::Grating.of(dice.seed()));
        for z in [z_lo + 0.03, z_hi - 0.03] {
            m.beam([far - 0.46, y - 0.11, z], [near + 0.46, y - 0.11, z], Section::Channel(0.14, 0.05), UP, steel);
        }
        let outer = if z_lo < z1 { z_lo } else { z_hi };
        let inner = if z_lo < z1 { z_hi } else { z_lo };
        m.handrail(&[[near + 0.46, y, outer], [far - 0.46, y, outer], [far - 0.46, y, inner]], rail);
        // Only the top landing leads on to the deck.
        if y < l.deck - 0.1 {
            m.handrail(&[[near + 0.46, y, inner], [near + 0.46, y, outer]], rail);
        }
    }
    m.grating([STAIR_X + 0.47, z1 - 1.0], [-EDGE - 0.01, z1], l.deck, 0.041, MaterialId::Grating.of(dice.seed()));
    for z in [z1 - 1.0, z1] {
        m.handrail(&[[near + 0.46, l.deck, z], [-EDGE, l.deck, z]], rail);
    }
    for (i, (x, z)) in [(far - 0.5, z0 + 0.95), (near + 0.5, z0 + 0.95), (far - 0.5, z1 - 0.95), (near + 0.5, z1 - 0.95)].into_iter().enumerate() {
        let top = if i < 2 { 2.0 * rise } else { l.deck + 1.05 };
        m.rod([x, 0.02, z], [x, top, z], 0.045, 14, MaterialId::Primer.of(52));
        m.cuboid([x - 0.12, 0.0, z - 0.12], [x + 0.12, 0.02, z + 0.12], steel);
        m.rod([x, rise * 0.4, z], [x, rise * 0.4 + 0.1, z], 0.055, 10, steel);
    }
    m.rod([far - 0.5, 0.3, z0 + 0.95], [far - 0.5, 2.0 * rise - 0.2, z1 - 0.95], 0.02, 8, steel);
    m.rod([far - 0.5, 2.0 * rise - 0.2, z0 + 0.95], [far - 0.5, 0.3, z1 - 0.95], 0.02, 8, steel);
    m.marker_light([near + 0.5, 1.6, z0 + 1.0], [0.0, 0.0, 1.0], 0.035, MaterialId::AmberMarker.of(53));
    m.marker_light([far - 0.5, 2.0 * rise + 1.2, z0 + 1.0], UP, 0.035, MaterialId::AmberMarker.of(54));
}

/// Tools, boxes, hoses and signs.
fn clutter(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let y = l.deck;
    let front: V3 = [0.0, 0.0, 1.0];
    m.sign([0.30, y + 0.80, 0.54], front, &["DANGER", "HIGH PRESSURE"], 0.08, MaterialId::RedPaint.of(62), MaterialId::WhitePaint);
    m.sign([EDGE + 0.04, y + 0.80, 1.2], [1.0, 0.0, 0.0], &["NO SMOKING", "WITHIN 100 M"], 0.13, MaterialId::RedPaint.of(63), MaterialId::WhitePaint);
    // A tool chest, a drum, a coil of hose, two extinguishers.
    m.cuboid([-3.3, y, 1.7], [-2.4, y + 0.55, 2.2], MaterialId::OlivePaint.of(64));
    m.cuboid([-3.32, y + 0.38, 1.68], [-2.38, y + 0.40, 2.22], MaterialId::BareSteel.of(65));
    m.revolve(
        [3.1, y, 2.1],
        UP,
        &[
            (0.0, 0.0),
            (0.0, 0.28),
            (0.02, 0.29),
            (0.29, 0.285),
            (0.30, 0.297),
            (0.31, 0.285),
            (0.57, 0.285),
            (0.58, 0.297),
            (0.59, 0.285),
            (0.86, 0.29),
            (0.88, 0.28),
            (0.85, 0.27),
            (0.85, 0.0),
        ],
        28,
        MaterialId::OlivePaint.of(66),
    );
    m.hose_coil([-EDGE + 0.05, y + 0.72, 0.8], [1.0, 0.0, 0.0], 0.26, 9, MaterialId::Rubber.of(67));
    for (x, z) in [(EDGE - 0.16, 0.2), (-EDGE + 0.16, -0.4)] {
        m.gas_bottle([x, y + 0.02, z], UP, 0.085, 0.55, MaterialId::FadedRed.of(68));
    }
    // Planks and pipe ends.
    for i in 0..4 {
        let z = 1.05 + 0.05 * f64::from(i);
        let bar = Place::turned([1.6 + dice.between(-0.1, 0.1), y + 0.03 + 0.045 * f64::from(i % 2), z + 0.15], dice.between(-0.06, 0.06));
        m.block(&bar, [1.1, 0.022, 0.10], MaterialId::Wood.of(dice.seed()));
    }
    for i in 0..5 {
        let z = -6.6 + 0.11 * f64::from(i);
        m.rod([-3.0, y + 0.05, z], [-0.9 + dice.between(-0.3, 0.3), y + 0.05, z], 0.045, 12, MaterialId::RustySteel.of(dice.seed()));
    }
    m.junction_box([3.25, PLATFORM + 0.9, FRONT + 0.16], front, [0.4, 0.5, 0.2], MaterialId::PaintedSteel.of(69));
    m.gas_bottle([-3.2, PLATFORM + 0.02, FRONT - 0.3], UP, 0.115, 1.4, MaterialId::PaintedSteel.of(70));
    m.gas_bottle([-2.92, PLATFORM + 0.02, FRONT - 0.3], UP, 0.115, 1.4, MaterialId::RustySteel.of(71));
    hoist(m, l);
}

/// The beam and chain hoist above everything, for lifting engines and tanks.
fn hoist(m: &mut Mesh, l: &StandLayout) {
    let y = l.tower_top + 0.16;
    let x = 0.35;
    let skin = MaterialId::SafetyPaint.of(80);
    let steel = MaterialId::RustySteel.of(81);
    m.beam([x, y, REAR - 0.3], [x, y, 2.4], Section::Wide(0.30, 0.15), UP, skin);
    for z in [REAR, FRONT] {
        m.beam([-l.tower_half - 0.2, y - 0.24, z], [l.tower_half + 0.2, y - 0.24, z], Section::Wide(0.20, 0.16), UP, steel);
    }
    m.sign([x - 0.085, y, 1.6], [-1.0, 0.0, 0.0], &["MAX 2 TONS"], 0.12, skin, MaterialId::Rubber);
    let trolley: V3 = [x, y - 0.14, 1.55];
    for s in [-1.0, 1.0] {
        m.plate(
            &Place::facing([x + s * 0.09, trolley[1] - 0.06, trolley[2]], [s, 0.0, 0.0], UP),
            &[[-0.15, -0.12], [0.15, -0.12], [0.15, 0.10], [-0.15, 0.10]],
            0.012,
            steel,
        );
        for z in [-0.09, 0.09] {
            m.rod([x + s * 0.02, trolley[1] + 0.02, trolley[2] + z], [x + s * 0.08, trolley[1] + 0.02, trolley[2] + z], 0.045, 14, steel);
        }
    }
    let block = [x, trolley[1] - 0.42, trolley[2]];
    m.revolve(
        [x - 0.13, block[1], block[2]],
        [1.0, 0.0, 0.0],
        &[(0.0, 0.0), (0.0, 0.13), (0.03, 0.16), (0.23, 0.16), (0.26, 0.13), (0.26, 0.0)],
        24,
        MaterialId::RedPaint.of(82),
    );
    m.rod([x, block[1] + 0.1, block[2]], [x, trolley[1] - 0.1, block[2]], 0.02, 8, steel);
    chain(m, [x - 0.03, block[1] - 0.15, block[2]], 1.5, 0.034);
    chain(m, [x + 0.10, block[1] - 0.15, block[2] + 0.02], 2.6, 0.016);
    let hook = [x - 0.03, block[1] - 1.72, block[2]];
    let curve: Vec<V3> = (0..=12)
        .map(|i| {
            let a = f64::from(i) / 12.0 * 4.3;
            step(step(hook, [0.0, 0.0, 1.0], 0.055 * helio_math::sin(a)), UP, 0.055 * helio_math::cos(a) - 0.02)
        })
        .collect();
    m.tube(&curve, 0.016, 8, steel);
}

/// Links turned a quarter each, hanging straight down from `top`.
fn chain(m: &mut Mesh, top: V3, drop: f64, link: f64) {
    let skin = MaterialId::RustySteel.of(83);
    let n = (drop / (link * 1.5)) as u32;
    for i in 0..n {
        let c = step(top, UP, -(f64::from(i) + 0.5) * link * 1.5);
        let side: V3 = if i % 2 == 0 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let path: Vec<V3> = (0..=8)
            .map(|k| {
                let a = f64::from(k) / 8.0 * 2.0 * helio_math::PI;
                step(step(c, side, 0.5 * link * helio_math::sin(a)), UP, link * helio_math::cos(a))
            })
            .collect();
        m.tube(&path, link * 0.17, 5, skin);
    }
}
