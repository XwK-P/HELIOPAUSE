//! Triangle meshes and the few primitives everything is built from.

use alloc::vec;
use alloc::vec::Vec;
use helio_math::{PI, cos, floor, max, sin, sqrt};

use crate::vec::{Place, V3, add, cross, dot, length, scale, sides_of, step, sub, unit};

/// What a surface is made of. The renderer's material library is indexed by this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MaterialId {
    /// Cast walls and footings, with the lines of their formwork.
    Concrete = 0,
    /// Open desert, gravel around the apron, and the dirt road.
    Ground = 1,
    PaintedSteel = 2,
    BareSteel = 3,
    RustySteel = 4,
    /// Tinted by heat within about 0.4 m of `uv.y` = 0, which is the exit lip of a nozzle.
    NickelAlloy = 5,
    FrostedAluminum = 6,
    Copper = 7,
    Rubber = 8,
    LampGlass = 9,
    Grating = 10,
    SafetyPaint = 11,
    Stencil = 12,
    /// The slab around the stand: joints, cracks, puddles. Reads the world position.
    Apron = 13,
    WhitePaint = 14,
    RedPaint = 15,
    OlivePaint = 16,
    /// Steel that the exhaust washes over.
    ScorchedSteel = 17,
    Galvanized = 18,
    RedMarker = 19,
    AmberMarker = 20,
    /// A lit room behind dusty glass.
    Window = 21,
    DarkGlass = 22,
    Rock = 23,
    Foliage = 24,
    Wood = 25,
    /// Hills several kilometers away.
    Hill = 26,
    GaugeFace = 27,
    /// Red lead primer, on steel that never got its top coat.
    Primer = 28,
    /// Red paint that the sun has bleached and rust has eaten into.
    FadedRed = 29,
    /// The inside of a lamp's shade while its bulb burns.
    LitEnamel = 30,
    /// Throws back all light alike. Stands in no scene, only in checks that measure light.
    WhiteCard = 31,
}

impl MaterialId {
    pub fn of(self, seed: u32) -> Skin {
        Skin { material: self, seed }
    }
}

/// A material and the number that sets this part's own stains and scratches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub material: MaterialId,
    pub seed: u32,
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
    /// Radius of the wire this belongs to, m, so that the renderer can keep a far wire whole. 0 for everything else.
    pub wire: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// How many of the leading `indices` are worth drawing in a reflection: large parts near the
    /// stand. Set by `put_reflected_first`.
    pub reflected: u32,
    /// How far a flat facet may lie from the round shape it stands for, m.
    pub(crate) tolerance: f64,
}

impl Default for Mesh {
    fn default() -> Mesh {
        Mesh::with_tolerance(0.003)
    }
}

/// Neighboring faces that meet at less than about 35 degrees are shaded as one curve.
const CREASE: f64 = 0.82;

impl Mesh {
    /// An empty mesh whose round parts stay within `tolerance` meters of their true shape.
    pub fn with_tolerance(tolerance: f64) -> Mesh {
        Mesh { vertices: vec![], indices: vec![], reflected: 0, tolerance }
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    /// Whether a detail of this size, m, can be told apart at all.
    pub(crate) fn resolves(&self, size: f64) -> bool {
        size > 7.0 * self.tolerance
    }

    /// Sides enough for a round part of this radius, and no more than `asked`.
    pub(crate) fn sides(&self, radius: f64, asked: u32) -> u32 {
        let c = max(1.0 - self.tolerance / radius, 0.0);
        let half_side = helio_math::atan2(sqrt(1.0 - c * c), c);
        (-floor(-PI / half_side) as u32).clamp(3, asked.max(3))
    }

    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }

