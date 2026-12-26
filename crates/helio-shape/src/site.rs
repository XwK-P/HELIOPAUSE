//! The slab around the stand and what stands on it: lamp posts, camera housings, scrap, covers.

use crate::bucket::{BLOCK_HALF, BLOCK_REAR, PIT_HALF, PIT_X};
use crate::desert::{APRON_X, APRON_Z, ground_height};
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh, Skin};
use crate::sweep::{Section, bend, hang};
use crate::vec::{Dice, Place, UP, V3, mix, noise, step, sub, unit};
use alloc::vec;

pub fn site(m: &mut Mesh, l: &StandLayout) {
    let mut dice = Dice::new(81);
    slab(m);
    covers(m, l, &mut dice);
    for (p, target) in [([9.5, -8.5], [2.0, 4.0, 0.0]), ([13.5, -6.8], [1.0, 3.0, 0.0]), ([12.5, 8.6], [0.0, 5.0, 0.0]), ([-10.2, 6.4], [0.0, 5.5, 0.0])] {
        camera_housing(m, p, target, &mut dice);
    }
    scrap(m, &mut dice);
    hoses(m, &mut dice);
    bollards(m);
}

/// The slab, with the pit left open and a thick outer edge.
fn slab(m: &mut Mesh) {
    let skin = MaterialId::Apron.of(1);
    let ([x0, x1], [z0, z1]) = (APRON_X, APRON_Z);
    let mut top = |a: [f64; 2], b: [f64; 2]| m.face(&[[a[0], 0.0, b[1]], [b[0], 0.0, b[1]], [b[0], 0.0, a[1]], [a[0], 0.0, a[1]]], skin);
    top([x0, z0], [x1, -PIT_HALF]);
    top([x0, PIT_HALF], [x1, z1]);
    top([x0, -PIT_HALF], [PIT_X[0], PIT_HALF]);
    top([PIT_X[1], -PIT_HALF], [x1, PIT_HALF]);
    let low = -0.35;
    m.face(&[[x0, low, z1], [x1, low, z1], [x1, 0.0, z1], [x0, 0.0, z1]], skin);
    m.face(&[[x1, low, z0], [x0, low, z0], [x0, 0.0, z0], [x1, 0.0, z0]], skin);
    m.face(&[[x1, low, z1], [x1, low, z0], [x1, 0.0, z0], [x1, 0.0, z1]], skin);
    m.face(&[[x0, low, z0], [x0, low, z1], [x0, 0.0, z1], [x0, 0.0, z0]], skin);
}

/// A row of loose concrete covers over the cable trench that leaves for the bunker, then trestles.
fn covers(m: &mut Mesh, l: &StandLayout, dice: &mut Dice) {
    let start: V3 = [-BLOCK_HALF - 2.6, 0.0, -3.6];
    let edge: V3 = [-13.0, 0.0, APRON_Z[1]];
    let d = unit(sub(edge, start));
    let n = 27;
    for i in 0..n {
        let at = mix(start, edge, (f64::from(i) + 0.5) / f64::from(n));
        let turned = helio_math::atan2(d[0], d[2]) + dice.between(-0.02, 0.02);
        let lid = Place::turned([at[0], 0.012 + dice.between(0.0, 0.012), at[2]], turned);
        m.block(&lid, [0.36, 0.02, 0.45], MaterialId::Concrete.of(dice.seed()));
        for x in [-0.2, 0.2] {
            m.ring(lid.point([x, 0.022, 0.0]), UP, 0.035, 0.006, 12, 5, MaterialId::RustySteel.of(3));
        }
    }
    // Beyond the slab the cables run on low wooden trestles.
    let goal = l.bunker_eye;
    let toward = unit([goal[0] - edge[0], 0.0, goal[2] - edge[2]]);
    let length = crate::vec::length([goal[0] - edge[0], 0.0, goal[2] - edge[2]]) - 3.0;
    let spans = 26u32;
    let head = |i: u32| {
        let p = step(edge, toward, 0.6 + length * f64::from(i) / f64::from(spans));
        [p[0], ground_height(p[0], p[2]) + 0.48, p[2]]
    };
    let side = [toward[2], 0.0, -toward[0]];
    for i in 0..=spans {
        let p = head(i);
        let wood = MaterialId::Wood.of(dice.seed());
        m.beam(step(p, side, -0.45), step(p, side, 0.45), Section::Tube(0.09, 0.07), UP, wood);
        for s in [-0.36, 0.36] {
            m.beam(step(step(p, side, s * 1.25), UP, -0.62), step(p, side, s), Section::Tube(0.07, 0.07), toward, wood);
        }
        if i == spans {
            break;
        }
        let q = head(i + 1);
        for (k, r) in [0.024, 0.018, 0.03, 0.02].into_iter().enumerate() {
            let o = -0.3 + 0.19 * k as f64;
            let lift = 0.05 + r;
            m.tube(
                &hang(step(step(p, side, o), UP, lift), step(step(q, side, o), UP, lift), dice.between(0.05, 0.22), 6),
                r,
                5,
                MaterialId::Rubber.of(dice.seed()),
            );
        }
    }
}

