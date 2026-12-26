//! Triangle meshes and the few primitives everything is built from.

/// What a surface is made of. The renderer's material library is indexed by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialId {
    Concrete = 0,
    Ground = 1,
    PaintedSteel = 2,
    BareSteel = 3,
    RustySteel = 4,
    NickelAlloy = 5,
    FrostedAluminum = 6,
    Copper = 7,
    Rubber = 8,
    LampGlass = 9,
    Grating = 10,
    SafetyPaint = 11,
    Stencil = 12,
}

/// `uv` is in meters along the surface, so materials tile at true scale.
/// `seed` differs per part, so no two parts carry the same stains.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub material: u32,
    pub seed: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3, s: f64) -> V3 {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length(a: V3) -> f64 {
    helio_math::sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])
}
fn unit(a: V3) -> V3 {
    let l = length(a);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn f32s(a: V3) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

/// Two unit vectors at right angles to `axis` and to each other.
fn frame(axis: V3) -> (V3, V3) {
    let up = if axis[1] * axis[1] > 0.81 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let side = unit(cross(up, axis));
    (side, cross(axis, side))
}

impl Mesh {
    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }

    /// A flat four-sided face, corners counterclockwise seen from outside.
    pub fn quad(&mut self, c: [V3; 4], material: MaterialId, seed: u32) {
        let normal = unit(cross(sub(c[1], c[0]), sub(c[3], c[0])));
        let (w, h) = (length(sub(c[1], c[0])), length(sub(c[3], c[0])));
        let base = self.vertices.len() as u32;
        for (corner, uv) in c.iter().zip([[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]) {
            self.vertices.push(Vertex {
                position: f32s(*corner),
                normal: f32s(normal),
                uv: [uv[0] as f32, uv[1] as f32],
                material: material as u32,
                seed,
            });
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + base));
    }

    /// An axis-aligned box.
    pub fn cuboid(&mut self, lo: V3, hi: V3, material: MaterialId, seed: u32) {
        let p = |x: usize, y: usize, z: usize| [[lo[0], hi[0]][x], [lo[1], hi[1]][y], [lo[2], hi[2]][z]];
        self.quad([p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1)], material, seed);
        self.quad([p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)], material, seed);
        self.quad([p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0)], material, seed);
        self.quad([p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)], material, seed);
        self.quad([p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)], material, seed);
        self.quad([p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0)], material, seed);
    }

    /// A round bar from `a` to `b` with flat ends.
    pub fn rod(&mut self, a: V3, b: V3, radius: f64, sides: u32, material: MaterialId, seed: u32) {
        let len = length(sub(b, a));
        self.revolve(a, unit(sub(b, a)), &[(0.0, 0.0), (0.0, radius), (len, radius), (len, 0.0)], sides, material, seed);
    }

    /// Sweeps a profile of (distance along the axis, radius) points around an axis.
    /// Each segment of the profile is smooth around the axis and creased along it.
    /// Going from the start of the axis outward and forward gives outward normals.
    pub fn revolve(&mut self, origin: V3, axis: V3, profile: &[(f64, f64)], sides: u32, material: MaterialId, seed: u32) {
        let (side, up) = frame(axis);
        let mut along = 0.0;
        for pair in profile.windows(2) {
            let ((x0, r0), (x1, r1)) = (pair[0], pair[1]);
            let (dx, dr) = (x1 - x0, r1 - r0);
            let slant = helio_math::sqrt(dx * dx + dr * dr);
            if slant < 1e-9 {
                continue;
            }
            let (n_radial, n_axial) = (dx / slant, -dr / slant);
            let base = self.vertices.len() as u32;
            for i in 0..=sides {
                let t = f64::from(i) / f64::from(sides) * 2.0 * helio_math::PI;
                let (s, c) = (helio_math::sin(t), helio_math::cos(t));
                let radial = add([side[0] * c, side[1] * c, side[2] * c], up, s);
                let normal = add([radial[0] * n_radial, radial[1] * n_radial, radial[2] * n_radial], axis, n_axial);
                for (x, r, v) in [(x0, r0, along), (x1, r1, along + slant)] {
                    self.vertices.push(Vertex {
                        position: f32s(add(add(origin, axis, x), radial, r)),
                        normal: f32s(normal),
                        uv: [(t * r0.max(r1)) as f32, v as f32],
                        material: material as u32,
                        seed,
                    });
                }
            }
            for i in 0..sides {
                let k = base + i * 2;
                self.indices.extend([k, k + 2, k + 3, k, k + 3, k + 1]);
            }
            along += slant;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six times the signed volume. Positive when faces point outward.
    fn signed_volume(m: &Mesh) -> f64 {
        let p = |i: u32| m.vertices[i as usize].position.map(f64::from);
        m.indices.chunks(3).map(|t| {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            let n = cross(b, c);
            a[0] * n[0] + a[1] * n[1] + a[2] * n[2]
        }).sum::<f64>() / 6.0
    }

    #[test]
    fn faces_point_outward() {
        let mut m = Mesh::default();
        m.cuboid([1.0, 2.0, 3.0], [2.0, 4.0, 6.0], MaterialId::Concrete, 0);
        assert!((signed_volume(&m) - 6.0).abs() < 1e-5);
        for (a, b) in [([0.0; 3], [0.0, 2.0, 0.0]), ([1.0, 0.0, 0.0], [3.0, 0.0, 0.0]), ([0.0; 3], [0.0, 0.0, -2.0])] {
            let mut m = Mesh::default();
            m.rod(a, b, 0.5, 256, MaterialId::BareSteel, 0);
            assert!((signed_volume(&m) - 0.5 * helio_math::PI).abs() < 1e-3, "{}", signed_volume(&m));
        }
    }

    #[test]
    fn normals_agree_with_winding() {
        let mut m = Mesh::default();
        m.rod([0.0; 3], [1.0, 1.0, 0.0], 0.5, 16, MaterialId::BareSteel, 0);
        for t in m.indices.chunks(3) {
            let v = t.iter().map(|&i| m.vertices[i as usize]).collect::<Vec<_>>();
            let p = |k: usize| v[k].position.map(f64::from);
            let n = cross(sub(p(1), p(0)), sub(p(2), p(0)));
            if length(n) > 1e-9 {
                let m = v[0].normal.map(f64::from);
                assert!(n[0] * m[0] + n[1] * m[1] + n[2] * m[2] > 0.0);
            }
        }
    }
}
