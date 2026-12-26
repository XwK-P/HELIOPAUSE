//! Things farther away: the bunker, a water tower, the power line, a fence, parked trucks.

use alloc::vec::Vec;
use helio_math::PI;

use crate::desert::ground_height;
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::parts::dome;
use crate::sweep::{Section, hang};
use crate::vec::{Dice, Place, UP, V3, mix, noise, step, unit};

pub fn buildings(m: &mut Mesh, l: &StandLayout) {
    let mut dice = Dice::new(101);
    bunker(m, l.bunker_eye);
    water_tower(m, [13.0, -78.0]);
    power_line(m, &mut dice);
    fence(m, &mut dice);
    lamp_posts(m);
}

/// Low concrete walls with a viewing slit, banked with earth. The eye point is just behind the slit.
/// Its two slits are 0.10 m high in 0.46 m of concrete. One who stands close behind the first sees the whole stand.
/// The glass isn't drawn, because every surface here is solid.
fn bunker(m: &mut Mesh, eye: V3) {
    let front = unit([-eye[0], 0.0, -eye[2]]);
    // The inner face of the front wall is 0.95 m before the room's middle and 0.30 m before the eye.
    let place = Place::facing(step([eye[0], 0.0, eye[2]], front, -0.65), front, UP);
    let mut b = |lo: V3, hi: V3, material: MaterialId| {
        let half = [0, 1, 2].map(|i| 0.5 * (hi[i] - lo[i]));
        let mid = [0, 1, 2].map(|i| 0.5 * (hi[i] + lo[i]));
        m.block(&Place { at: place.point(mid), ..place }, half, material.of(801));
    };
    let c = MaterialId::Concrete;
    let (low, high) = (eye[1] - 0.05, eye[1] + 0.05);
    let roof = eye[1] + 0.85;
    // Front wall below and above the slits, and the piers between them.
    b([-5.0, -0.6, 0.95], [5.0, low, 1.41], c);
    b([-5.0, high, 0.95], [5.0, roof, 1.41], c);
    for (x0, x1) in [(-5.0, -0.305), (0.305, 1.40), (2.01, 5.0)] {
        b([x0, low, 0.95], [x1, high, 1.41], c);
    }
    b([-5.0, -0.6, -4.5], [-4.5, roof, 0.95], c);
    b([4.5, -0.6, -4.5], [5.0, roof, 0.95], c);
    b([-5.0, -0.6, -5.0], [5.0, roof, -4.5], c);
    b([-5.3, roof, -5.3], [5.3, roof + 0.45, 1.9], c);
    b([-4.5, 0.4, -4.5], [4.5, eye[1] - 1.6, 0.95], c);
    // Benches of instruments along the back wall are the only light inside.
    b([-3.6, eye[1] - 0.7, -4.5], [3.6, eye[1] + 0.1, -4.1], MaterialId::OlivePaint);
    for i in 0..6 {
        let x = -3.0 + 1.15 * f64::from(i);
        b([x, eye[1] - 0.25, -4.1], [x + 0.55, eye[1] - 0.05, -4.09], MaterialId::Window);
    }
    for x in [-1.2, 1.6] {
        b([x, roof + 0.45, -2.2], [x + 0.35, roof + 0.95, -1.85], MaterialId::Galvanized);
    }
    let mast = place.point([-3.8, roof + 0.45, -3.6]);
    m.rod(mast, step(mast, UP, 6.5), 0.045, 10, MaterialId::Galvanized.of(802));
    for h in [4.6, 5.6] {
        m.rod(step(step(mast, UP, h), place.x, -0.9), step(step(mast, UP, h), place.x, 0.9), 0.025, 8, MaterialId::Galvanized.of(803));
    }
    // Earth is heaped against the walls everywhere but under the slits.
    m.sheet(60, 10, MaterialId::Ground.of(804), |u, v| {
        let a = PI * (-0.30 + 1.60 * u);
        let (s, c) = (helio_math::sin(a), helio_math::cos(a));
        let (hw, hd) = (5.0, 3.4);
        let k = 1.0 / helio_math::pow(helio_math::pow((c / hw).abs(), 4.0) + helio_math::pow((s / hd).abs(), 4.0), 0.25);
        let slope = 1.0 - v;
        let r = k * 0.98 + 5.2 * slope;
        let p = place.point([c * r, 0.0, -1.8 - s * r]);
        let low = ground_height(p[0], p[2]) - 0.05;
        [p[0], low + (roof - 0.1 - low) * helio_math::pow(v, 0.8) + 0.25 * noise(p[0], p[2], 805) * slope, p[2]]
    });
}