    /// Copies a part that was built around its own origin. `seed` is added to the part's seeds.
    pub fn stamp(&mut self, part: &Mesh, place: &Place, seed: u32) {
        let base = self.vertices.len() as u32;
        self.vertices.extend(part.vertices.iter().map(|v| Vertex {
            position: f32s(place.point(v.position.map(f64::from))),
            normal: f32s(unit(place.direction(v.normal.map(f64::from)))),
            seed: v.seed.wrapping_add(seed),
            ..*v
        }));
        self.indices.extend(part.indices.iter().map(|i| i + base));
    }

    pub fn vertex(&mut self, position: V3, normal: V3, uv: [f64; 2], skin: Skin) -> u32 {
        self.vertices.push(Vertex {
            position: f32s(position),
            normal: f32s(unit(normal)),
            uv: [uv[0] as f32, uv[1] as f32],
            material: skin.material as u32,
            seed: skin.seed,
            wire: 0.0,
        });
        self.vertices.len() as u32 - 1
    }

    /// A flat convex face, corners counterclockwise seen from outside.
    pub fn face(&mut self, corners: &[V3], skin: Skin) {
        let origin = corners[0];
        let normal = corners.windows(2).skip(1).map(|w| cross(sub(w[0], origin), sub(w[1], origin))).fold([0.0; 3], add);
        let u = unit(sub(corners[1], origin));
        let v = cross(unit(normal), u);
        let base = self.vertices.len() as u32;
        for c in corners {
            let d = sub(*c, origin);
            self.vertex(*c, normal, [dot(d, u), dot(d, v)], skin);
        }
        for i in 1..corners.len() as u32 - 1 {
            self.indices.extend([base, base + i, base + i + 1]);
        }
    }

    /// An axis-aligned box.
    pub fn cuboid(&mut self, lo: V3, hi: V3, skin: Skin) {
        let half = scale(sub(hi, lo), 0.5);
        self.block(&Place::new(add(lo, half)), half, skin);
    }

