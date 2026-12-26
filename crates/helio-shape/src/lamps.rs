//! Work lamps: their beams for the renderer, and the fixtures that hold them.

use alloc::vec;
use helio_math::{PI, cos, sin};

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::parts::dome;
use crate::vec::{Place, UP, V3, step, unit};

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

impl Mesh {
    /// A 150 W bulb in an enamel shade, open along `axis`. The middle of the bulb is at `at`.
    /// A deeper shade throws a narrower beam.
    pub fn shaded_bulb(&mut self, at: V3, axis: V3, radius: f64, depth: f64, seed: u32) {
        let axis = unit(axis);
        let r = radius;
        let bulb = 0.040;
        let back = step(at, axis, -0.62 * depth);
        let outside =
            [(-0.30 * r, 0.0), (-0.30 * r, 0.16 * r), (0.0, 0.2 * r), (0.12 * depth, 0.55 * r), (0.5 * depth, 0.93 * r), (depth, r), (depth + 0.012, r * 1.03)];
        self.revolve(back, axis, &outside, 28, MaterialId::OlivePaint.of(seed));
        let inside = [(depth + 0.012, r * 1.03), (depth, 0.985 * r), (0.5 * depth, 0.905 * r), (0.14 * depth, 0.52 * r), (0.05 * depth, 0.0)];
        self.revolve(back, axis, &inside, 28, MaterialId::LitEnamel.of(seed));
        let mut p = vec![(-0.55 * depth, 0.013), (-0.045, 0.016), (-0.022, 0.034)];
        p.extend(dome(0.0, bulb, bulb, 6));
        self.revolve(at, axis, &p, 14, MaterialId::LampGlass.of(seed));
    }

    /// A stirrup that lets a shade tilt, from a stud at `at` + `up`.
    pub fn stirrup(&mut self, at: V3, axis: V3, up: V3, radius: f64, skin: Skin) {
        let across = unit(crate::vec::cross(axis, UP));
        let side = |s: f64, y: f64| step(step(at, across, s * radius), up, y);
        self.tube(&[side(-1.08, 0.0), side(-1.08, 0.6), side(-0.6, 1.0), side(0.6, 1.0), side(1.08, 0.6), side(1.08, 0.0)], 0.009, 6, skin);
        for s in [-1.0, 1.0] {
            self.rod(side(s * 0.90, 0.0), side(s * 1.14, 0.0), 0.016, 8, skin);
        }
    }

    /// A small lamp in a wire guard: a stud base, a glowing dome.
    pub fn marker_light(&mut self, at: V3, axis: V3, radius: f64, glow: Skin) {
        let axis = unit(axis);
        let base = MaterialId::Galvanized.of(glow.seed);
        self.revolve(at, axis, &[(0.0, 0.0), (0.0, radius * 1.4), (radius * 0.6, radius * 1.4), (radius * 0.6, radius)], 14, base);
        let mut p = vec![(radius * 0.6, radius)];
        p.extend(dome(radius * 1.6, radius, radius, 5));
        self.revolve(at, axis, &p, 14, glow);
        let place = Place::along(at, axis);
        for i in 0..4 {
            let a = f64::from(i) * 0.5 * PI + 0.4;
            let q = |r: f64, y: f64| place.point([r * cos(a) * radius, y * radius, r * sin(a) * radius]);
            self.tube(&[q(1.35, 0.5), q(1.35, 1.8), q(0.9, 2.6), q(0.1, 2.95)], radius * 0.07, 5, base);
        }
        self.ring(step(at, axis, 1.5 * radius), axis, 1.35 * radius, radius * 0.07, 16, 5, base);
    }
}
