//! Pipes, cables and rolled steel sections: shapes swept along a line.

use helio_math::{PI, atan2, cos, max, min, sin, sqrt, tan};

use crate::mesh::{Mesh, Skin};
use crate::vec::{Place, V3, add, cross, dot, length, mix, scale, sides_of, step, sub, unit};

/// Cross sections of rolled structural steel, m: height along `up`, then width along `side`.
/// A negative size turns the open side of a channel or an angle the other way.
#[derive(Clone, Copy, Debug)]
pub enum Section {
    /// Wide flange beam.
    Wide(f64, f64),
    Channel(f64, f64),
    /// Equal or unequal angle, its corner on the line.
    Angle(f64, f64),
    /// A solid or closed rectangle.
    Tube(f64, f64),
}

impl Section {
    fn size(self) -> (f64, f64) {
        match self {
            Section::Wide(h, b) | Section::Channel(h, b) | Section::Angle(h, b) | Section::Tube(h, b) => (h, b),
        }
    }

    /// The outline as (side, up) points, counterclockwise, for positive sizes.
    fn right_way(self) -> Vec<[f64; 2]> {
        let (h, b) = self.size();
        let (h, b) = (h.abs(), b.abs());
        let (x, y) = (b / 2.0, h / 2.0);
        match self {
            Section::Wide(..) => {
                let (w, f) = (max(0.025 * h, 0.004), max(0.05 * h, 0.006));
                vec![[-x, -y], [x, -y], [x, f - y], [w, f - y], [w, y - f], [x, y - f], [x, y], [-x, y], [-x, y - f], [-w, y - f], [-w, f - y], [-x, f - y]]
            }
            Section::Channel(..) => {
                let (w, f) = (max(0.045 * h, 0.005), max(0.06 * h, 0.006));
                vec![[0.0, -y], [b, -y], [b, f - y], [w, f - y], [w, y - f], [b, y - f], [b, y], [0.0, y]]
            }
            Section::Angle(..) => {
                let t = max(0.1 * h, 0.005);
                vec![[0.0, 0.0], [b, 0.0], [b, t], [t, t], [t, h], [0.0, h]]
            }
            Section::Tube(..) => vec![[-x, -y], [x, -y], [x, y], [-x, y]],
        }
    }

    fn outline(self) -> Vec<[f64; 2]> {
        let (h, b) = self.size();
        let mut points: Vec<_> = self.right_way().into_iter().map(|[x, y]| [x * b.signum(), y * h.signum()]).collect();
        if h * b < 0.0 {
            points.reverse();
        }
        points
    }

    /// Convex pieces of the outline, as indices into it in the same order, for the end faces.
    fn pieces(self) -> &'static [[usize; 4]] {
        match self {
            Section::Wide(..) => &[[0, 1, 2, 11], [10, 3, 4, 9], [8, 5, 6, 7]],
            Section::Channel(..) => &[[0, 1, 2, 3], [0, 3, 4, 7], [7, 4, 5, 6]],
            Section::Angle(..) => &[[0, 1, 2, 3], [0, 3, 4, 5]],
            Section::Tube(..) => &[[0, 1, 2, 3]],
        }
    }
}

impl Mesh {
    /// A straight piece of `section` from `a` to `b`, its height along `up`.
    pub fn beam(&mut self, a: V3, b: V3, section: Section, up: V3, skin: Skin) {
        let axis = unit(sub(b, a));
        let up = if length(cross(up, axis)) < 1e-6 { sides_of(axis).1 } else { up };
        let side = unit(cross(up, axis));
        let up = cross(axis, side);
        let at = |o: V3, p: [f64; 2]| step(step(o, side, p[0]), up, p[1]);
        let outline = section.outline();
        for i in 0..outline.len() {
            let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
            self.face(&[at(a, p), at(a, q), at(b, q), at(b, p)], skin);
        }
        let last = outline.len() - 1;
        let (h, b_size) = section.size();
        for piece in section.pieces() {
            // A mirrored outline is listed backward, so its pieces are looked up from the end.
            let corner = |i: usize| outline[if h * b_size < 0.0 { last - piece[3 - i] } else { piece[i] }];
            let c = [0, 1, 2, 3].map(corner);
            self.face(&c.map(|p| at(b, p)), skin);
            self.face(&[c[3], c[2], c[1], c[0]].map(|p| at(a, p)), skin);
        }
    }

    /// A round tube through `path`, smooth along bends, closed at both ends.
    pub fn tube(&mut self, path: &[V3], radius: f64, sides: u32, skin: Skin) {
        self.taper(path, |_| radius, sides, skin);
    }