    /// A box around `place`, reaching `half` its size along each of the place's axes.
    pub fn block(&mut self, place: &Place, half: V3, skin: Skin) {
        let p = |x: f64, y: f64, z: f64| place.point([x * half[0], y * half[1], z * half[2]]);
        self.face(&[p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], skin);
        self.face(&[p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)], skin);
        self.face(&[p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)], skin);
        self.face(&[p(-1., -1., -1.), p(1., -1., -1.), p(1., -1., 1.), p(-1., -1., 1.)], skin);
        self.face(&[p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)], skin);
        self.face(&[p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)], skin);
    }

    /// A flat plate with a convex outline in the place's x and y, `thickness` deep along its z.
    pub fn plate(&mut self, place: &Place, outline: &[[f64; 2]], thickness: f64, skin: Skin) {
        let h = thickness * 0.5;
        let front: Vec<V3> = outline.iter().map(|p| place.point([p[0], p[1], h])).collect();
        let back: Vec<V3> = outline.iter().map(|p| place.point([p[0], p[1], -h])).collect();
        self.face(&front, skin);
        self.face(&back.iter().rev().copied().collect::<Vec<_>>(), skin);
        for i in 0..outline.len() {
            let j = (i + 1) % outline.len();
            self.face(&[back[i], back[j], front[j], front[i]], skin);
        }
    }

    /// A straight round bar from `a` to `b` with flat ends.
    pub fn rod(&mut self, a: V3, b: V3, radius: f64, sides: u32, skin: Skin) {
        let len = length(sub(b, a));
        let bar = [(0.0, 0.0), (0.0, radius), (len, radius), (len, 0.0)];
        // Nobody sees the ends of a wire.
        let bar = if self.resolves(2.0 * radius) { &bar[..] } else { &bar[1..3] };
        self.revolve(a, unit(sub(b, a)), bar, sides, skin);
    }

    /// Sweeps a profile of (distance along the axis, radius) points around an axis.
    /// Going from the start of the axis outward and forward gives outward normals.
    pub fn revolve(&mut self, origin: V3, axis: V3, profile: &[(f64, f64)], sides: u32, skin: Skin) {
        let axis = unit(axis);
        let sides = self.sides(profile.iter().map(|p| p.1).fold(1e-6, max), sides);
        let (side, up) = sides_of(axis);
        let around: Vec<(V3, f64)> = (0..=sides)
            .map(|i| {
                let t = f64::from(i % sides) / f64::from(sides) * 2.0 * PI;
                (add(scale(side, cos(t)), scale(up, sin(t))), f64::from(i) / f64::from(sides) * 2.0 * PI)
            })
            .collect();
        let normals = profile_normals(profile);
        let mut along = 0.0;
        for (pair, n) in profile.windows(2).zip(&normals) {
            let ((x0, r0), (x1, r1)) = (pair[0], pair[1]);
            let slant = sqrt((x1 - x0) * (x1 - x0) + (r1 - r0) * (r1 - r0));
            if slant < 1e-9 {
                continue;
            }
            let base = self.vertices.len() as u32;
            for (radial, t) in &around {
                for (x, r, v, n) in [(x0, r0, along, n[0]), (x1, r1, along + slant, n[1])] {
                    let normal = add(scale(*radial, n.0), scale(axis, n.1));
                    self.vertex(step(step(origin, axis, x), *radial, r), normal, [t * max(r0, r1), v], skin);
                }
            }
            for i in 0..sides {
                let k = base + i * 2;
                if r1 > 1e-9 {
                    self.indices.extend([k, k + 3, k + 1]);
                }
                if r0 > 1e-9 {
                    self.indices.extend([k, k + 2, k + 3]);
                }
            }
            along += slant;
        }
    }

    pub fn ball(&mut self, center: V3, radius: f64, sides: u32, skin: Skin) {
        let n = (self.sides(radius, sides) / 2).max(2);
        let profile: Vec<_> = (0..=n)
            .map(|i| {
                let a = f64::from(i) / f64::from(n) * PI;
                (-radius * cos(a), if i == 0 || i == n { 0.0 } else { radius * sin(a) })
            })
            .collect();
        self.revolve(center, [0.0, 1.0, 0.0], &profile, sides, skin);
    }

    /// A smooth sheet through `nu + 1` by `nv + 1` points. Its outside is where the u direction,
    /// the v direction and the normal follow the right hand rule.
    pub fn sheet(&mut self, nu: u32, nv: u32, skin: Skin, point: impl Fn(f64, f64) -> V3) {
        let (fu, fv) = (f64::from(nu), f64::from(nv));
        let grid: Vec<V3> = (0..=nv).flat_map(|j| (0..=nu).map(move |i| (i, j))).map(|(i, j)| point(f64::from(i) / fu, f64::from(j) / fv)).collect();
        let at = |i: u32, j: u32| grid[(j * (nu + 1) + i) as usize];
        let base = self.vertices.len() as u32;
        let mut row = vec![0.0; nu as usize + 1];
        for j in 0..=nv {
            let mut u = 0.0;
            for i in 0..=nu {
                if i > 0 {
                    u += length(sub(at(i, j), at(i - 1, j)));
                }
                if j > 0 {
                    row[i as usize] += length(sub(at(i, j), at(i, j - 1)));
                }
                // Sheets that close on themselves share the slope across the seam.
                let (left, right) = neighbors(i, nu, |k| at(k, j), at(0, j), at(nu, j));
                let (down, up) = neighbors(j, nv, |k| at(i, k), at(i, 0), at(i, nv));
                self.vertex(at(i, j), cross(sub(right, left), sub(up, down)), [u, row[i as usize]], skin);
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let k = base + j * (nu + 1) + i;
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                self.solid_triangle([a, b, c], [k, k + 1, k + nu + 2]);
                self.solid_triangle([a, c, d], [k, k + nu + 2, k + nu + 1]);
            }
        }
    }

    /// Keeps a triangle only if it has an area.
    fn solid_triangle(&mut self, p: [V3; 3], index: [u32; 3]) {
        if length(cross(sub(p[1], p[0]), sub(p[2], p[0]))) > 1e-9 {
            self.indices.extend(index);
        }
    }
}

