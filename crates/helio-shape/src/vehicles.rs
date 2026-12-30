//! Trucks and trailers of about 1950, parked well away from the stand.

use alloc::vec::Vec;
use helio_math::PI;

use crate::desert::ground_height;
use crate::mesh::{MaterialId, Mesh, Skin};
use crate::parts::vessel;
use crate::sweep::{Section, turn};
use crate::vec::{Place, UP, V3};

/// Parked well behind everything, m of tolerance.
const FAR: f64 = 0.006;

pub fn vehicles(m: &mut Mesh) {
    let park = |x: f64, z: f64, angle: f64| Place::turned([x, ground_height(x, z), z], angle);
    let mut truck = Mesh::with_tolerance(FAR);
    cab(&mut truck, MaterialId::OlivePaint.of(1));
    flatbed(&mut truck);
    m.stamp(&truck, &park(-27.0, -24.0, 1.1), 900);
    let mut tanker = Mesh::with_tolerance(FAR);
    cab(&mut tanker, MaterialId::PaintedSteel.of(5));
    tank_trailer(&mut tanker);
    m.stamp(&tanker, &park(27.0, -30.0, -1.9), 920);
    let mut van = Mesh::with_tolerance(FAR);
    instrument_van(&mut van);
    m.stamp(&van, &park(-33.0, -13.5, 1.35), 940);
    let mut pickup = Mesh::with_tolerance(FAR);
    cab(&mut pickup, MaterialId::RustySteel.of(9));
    pickup_bed(&mut pickup);
    m.stamp(&pickup, &park(-87.0, 121.0, 0.9), 960);
}

fn wheel(m: &mut Mesh, at: V3, radius: f64, width: f64) {
    let axis = [1.0, 0.0, 0.0];
    let from = [at[0] - 0.5 * width, at[1], at[2]];
    let (r, w) = (radius, width);
    m.revolve(
        from,
        axis,
        &[(0.0, r * 0.55), (0.0, r * 0.88), (0.12 * w, r * 0.97), (0.3 * w, r), (0.7 * w, r), (0.88 * w, r * 0.97), (w, r * 0.88), (w, r * 0.55)],
        28,
        MaterialId::Rubber.of(20),
    );
    m.revolve(
        from,
        axis,
        &[(0.02, r * 0.2), (0.02, r * 0.56), (w - 0.02, r * 0.56), (w - 0.02, r * 0.2), (w + 0.03, r * 0.18), (w + 0.03, 0.0)],
        20,
        MaterialId::OlivePaint.of(21),
    );
    m.revolve(from, axis, &[(-0.03, 0.0), (-0.03, r * 0.18), (0.02, r * 0.2)], 16, MaterialId::OlivePaint.of(22));
}

