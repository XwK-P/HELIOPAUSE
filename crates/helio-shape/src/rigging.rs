//! What is strung from the top of the tower: guy wires, overhead leads, wind instruments.

use alloc::vec::Vec;
use helio_math::{PI, cos, max, sin};

use crate::buildings::{LAMP_POSTS, POST_TOP};
use crate::desert::ground_height;
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::sweep::{Section, hang};
use crate::tower::{FRONT, REAR};
use crate::vec::{Dice, UP, V3, mix, step, sub, unit};

pub fn rigging(m: &mut Mesh, l: &StandLayout) {
    let h = l.tower_half;
    let y = l.tower_top - 0.35;
    // The guys go to the sides and the rear, clear of every view of the jet.
    for (i, (top, [x, z])) in [
        ([-h - 0.13, y, FRONT], [-19.5, 6.5]),
        ([h + 0.13, y, FRONT], [21.0, 5.5]),
        ([-h - 0.13, y, REAR], [-16.0, -21.0]),
        ([h + 0.13, y, REAR], [17.5, -22.5]),
    ]
    .into_iter()
    .enumerate()
    {
        guy(m, top, [x, max(ground_height(x, z), 0.0), z], 1200 + i as u32);
    }
    overhead_leads(m, l);
    wind_mast(m, [-h, l.tower_top, FRONT]);
}

/// A steel rope with a turnbuckle above a block of concrete.
fn guy(m: &mut Mesh, top: V3, ground: V3, seed: u32) {
    let steel = MaterialId::Galvanized.of(seed);
    let rust = MaterialId::RustySteel.of(seed);
    let up = unit(sub(top, ground));
    let ring = step(step(ground, UP, 0.34), up, 0.12);
    m.cuboid([ground[0] - 0.45, ground[1] - 0.4, ground[2] - 0.35], [ground[0] + 0.45, ground[1] + 0.28, ground[2] + 0.35], MaterialId::Concrete.of(seed));
    m.rod(step(ground, UP, 0.24), ring, 0.022, 8, rust);
    let (a, b) = (step(ring, up, 0.10), step(ring, up, 0.55));
    for side in [-1.0, 1.0] {
        let out = [0.026 * side * up[2], 0.0, -0.026 * side * up[0]];
        let shift = |p: V3| [p[0] + out[0], p[1], p[2] + out[2]];
        m.rod(shift(a), shift(b), 0.009, 6, rust);
    }
    for p in [a, b] {
        m.rod(step(p, up, -0.03), step(p, up, 0.03), 0.036, 10, rust);
    }
    m.rod(ring, step(a, up, 0.12), 0.013, 8, steel);
    m.rod(step(b, up, -0.12), step(b, up, 0.2), 0.013, 8, steel);
    m.wire(&hang(step(b, up, 0.18), top, 0.16, 24), 0.018, 7, steel);
    // Three rope clips, and rags tied on so that people see the wire.
    for k in 0..3 {
        let p = step(b, up, 0.32 + 0.11 * f64::from(k));
        m.rod(p, step(p, up, 0.035), 0.024, 8, rust);
    }
    m.rod(step(b, up, 1.2), step(b, up, 1.38), 0.03, 7, MaterialId::FadedRed.of(seed));
    m.ring(step(top, up, -0.05), UP, 0.05, 0.012, 14, 6, rust);
}

/// Power for the lamp posts hangs in bundles from the tower.
fn overhead_leads(m: &mut Mesh, l: &StandLayout) {
    let mut dice = Dice::new(130);
    let h = l.tower_half;
    for (i, ([x, z], corner)) in [(LAMP_POSTS[0], [-h - 0.2, 12.6, FRONT]), (LAMP_POSTS[1], [h + 0.2, 12.6, REAR + 0.4])].into_iter().enumerate() {
        let post = [x, POST_TOP - 0.25, z];
        let away = unit([corner[0] - post[0], 0.0, corner[2] - post[2]]);
        for k in 0..3 {
            let drop = 0.16 * f64::from(k);
            let (a, b) = (step(step(post, UP, -drop), away, 0.12), step(corner, UP, -drop));
            m.wire(&hang(a, b, dice.between(0.55, 0.75), 28), 0.016, 7, MaterialId::Rubber.of(131 + i as u32));
            for (p, d) in [(a, -1.0), (b, 1.0)] {
                let out = step(p, away, d * 0.02);
                m.revolve(
                    out,
                    UP,
                    &[(-0.04, 0.0), (-0.04, 0.022), (-0.015, 0.034), (0.0, 0.020), (0.015, 0.034), (0.04, 0.022), (0.04, 0.0)],
                    12,
                    MaterialId::WhitePaint.of(133),
                );
            }
        }
        let foot = step(corner, UP, -0.45);
        m.beam(foot, step(corner, UP, 0.12), Section::Angle(0.06, 0.06), [0.0, 0.0, 1.0], MaterialId::RustySteel.of(134));
        let leg = [if x < 0.0 { -h } else { h }, foot[1], corner[2]];
        m.beam(leg, foot, Section::Angle(0.06, 0.06), UP, MaterialId::RustySteel.of(135));
    }
}

/// Wind speed and direction decide whether a test may go ahead.
fn wind_mast(m: &mut Mesh, foot: V3) {
    let steel = MaterialId::Galvanized.of(140);
    let top = step(foot, UP, 1.9);
    m.taper(&[step(foot, UP, -0.4), mix(foot, top, 0.5), top], |t| 0.028 - 0.012 * t, 10, steel);
    let arm = step(foot, UP, 1.35);
    m.rod([arm[0] - 0.55, arm[1], arm[2]], [arm[0] + 0.5, arm[1], arm[2]], 0.012, 8, steel);
    // Three cups on the left.
    let hub: V3 = [arm[0] - 0.55, arm[1] + 0.22, arm[2]];
    m.rod(step(hub, UP, -0.24), step(hub, UP, 0.03), 0.014, 8, steel);
    for k in 0..3 {
        let a = 0.4 + 2.0 * PI * f64::from(k) / 3.0;
        let d = [cos(a), 0.0, sin(a)];
        let side = [-sin(a), 0.0, cos(a)];
        let cup = step(hub, d, 0.19);
        m.rod(hub, step(hub, d, 0.16), 0.006, 6, steel);
        let shell: Vec<(f64, f64)> = (0..=6)
            .map(|i| 0.5 * PI * f64::from(i) / 6.0)
            .map(|t| (-0.055 * cos(t), 0.055 * sin(t)))
            .chain((0..=6).rev().map(|i| 0.5 * PI * f64::from(i) / 6.0).map(|t| (-0.049 * cos(t), 0.049 * sin(t))))
            .collect();
        m.revolve(cup, side, &shell, 14, MaterialId::WhitePaint.of(141));
    }
    // The vane on the right points into a light wind from the left.
    let pin: V3 = [arm[0] + 0.5, arm[1] + 0.2, arm[2]];
    m.rod(step(pin, UP, -0.21), step(pin, UP, 0.02), 0.012, 8, steel);
    let wind = unit([-0.94, 0.0, 0.34]);
    m.rod(step(pin, wind, 0.30), step(pin, wind, -0.28), 0.007, 6, steel);
    m.ball(step(pin, wind, 0.31), 0.022, 10, MaterialId::RustySteel.of(142));
    let tail = step(pin, wind, -0.36);
    m.block(&crate::vec::Place::facing(tail, [wind[2], 0.0, -wind[0]], UP), [0.10, 0.09, 0.002], MaterialId::FadedRed.of(143));
}