fn neighbors(i: u32, n: u32, at: impl Fn(u32) -> V3, first: V3, last: V3) -> (V3, V3) {
    let closed = length(sub(first, last)) < 1e-9;
    let before = if i > 0 {
        at(i - 1)
    } else if closed {
        at(n - 1)
    } else {
        first
    };
    let after = if i < n {
        at(i + 1)
    } else if closed {
        at(1)
    } else {
        last
    };
    (before, after)
}

/// The (radial, axial) normals at both ends of every segment, shared where the profile bends gently.
fn profile_normals(profile: &[(f64, f64)]) -> Vec<[(f64, f64); 2]> {
    let flat: Vec<(f64, f64)> = profile
        .windows(2)
        .map(|w| {
            let (dx, dr) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let slant = max(sqrt(dx * dx + dr * dr), 1e-12);
            (dx / slant, -dr / slant)
        })
        .collect();
    let blend = |a: (f64, f64), b: Option<&(f64, f64)>| match b {
        Some(b) if a.0 * b.0 + a.1 * b.1 > CREASE => {
            let (x, y) = (a.0 + b.0, a.1 + b.1);
            let l = sqrt(x * x + y * y);
            (x / l, y / l)
        }
        _ => a,
    };
    (0..flat.len()).map(|i| [blend(flat[i], i.checked_sub(1).and_then(|k| flat.get(k))), blend(flat[i], flat.get(i + 1))]).collect()
}

fn f32s(a: V3) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six times the signed volume. Positive when faces point outward.
    fn signed_volume(m: &Mesh) -> f64 {
        let p = |i: u32| m.vertices[i as usize].position.map(f64::from);
        m.indices.chunks(3).map(|t| dot(p(t[0]), cross(p(t[1]), p(t[2])))).sum::<f64>() / 6.0
    }

    #[test]
    fn faces_point_outward() {
        let skin = MaterialId::Concrete.of(0);
        let mut m = Mesh::default();
        m.cuboid([1.0, 2.0, 3.0], [2.0, 4.0, 6.0], skin);
        assert!((signed_volume(&m) - 6.0).abs() < 1e-5);
        for (a, b) in [([0.0; 3], [0.0, 2.0, 0.0]), ([1.0, 0.0, 0.0], [3.0, 0.0, 0.0]), ([0.0; 3], [0.0, 0.0, -2.0])] {
            let mut m = Mesh::with_tolerance(1e-5);
            m.rod(a, b, 0.5, 256, skin);
            assert!((signed_volume(&m) - 0.5 * PI).abs() < 1e-3, "{}", signed_volume(&m));
        }
        let mut m = Mesh::with_tolerance(1e-5);
        m.ball([3.0, 1.0, 2.0], 1.0, 128, skin);
        assert!((signed_volume(&m) - 4.0 / 3.0 * PI).abs() < 0.01, "{}", signed_volume(&m));
        let mut m = Mesh::default();
        m.plate(&Place::facing([1.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]), &[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0]], 0.5, skin);
        assert!((signed_volume(&m) - 0.5).abs() < 1e-5, "{}", signed_volume(&m));
    }

    #[test]
    fn a_closed_sheet_faces_outward() {
        let mut m = Mesh::default();
        m.sheet(48, 24, MaterialId::Concrete.of(0), |u, v| {
            let (a, b) = (u * 2.0 * PI, v * 2.0 * PI);
            let r = 2.0 + 0.5 * cos(b);
            [r * cos(a), 0.5 * sin(b), -r * sin(a)]
        });
        let torus = 2.0 * PI * 2.0 * PI * 0.25;
        assert!((signed_volume(&m) - torus).abs() < 0.03 * torus, "{}", signed_volume(&m));
    }
}