/// Nose toward +z, front axle at z = 0.
fn cab(m: &mut Mesh, paint: Skin) {
    for x in [-0.82, 0.82] {
        wheel(m, [x, 0.44, 0.0], 0.44, 0.24);
        // A round fender over each wheel.
        m.sheet(14, 8, paint, |u, v| {
            let (a, b) = (3.3 - 3.5 * u, PI * v);
            let r = 0.60 + 0.10 * helio_math::sin(b);
            [x - 0.20 * helio_math::cos(b), 0.46 + r * helio_math::max(helio_math::sin(a), -0.2), 0.05 - r * helio_math::cos(a)]
        });
    }
    // Hood: a rounded box that narrows forward, and a grille.
    m.sheet(16, 10, paint, |u, v| {
        let a = PI * (1.0 - u);
        let round = |t: f64| t.signum() * helio_math::pow(t.abs(), 0.6);
        let w = 0.62 - 0.16 * v;
        [w * round(helio_math::cos(a)), 0.75 + (0.72 - 0.10 * v) * round(helio_math::max(helio_math::sin(a), 0.0)), -0.55 + 1.15 * v]
    });
    for i in 0..9 {
        let y = 0.72 + 0.075 * f64::from(i);
        m.cuboid([-0.42, y, 0.58], [0.42, y + 0.03, 0.63], MaterialId::Galvanized.of(23));
    }
    m.cuboid([-0.46, 0.68, 0.50], [0.46, 1.42, 0.60], MaterialId::Rubber.of(24));
    m.cuboid([-1.0, 0.48, 0.74], [1.0, 0.66, 0.80], paint);
    for x in [-0.62, 0.62] {
        m.revolve([x, 1.0, 0.42], [0.0, 0.0, 1.0], &[(0.0, 0.0), (0.02, 0.07), (0.12, 0.11), (0.16, 0.115)], 18, paint);
        m.revolve([x, 1.0, 0.575], [0.0, 0.0, 1.0], &[(0.0, 0.11), (0.03, 0.0)], 18, MaterialId::DarkGlass.of(25));
    }
    // Cabin: lower body, posts, roof, glass.
    m.cuboid([-0.86, 0.62, -1.75], [0.86, 1.38, -0.50], paint);
    m.cuboid([-0.80, 1.38, -1.70], [0.80, 1.86, -0.68], MaterialId::DarkGlass.of(26));
    for (x, z) in [(-0.82, -0.66), (0.82, -0.66), (-0.82, -1.70), (0.82, -1.70), (0.0, -0.66)] {
        m.cuboid([x - 0.035, 1.38, z - 0.035], [x + 0.035, 1.88, z + 0.035], paint);
    }
    m.sheet(12, 12, paint, |u, v| {
        let (a, b) = (2.0 * u - 1.0, 2.0 * v - 1.0);
        [0.90 * a, 1.86 + 0.13 * (1.0 - a * a * a * a) * (1.0 - b * b * b * b), -1.16 - 0.66 * b]
    });
    m.cuboid([-0.98, 0.50, -1.70], [0.98, 0.56, -0.55], MaterialId::Rubber.of(27));
}

fn flatbed(m: &mut Mesh) {
    let paint = MaterialId::OlivePaint.of(30);
    for x in [-0.4, 0.4] {
        m.beam([x, 0.62, -6.2], [x, 0.62, -1.7], Section::Channel(0.2, 0.07), UP, MaterialId::RustySteel.of(31));
    }
    for z in [-4.4, -5.4] {
        for x in [-0.86, 0.86] {
            wheel(m, [x, 0.44, z], 0.44, 0.40);
        }
    }
    for i in 0..16 {
        let x = -1.12 + 0.14 * f64::from(i);
        m.cuboid([x + 0.004, 0.96, -6.3], [x + 0.136, 1.0, -1.95], MaterialId::Wood.of(32 + i));
    }
    m.cuboid([-1.16, 0.84, -6.32], [1.16, 0.96, -1.93], paint);
    for i in 0..7 {
        let z = -6.2 + 0.7 * f64::from(i);
        for x in [-1.14, 1.10] {
            m.cuboid([x, 1.0, z], [x + 0.04, 1.75, z + 0.08], MaterialId::Wood.of(50));
        }
    }
    for y in [1.25, 1.6] {
        for x in [-1.15, 1.12] {
            m.cuboid([x, y, -6.2], [x + 0.03, y + 0.12, -2.0], MaterialId::Wood.of(51));
        }
    }
    for i in 0..4 {
        m.gas_bottle([-0.6 + 0.35 * f64::from(i), 1.0, -2.5], UP, 0.13, 1.4, MaterialId::PaintedSteel.of(52));
    }
}

fn pickup_bed(m: &mut Mesh) {
    let paint = MaterialId::RustySteel.of(33);
    m.cuboid([-0.92, 0.62, -3.9], [0.92, 0.72, -1.76], paint);
    for x in [-0.92, 0.86] {
        m.cuboid([x, 0.72, -3.9], [x + 0.06, 1.18, -1.76], paint);
        wheel(m, [if x < 0.0 { -0.86 } else { 0.86 }, 0.44, -3.0], 0.44, 0.24);
    }
    m.cuboid([-0.86, 0.72, -3.9], [0.86, 1.18, -3.84], paint);
    m.revolve([0.3, 0.72, -2.6], UP, &[(0.0, 0.0), (0.0, 0.28), (0.85, 0.28), (0.85, 0.0)], 20, MaterialId::OlivePaint.of(34));
}

