//! Work lamps: their beams for the renderer, and the fixtures that hold them.

use helio_math::{PI, cos, sin};

use crate::mesh::{MaterialId, Mesh, Skin};
use crate::parts::dome;
use crate::vec::{Place, UP, V3, step, sub, unit};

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
    /// A round floodlight whose glass is at `at`, shining toward `target`, tilting in a yoke.
    pub fn floodlight(&mut self, at: V3, target: V3, radius: f64, seed: u32) {
        let front = unit(sub(target, at));
        let place = Place::facing(at, front, UP);
        let r = radius;
        let shell = MaterialId::PaintedSteel.of(seed);
        self.revolve(step(at, front, -1.5 * r), front, &[(0.0, 0.0), (0.0, r * 0.3), (0.35 * r, r * 0.36), (0.45 * r, r * 0.62), (0.9 * r, r * 0.92), (1.45 * r, r), (1.45 * r, r * 1.1), (1.6 * r, r * 1.1), (1.6 * r, r * 0.98), (1.47 * r, r * 0.96)], 28, shell);
        // The glass: uv.y runs from 0 at the rim to the radius at the filament.
        self.revolve(step(at, front, -0.03 * r), front, &[(0.0, r * 0.97), (0.02 * r, 0.0)], 24, MaterialId::LampGlass.of(seed));
        let steel = MaterialId::BareSteel.of(seed);
        for i in 0..4 {
            let x = (f64::from(i) - 1.5) * r * 0.45;
            self.rod(place.point([x, -r * 0.95, 0.07 * r]), place.point([x, r * 0.95, 0.07 * r]), 0.0035, 5, steel);
        }
        let yoke: Vec<V3> = (0..=10).map(|i| {
            let a = PI * f64::from(i) / 10.0;
            place.point([1.22 * r * cos(a), -1.3 * r * sin(a), -0.6 * r])
        }).collect();
        self.tube(&yoke, r * 0.06, 6, shell);
        for s in [-1.0, 1.0] {
            self.rod(place.point([s * r * 0.85, 0.0, -0.6 * r]), place.point([s * r * 1.32, 0.0, -0.6 * r]), r * 0.09, 8, steel);
        }
        for i in 0..5 {
            let y = (f64::from(i) - 2.0) * r * 0.13;
            self.block(&Place { at: place.point([0.0, y, -1.45 * r]), ..place }, [r * 0.42, r * 0.02, r * 0.2], shell);
        }
    }

    /// An enameled dish with a bare bulb under it. The bulb is at `at`.
    pub fn dish_lamp(&mut self, at: V3, down: V3, radius: f64, seed: u32) {
        let axis = unit(down);
        let r = radius;
        let bulb = 0.034;
        self.revolve(step(at, axis, -0.62 * r), axis, &[(-0.3 * r, 0.0), (-0.3 * r, 0.16 * r), (0.0, 0.2 * r), (0.1 * r, 0.5 * r), (0.45 * r, 0.96 * r), (0.55 * r, r)], 28, MaterialId::OlivePaint.of(seed));
        self.revolve(step(at, axis, -0.62 * r), axis, &[(0.55 * r, r), (0.44 * r, 0.93 * r), (0.12 * r, 0.48 * r), (0.04 * r, 0.0)], 28, MaterialId::WhitePaint.of(seed));
        let mut p = vec![(-0.5 * r, 0.012), (-0.2 * r, 0.014)];
        p.extend(dome(0.0, bulb, bulb, 6));
        self.revolve(step(at, axis, -0.4 * bulb), axis, &p, 14, MaterialId::LampGlass.of(seed));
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