/// A riveted tank with a pointed roof on four legs.
fn water_tower(m: &mut Mesh, [x, z]: [f64; 2]) {
    let base = ground_height(x, z);
    let paint = MaterialId::Galvanized.of(810);
    let steel = MaterialId::RustySteel.of(811);
    let floor = base + 15.5;
    let mut p: Vec<_> = dome(0.0, 3.1, 1.3, 8).into_iter().rev().map(|(h, r)| (-h, r)).collect();
    p.extend([(4.4, 3.1), (4.4, 3.35), (4.5, 3.35), (6.1, 0.25), (6.6, 0.12), (6.6, 0.0)]);
    m.revolve([x, floor, z], UP, &p, 40, paint);
    for h in [0.0, 1.45, 2.9, 4.3] {
        m.ring([x, floor + h, z], UP, 3.1, 0.035, 40, 6, paint);
    }
    m.revolve([x, floor - 0.1, z], UP, &[(0.0, 3.0), (0.0, 3.9), (0.08, 3.9), (0.08, 3.0)], 40, steel);
    for h in [0.6, 1.1] {
        m.ring([x, floor + h, z], UP, 3.85, 0.03, 40, 5, steel);
    }
    let foot = |i: i32| {
        let a = f64::from(i) * 0.5 * PI + 0.6;
        [helio_math::cos(a), helio_math::sin(a)]
    };
    let at = |i: i32, h: f64| {
        let ([c, s], r) = (foot(i), 4.3 - 1.4 * (h - base) / (floor - base));
        [x + c * r, h, z + s * r]
    };
    for i in 0..4 {
        m.rod(at(i, base - 0.3), at(i, floor + 0.8), 0.17, 12, steel);
        for k in 0..3 {
            let (h0, h1) = (base + 5.0 * f64::from(k) + 0.4, base + 5.0 * f64::from(k + 1));
            m.rod(at(i, h1), at(i + 1, h1), 0.07, 8, steel);
            m.rod(at(i, h0), at(i + 1, h1), 0.035, 6, steel);
            m.rod(at(i + 1, h0), at(i, h1), 0.035, 6, steel);
        }
    }
    m.rod([x, base - 0.2, z], [x, floor - 1.0, z], 0.30, 16, paint);
}

fn power_line(m: &mut Mesh, dice: &mut Dice) {
    let top = |i: i32| {
        let x = -190.0 + 38.0 * f64::from(i);
        let z = -52.0 + 3.0 * helio_math::sin(f64::from(i) * 1.7);
        [x, ground_height(x, z) + 8.6, z]
    };
    for i in 0..11 {
        let p = top(i);
        let wood = MaterialId::Wood.of(dice.seed());
        m.taper(&[[p[0], p[1] - 9.4, p[2]], [p[0], p[1] + 0.35, p[2]]], |t| 0.16 - 0.05 * t, 12, wood);
        m.beam([p[0], p[1], p[2] - 1.15], [p[0], p[1], p[2] + 1.15], Section::Tube(0.12, 0.10), UP, wood);
        for s in [-1.0, 1.0] {
            m.rod([p[0], p[1], p[2] + s * 0.7], [p[0], p[1] - 0.6, p[2]], 0.02, 6, MaterialId::Galvanized.of(820));
        }
        for z in [-1.05, 0.35, 1.05] {
            m.revolve(
                [p[0], p[1] + 0.06, p[2] + z],
                UP,
                &[(0.0, 0.02), (0.08, 0.02), (0.08, 0.05), (0.14, 0.05), (0.2, 0.025), (0.2, 0.0)],
                10,
                MaterialId::DarkGlass.of(821),
            );
            if i < 10 {
                let q = top(i + 1);
                let (a, b) = ([p[0], p[1] + 0.24, p[2] + z], [q[0], q[1] + 0.24, q[2] + z]);
                m.tube(&hang(a, b, 0.75 + 0.1 * dice.roll(), 14), 0.019, 5, MaterialId::Rubber.of(822));
            }
        }
    }
}