fn tank_trailer(m: &mut Mesh) {
    let shell = MaterialId::WhitePaint.of(60);
    m.revolve([0.0, 1.85, -2.6], [0.0, 0.0, -1.0], &vessel(5.4, 0.98, 0.35, 8), 36, shell);
    for z in [-3.2, -5.2, -7.4] {
        m.ring([0.0, 1.85, z], [0.0, 0.0, 1.0], 0.985, 0.02, 36, 6, shell);
        m.cuboid([-0.8, 0.8, z - 0.08], [0.8, 1.15, z + 0.08], MaterialId::RustySteel.of(61));
    }
    for z in [-6.6, -7.7] {
        for x in [-0.88, 0.88] {
            wheel(m, [x, 0.46, z], 0.46, 0.42);
        }
    }
    m.beam([0.0, 0.75, -8.2], [0.0, 0.75, -1.6], Section::Wide(0.24, 0.9), UP, MaterialId::RustySteel.of(62));
    m.cuboid([-0.6, 0.7, -8.5], [0.6, 1.6, -8.1], shell);
    m.revolve([0.0, 2.78, -5.0], UP, &[(0.0, 0.3), (0.16, 0.3), (0.16, 0.34), (0.2, 0.34), (0.2, 0.0)], 20, shell);
    let side = Place::facing([1.0, 1.95, -5.2], [1.0, 0.0, 0.0], UP);
    m.stencil(&side, "LIQUID OXYGEN", 0.26, MaterialId::RedPaint.of(63));
}

/// A windowed trailer where the recorders run. Its lights are on.
fn instrument_van(m: &mut Mesh) {
    let paint = MaterialId::Galvanized.of(70);
    let section = |a: f64| {
        let round = |t: f64| t.signum() * helio_math::pow(t.abs(), 0.35);
        [1.15 * round(helio_math::cos(a)), 1.85 + 1.15 * round(helio_math::sin(a))]
    };
    m.sheet(40, 24, paint, |u, v| {
        let [x, y] = section(turn(1.0 - u));
        [x, y, -3.4 + 6.8 * v]
    });
    for (z, s) in [(-3.4, -1.0), (3.4, 1.0)] {
        let mut ring: Vec<V3> = (0..24)
            .map(|i| {
                let [x, y] = section(f64::from(i) / 24.0 * 2.0 * PI);
                [x, y, z]
            })
            .collect();
        if s < 0.0 {
            ring.reverse();
        }
        m.face(&ring, paint);
    }
    for i in 0..4 {
        let z = -2.6 + 1.45 * f64::from(i);
        for s in [-1.0, 1.0] {
            m.cuboid(
                [s * 1.155 - 0.02, 1.95, z],
                [s * 1.155 + 0.02, 2.45, z + 0.8],
                if i == 2 { MaterialId::DarkGlass.of(71) } else { MaterialId::Window.of(72) },
            );
            m.cuboid([s * 1.165 - 0.02, 1.90, z - 0.05], [s * 1.165 + 0.02, 1.95, z + 0.85], paint);
        }
    }
    for x in [-0.9, 0.9] {
        wheel(m, [x, 0.38, -0.6], 0.38, 0.22);
        wheel(m, [x, 0.38, 0.4], 0.38, 0.22);
    }
    m.beam([0.0, 0.62, 3.3], [0.0, 0.5, 4.6], Section::Wide(0.12, 0.10), UP, MaterialId::RustySteel.of(73));
    m.cuboid([-0.5, 2.98, -1.5], [0.4, 3.25, -0.6], paint);
}