/// A film camera in a steel tube on a stout post, looking at the stand through thick glass.
fn camera_housing(m: &mut Mesh, [x, z]: [f64; 2], target: V3, dice: &mut Dice) {
    let paint = MaterialId::WhitePaint.of(dice.seed());
    let post = MaterialId::PaintedSteel.of(dice.seed());
    let high = 1.25;
    m.base_plate([x, 0.0, z], 0.2, MaterialId::RustySteel.of(dice.seed()));
    m.beam([x, 0.03, z], [x, high - 0.1, z], Section::Wide(0.16, 0.15), [0.0, 0.0, 1.0], post);
    m.cuboid([x - 0.16, high - 0.1, z - 0.16], [x + 0.16, high - 0.07, z + 0.16], post);
    let at = [x, high + 0.10, z];
    let d = unit(sub(target, at));
    let place = Place::facing(at, d, UP);
    m.revolve(
        step(at, d, -0.36),
        d,
        &[
            (0.0, 0.0),
            (0.0, 0.17),
            (0.03, 0.17),
            (0.03, 0.145),
            (0.10, 0.145),
            (0.62, 0.145),
            (0.62, 0.175),
            (0.66, 0.175),
            (0.66, 0.15),
            (0.80, 0.16),
            (0.80, 0.145),
            (0.64, 0.125),
        ],
        28,
        paint,
    );
    m.revolve(step(at, d, 0.27), d, &[(0.0, 0.13), (0.002, 0.0)], 24, MaterialId::DarkGlass.of(1));
    m.bolt_circle(step(at, d, 0.30), d, 0.162, 10, 0.016, MaterialId::BareSteel.of(2));
    for s in [-0.12, 0.12] {
        m.block(&Place { at: place.point([s, -0.13, -0.05]), ..place }, [0.012, 0.06, 0.12], post);
    }
    m.ring(step(at, d, -0.1), d, 0.147, 0.006, 24, 6, MaterialId::BareSteel.of(3));
    let back = step(at, d, -0.36);
    m.tube(
        &bend(
            &[
                back,
                step(back, d, -0.18),
                [x - d[0] * 0.35, 0.5, z - d[2] * 0.35],
                [x - d[0] * 0.9, 0.02, z - d[2] * 0.9 + 0.2],
                [x - d[0] * 2.6, 0.015, z - d[2] * 2.2],
            ],
            0.2,
            5,
        ),
        0.013,
        7,
        MaterialId::Rubber.of(4),
    );
}