/// Posts, a top rail and barbed strands behind the stand and along both sides.
fn fence(m: &mut Mesh, dice: &mut Dice) {
    let skin = MaterialId::Galvanized.of(830);
    let corners = [[-95.0, 40.0], [-95.0, -66.0], [100.0, -66.0], [100.0, 45.0]];
    for w in corners.windows(2) {
        let long = helio_math::sqrt((w[1][0] - w[0][0]) * (w[1][0] - w[0][0]) + (w[1][1] - w[0][1]) * (w[1][1] - w[0][1]));
        let n = (long / 4.0) as u32;
        let post = |i: u32| {
            let t = f64::from(i) / f64::from(n);
            let (x, z) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
            [x, ground_height(x, z), z]
        };
        for i in 0..n {
            // The road leaves through a gate on the left.
            let gate = w[0][0] < -90.0 && w[1][0] < -90.0 && (post(i)[2] + 2.0).abs() < 7.0;
            let (a, b) = (post(i), post(i + 1));
            let lean = dice.between(-0.05, 0.05);
            m.rod(step(a, UP, -0.2), [a[0] + lean, a[1] + 2.3, a[2] + lean], 0.035, 7, skin);
            if gate {
                continue;
            }
            for h in [0.12, 1.15, 2.1, 2.3] {
                m.rod(step(a, UP, h), step(b, UP, h), if h == 2.1 { 0.03 } else { 0.02 }, 5, skin);
            }
        }
    }
}

/// Two plain poles with a floodlight each. The lamps themselves are placed in `stand.rs`.
fn lamp_posts(m: &mut Mesh) {
    for ([x, z], seed) in [(LAMP_POSTS[0], 840), (LAMP_POSTS[1], 841)] {
        let wood = MaterialId::Wood.of(seed);
        m.taper(&[[x, -0.3, z], [x, POST_TOP, z]], |t| 0.14 - 0.05 * t, 14, wood);
        m.revolve([x, 0.0, z], UP, &[(0.0, 0.0), (0.0, 0.32), (0.12, 0.30), (0.14, 0.13)], 18, MaterialId::Concrete.of(seed));
        m.rod([x, 0.9, z + 0.13], [x, POST_TOP - 0.8, z + 0.10], 0.016, 8, MaterialId::Galvanized.of(seed));
        m.junction_box([x, 1.35, z + 0.18], [0.0, 0.0, 1.0], [0.22, 0.32, 0.12], MaterialId::PaintedSteel.of(seed));
        for i in 0..17 {
            let y = 2.2 + 0.42 * f64::from(i);
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            m.rod([x + s * 0.08, y, z], [x + s * 0.24, y, z], 0.010, 6, MaterialId::RustySteel.of(seed));
        }
        // Loudspeakers for the warning before a test.
        for aim in [[-0.6, -0.12, 1.0], [0.8, -0.12, 0.6]] {
            let d = unit(aim);
            m.revolve(
                step([x, 6.7, z], d, 0.10),
                d,
                &[(0.0, 0.0), (0.0, 0.07), (0.12, 0.07), (0.16, 0.03), (0.30, 0.06), (0.44, 0.14), (0.52, 0.24), (0.52, 0.23), (0.42, 0.11)],
                22,
                MaterialId::PaintedSteel.of(seed + 2),
            );
        }
        let arm = mix([x, POST_TOP - 0.45, z], [0.0, POST_TOP - 0.45, 0.0], 0.42 / 12.5);
        m.rod([x, POST_TOP - 0.45, z], arm, 0.03, 10, MaterialId::Galvanized.of(seed));
    }
}

/// Height of the poles that carry floodlights.
pub const POST_TOP: f64 = 10.0;
/// Where the two of them stand, x and z.
pub const LAMP_POSTS: [[f64; 2]; 2] = [[-13.8, -1.4], [11.8, -9.6]];