    /// Like `tube`, with a radius that depends on how far along the path (0 to 1) it is.
    pub fn taper(&mut self, path: &[V3], radius: impl Fn(f64) -> f64, sides: u32, skin: Skin) {
        let n = path.len();
        let mut side = sides_of(unit(sub(path[1], path[0]))).0;
        let mut along = 0.0;
        let base = self.vertices.len() as u32;
        for i in 0..n {
            let tangent = unit(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
            side = unit(step(side, tangent, -dot(side, tangent)));
            let up = cross(tangent, side);
            if i > 0 {
                along += length(sub(path[i], path[i - 1]));
            }
            let r = radius(i as f64 / (n - 1) as f64);
            for k in 0..=sides {
                let t = f64::from(k % sides) / f64::from(sides) * 2.0 * PI;
                let radial = add(scale(side, cos(t)), scale(up, sin(t)));
                self.vertex(step(path[i], radial, r), radial, [f64::from(k) / f64::from(sides) * 2.0 * PI * r, along], skin);
            }
        }
        let ring = sides + 1;
        for i in 0..n as u32 - 1 {
            for k in 0..sides {
                let a = base + i * ring + k;
                self.indices.extend([a, a + 1, a + ring + 1, a, a + ring + 1, a + ring]);
            }
        }
        for (end, inward) in [(0, 1), (n - 1, n - 2)] {
            self.cap(base + end as u32 * ring, sides, unit(sub(path[end], path[inward])), end > 0, skin);
        }
    }

    /// Closes a ring of vertices with a flat disc.
    fn cap(&mut self, first: u32, sides: u32, normal: V3, forward: bool, skin: Skin) {
        let base = self.vertices.len() as u32;
        for k in 0..sides {
            let v = self.vertices[(first + k) as usize];
            self.vertex(v.position.map(f64::from), normal, v.uv.map(f64::from), skin);
        }
        for k in 1..sides - 1 {
            self.indices.extend(if forward { [base, base + k, base + k + 1] } else { [base, base + k + 1, base + k] });
        }
    }

    /// A pipe through `corners` with rounded elbows.
    pub fn pipe(&mut self, corners: &[V3], radius: f64, elbow: f64, sides: u32, skin: Skin) {
        self.tube(&bend(corners, elbow, 5), radius, sides, skin);
    }

    /// A round bar bent into a circle.
    #[allow(clippy::too_many_arguments)]
    pub fn ring(&mut self, center: V3, axis: V3, radius: f64, thick: f64, steps: u32, sides: u32, skin: Skin) {
        let place = Place::along(center, axis);
        self.sheet(steps, sides, skin, |u, v| {
            let (a, b) = (turn(u), turn(v));
            let r = radius + thick * cos(b);
            place.point([r * cos(a), thick * sin(b), -r * sin(a)])
        });
    }
}

fn angle_between(a: V3, b: V3) -> f64 {
    let c = cross(a, b);
    atan2(sqrt(dot(c, c)), dot(a, b))
}

/// The angle of `t` turns, exactly 0 again after a whole one, so that closed shapes meet.
pub fn turn(t: f64) -> f64 {
    if t >= 1.0 - 1e-12 { 0.0 } else { t * 2.0 * PI }
}

/// Replaces the corners of a path with arcs of the given radius, `steps` pieces each.
pub fn bend(corners: &[V3], radius: f64, steps: u32) -> Vec<V3> {
    let mut out = vec![corners[0]];
    for w in corners.windows(3) {
        let (from, to) = (sub(w[0], w[1]), sub(w[2], w[1]));
        let half = angle_between(from, to) * 0.5;
        // How far from the corner the arc starts.
        let cut = min(radius / max(tan(half), 1e-6), 0.48 * min(length(from), length(to)));
        if cut < 1e-4 || half > 0.5 * PI - 1e-3 {
            out.push(w[1]);
            continue;
        }
        let (a, b) = (step(w[1], unit(from), cut), step(w[1], unit(to), cut));
        for i in 0..=steps {
            let t = f64::from(i) / f64::from(steps);
            out.push(mix(mix(a, w[1], t), mix(w[1], b, t), t));
        }
    }
    out.push(corners[corners.len() - 1]);
    out.dedup_by(|a, b| length(sub(*a, *b)) < 1e-6);
    out
}

/// A cable hanging between two points, `sag` below the straight line in the middle.
pub fn hang(a: V3, b: V3, sag: f64, steps: u32) -> Vec<V3> {
    (0..=steps).map(|i| {
        let t = f64::from(i) / f64::from(steps);
        let p = mix(a, b, t);
        [p[0], p[1] - sag * 4.0 * t * (1.0 - t), p[2]]
    }).collect()
}