/// Stubs of an older stand, an engine ring on a cradle, beams and drums waiting to be used.
fn scrap(m: &mut Mesh, dice: &mut Dice) {
    let rust = |dice: &mut Dice| MaterialId::RustySteel.of(dice.seed());
    for (x, z, h, a) in [(9.6, 5.0, 1.05, 0.2), (10.7, 5.7, 1.25, -0.1), (10.1, 6.6, 0.8, 0.5)] {
        let place = Place::turned([x, 0.0, z], a);
        m.base_plate([x, 0.0, z], 0.22, rust(dice));
        m.beam([x, 0.03, z], [x, h, z], Section::Wide(0.30, 0.22), place.z, MaterialId::PaintedSteel.of(dice.seed()));
        m.block(&Place { at: [x, h + 0.01, z], ..place }, [0.15, 0.012, 0.19], rust(dice));
    }
    let c: V3 = [6.6, 0.26, 7.2];
    let steel = rust(dice);
    m.revolve(
        [c[0], 0.12, c[2]],
        UP,
        &[(0.0, 0.40), (0.0, 0.47), (0.03, 0.47), (0.03, 0.44), (0.22, 0.44), (0.22, 0.47), (0.25, 0.47), (0.25, 0.40), (0.0, 0.40)],
        40,
        steel,
    );
    m.bolt_circle([c[0], 0.37, c[2]], UP, 0.455, 20, 0.02, steel);
    for i in 0..4 {
        let a = f64::from(i) * 0.5 * helio_math::PI + 0.4;
        let d = [helio_math::sin(a), 0.0, helio_math::cos(a)];
        m.beam(step([c[0], 0.06, c[2]], d, 0.36), step([c[0], 0.06, c[2]], d, 0.95), Section::Wide(0.12, 0.10), UP, steel);
    }
    for i in 0..5 {
        let y = 0.09 + 0.17 * f64::from(i / 3);
        let z = -10.6 + 0.24 * f64::from(i % 3) + 0.12 * f64::from(i / 3);
        m.beam([5.6 + dice.between(-0.2, 0.2), y, z], [10.6 + dice.between(-0.4, 0.4), y, z], Section::Wide(0.16, 0.16), UP, rust(dice));
    }
    let drum = [
        (0.0, 0.0),
        (0.0, 0.28),
        (0.29, 0.285),
        (0.30, 0.297),
        (0.31, 0.285),
        (0.57, 0.285),
        (0.58, 0.297),
        (0.59, 0.285),
        (0.88, 0.28),
        (0.85, 0.27),
        (0.85, 0.0),
    ];
    for (x, z) in [(-8.9, -9.2), (-8.3, -9.5), (-8.6, -8.7), (15.5, -10.4), (16.2, -10.2)] {
        let paint: Skin = [MaterialId::OlivePaint, MaterialId::FadedRed, MaterialId::RustySteel][dice.pick(3) as usize].of(dice.seed());
        m.revolve([x, 0.0, z], UP, &drum, 24, paint);
    }
    m.revolve([-9.8, 0.285, -8.2], [0.7, 0.0, 0.7], &drum, 24, rust(dice));
    // Wooden cable drums.
    for (x, z, a, r) in [(-11.8, -5.2, 0.3, 0.75), (-12.9, -4.2, 1.2, 0.55)] {
        let axis = [helio_math::cos(a), 0.0, helio_math::sin(a)];
        let wood = MaterialId::Wood.of(dice.seed());
        m.revolve([x, r, z], axis, &[(0.0, 0.0), (0.0, r), (0.06, r), (0.06, r * 0.45)], 28, wood);
        m.revolve(step([x, r, z], axis, 0.06), axis, &[(0.0, r * 0.62), (0.52, r * 0.62)], 24, MaterialId::Rubber.of(dice.seed()));
        m.revolve(step([x, r, z], axis, 0.58), axis, &[(0.0, r * 0.45), (0.0, r), (0.06, r), (0.06, 0.0)], 28, wood);
    }
}

/// Fire hoses lying where they were dropped, and two water monitors aimed at the pit.
fn hoses(m: &mut Mesh, dice: &mut Dice) {
    let red = MaterialId::FadedRed.of(90);
    let brass = MaterialId::Copper.of(91);
    for (x, z, aim) in [(6.4, -4.6, [4.0, 1.5, 0.0]), (-3.6, 4.9, [-0.4, 2.0, 0.6])] {
        let at: V3 = [x, 0.62, z];
        m.revolve([x, 0.0, z], UP, &[(0.0, 0.0), (0.0, 0.20), (0.04, 0.20), (0.06, 0.07), (0.52, 0.06), (0.52, 0.10), (0.60, 0.10), (0.60, 0.0)], 20, red);
        let d = unit(sub(aim, at));
        m.taper(&[at, step(at, d, 0.25), step(at, d, 0.62)], |t| 0.055 - 0.025 * t, 16, brass);
        m.handwheel(step(at, UP, 0.12), UP, 0.09, red);
        let away = if z > 0.0 { 1.0 } else { -1.0 };
        let (mut p, mut path) = ([x, 0.10, z + away * 0.2], vec![[x, 0.10, z]]);
        for i in 0..42 {
            p[1] = 0.034;
            path.push(p);
            let t = f64::from(i) * 0.24;
            let turn = 2.4 * (noise(t, z, 92) - 0.5) + if away > 0.0 { 0.5 } else { -0.3 };
            p = [p[0] + 0.24 * helio_math::sin(turn) - 0.05, p[1], p[2] + away * 0.24 * helio_math::cos(turn)];
        }
        m.tube(&path, 0.034, 10, MaterialId::Wood.of(dice.seed()));
    }
}

/// Short posts of filled pipe along the pit, striped yellow.
fn bollards(m: &mut Mesh) {
    for (x, z) in [(3.6, 3.4), (7.8, 3.4), (12.0, 3.4), (16.2, 3.4), (6.6, -3.5), (11.0, -3.5), (15.4, -3.5)] {
        let mut profile = vec![(0.0, 0.055)];
        profile.extend(crate::parts::dome(0.62, 0.055, 0.03, 4));
        m.revolve([x, 0.0, z], UP, &profile, 16, MaterialId::SafetyPaint.of((x * 10.0) as u32));
    }
    m.rod([-9.0, 0.3, BLOCK_REAR], [-9.0, 0.3, BLOCK_REAR - 0.4], 0.06, 10, MaterialId::Galvanized.of(95));
}
