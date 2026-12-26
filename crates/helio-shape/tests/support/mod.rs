//! The scene and a little geometry for the tests.

use std::sync::OnceLock;

use helio_shape::{EngineShape, LampSpec, Mesh, StandLayout, build_scene};

pub type V3 = [f64; 3];

pub const ENGINE: EngineShape = EngineShape { throat_radius: 0.120, exit_radius: 0.240, chamber_radius: 0.21, chamber_length: 0.45, nozzle_length: 0.46 };

fn site() -> &'static (Mesh, Vec<LampSpec>) {
    static SITE: OnceLock<(Mesh, Vec<LampSpec>)> = OnceLock::new();
    SITE.get_or_init(|| build_scene(&StandLayout::default(), &ENGINE))
}

pub fn scene() -> &'static Mesh {
    &site().0
}

#[allow(dead_code, reason = "each test file uses only some of these")]
pub fn lamps() -> &'static [LampSpec] {
    &site().1
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn triangles(m: &Mesh) -> impl Iterator<Item = [V3; 3]> + '_ {
    m.indices.chunks(3).map(|t| [0, 1, 2].map(|k| m.vertices[t[k] as usize].position.map(f64::from)))
}

/// How far along `from` to `to` (0 to 1) the ray meets the triangle.
pub fn hit(from: V3, to: V3, t: &[V3; 3]) -> Option<f64> {
    let d = sub(to, from);
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = sub(from, t[0]);
    let u = dot(s, p) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let k = dot(e2, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..1.0).contains(&k)).then_some(k)
}
