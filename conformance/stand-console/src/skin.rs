//! What can be measured on the triangles of a part: whether they close, how large the part is, and what a cut through it shows.

use std::collections::{BTreeMap, HashMap};

use conformance_register::largest;
use helio_math::DVec3;
use helio_shape::{MaterialId, Mesh};

use crate::contour::Point;
use crate::outline::sides;

/// A mesh with one point where several vertices have the same place, to the last bit.
pub struct Skin {
    pub points: Vec<DVec3>,
    /// Corners by their points. One without an area is left out.
    pub triangles: Vec<[usize; 3]>,
    /// Of each triangle.
    pub materials: Vec<u32>,
}

/// Paint may lie so far from the surface that it is on, m.
const PAINT: f64 = 1e-3;

impl Skin {
    pub fn of(mesh: &Mesh) -> Skin {
        let mut known: HashMap<[u32; 3], usize> = HashMap::new();
        let mut points = Vec::new();
        let welded: Vec<usize> = mesh
            .vertices
            .iter()
            .map(|vertex| {
                // Zero has two forms, and both are the same place.
                let bits = vertex.position.map(|x| (x + 0.0).to_bits());
                *known.entry(bits).or_insert_with(|| {
                    points.push(DVec3::from(vertex.position.map(f64::from)));
                    points.len() - 1
                })
            })
            .collect();
        let mut skin = Skin { points, triangles: Vec::new(), materials: Vec::new() };
        for corners in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| welded[corners[i] as usize]);
            if a != b && b != c && c != a {
                skin.triangles.push([a, b, c]);
                skin.materials.push(mesh.vertices[corners[0] as usize].material);
            }
        }
        skin
    }

    fn corners(&self, triangle: usize) -> [DVec3; 3] {
        self.triangles[triangle].map(|point| self.points[point])
    }

    /// The largest coordinate of a corner less the smallest, along each axis.
    pub fn size(&self) -> DVec3 {
        let reach = |of: fn(&DVec3) -> f64| largest(self.points.iter().map(of)) + largest(self.points.iter().map(|point| -of(point)));
        DVec3::new(reach(|p| p.x), reach(|p| p.y), reach(|p| p.z))
    }

    /// The points that the check of a surface looks at: the corners, the middle of each edge and that of each triangle.
    pub fn samples(&self) -> Vec<DVec3> {
        let mut edges: Vec<[usize; 2]> = self.triangles.iter().flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]]).map(ordered).collect();
        edges.sort_unstable();
        edges.dedup();
        let middles = edges.iter().map(|&[a, b]| (self.points[a] + self.points[b]) * 0.5);
        let centers = (0..self.triangles.len()).map(|i| self.corners(i)).map(|[a, b, c]| (a + b + c) * (1.0 / 3.0));
        self.points.iter().copied().chain(middles).chain(centers).collect()
    }

    /// Which body each triangle belongs to: those that share a corner are one.
    fn bodies(&self) -> Vec<usize> {
        let mut parent: Vec<usize> = (0..self.points.len()).collect();
        fn root(parent: &mut [usize], mut of: usize) -> usize {
            while parent[of] != of {
                parent[of] = parent[parent[of]];
                of = parent[of];
            }
            of
        }
        for &[a, b, c] in &self.triangles {
            let [a, b, c] = [a, b, c].map(|point| root(&mut parent, point));
            parent[b] = a;
            let c = root(&mut parent, c);
            parent[c] = a;
        }
        self.triangles.iter().map(|triangle| root(&mut parent, triangle[0])).collect()
    }

    /// Edges that keep the part from being closed. At a closed surface each edge has as many triangles that run along it one
    /// way as the other way, and the surface faces outward. What is only painted on a closed body doesn't have to close.
    ///
    /// Not a number if there is nothing at all.
    pub fn open_edges(&self) -> f64 {
        if self.triangles.is_empty() {
            return f64::NAN;
        }
        let bodies = self.bodies();
        let mut runs: HashMap<[usize; 2], (i32, usize)> = HashMap::new();
        let mut volumes: BTreeMap<usize, f64> = BTreeMap::new();
        for (i, &[a, b, c]) in self.triangles.iter().enumerate() {
            for two in [[a, b], [b, c], [c, a]] {
                let way = if ordered(two) == two { 1 } else { -1 };
                runs.entry(ordered(two)).or_insert((0, bodies[i])).0 += way;
            }
            let [a, b, c] = self.corners(i);
            *volumes.entry(bodies[i]).or_insert(0.0) += a.dot(b.cross(c)) / 6.0;
        }
        let mut open: BTreeMap<usize, usize> = volumes.keys().map(|&body| (body, 0)).collect();
        for (way, body) in runs.values() {
            *open.entry(*body).or_insert(0) += usize::from(*way != 0);
        }
        if open.values().all(|&edges| edges == 0) && volumes.values().all(|&volume| volume > 0.0) {
            // not a limit: which way the surface faces
            return 0.0;
        }
        let closed: Vec<usize> = (0..self.triangles.len()).filter(|&i| open[&bodies[i]] == 0).collect();
        let near = Near::new(self, &closed);
        let on_a_body = |body: usize| (0..self.triangles.len()).filter(|&i| bodies[i] == body).all(|i| near.holds(self.corners(i)));
        let all = open.iter().map(|(&body, &edges)| {
            let own = bodies.iter().filter(|&&other| other == body).count();
            match edges {
                0 if volumes[&body] > 0.0 => 0, // not a limit: which way the surface faces
                0 => 3 * own,
                _ if on_a_body(body) => 0,
                _ => edges,
            }
        });
        all.sum::<usize>() as f64
    }

    /// How far a point is from the nearest triangle.
    pub fn distance(&self, from: DVec3) -> f64 {
        let all = (0..self.triangles.len()).map(|i| to_triangle(from, self.corners(i)));
        // not a limit: finds the nearest one. A place that is no number comes first
        all.min_by(|a, b| b.is_nan().cmp(&a.is_nan()).then(a.total_cmp(b))).unwrap_or(f64::NAN)
    }

    /// How far along a straight line from a point each of its crossings with the surface is, in order.
    pub fn along(&self, from: DVec3, direction: DVec3) -> Vec<f64> {
        let crossing = |[a, b, c]: [DVec3; 3]| {
            let (one, other) = (b - a, c - a);
            let across = direction.cross(other);
            let turn = one.dot(across);
            let start = from - a;
            let u = start.dot(across) / turn;
            let side = start.cross(one);
            let v = direction.dot(side) / turn;
            let is_in = u >= 0.0 && v >= 0.0 && u + v <= 1.0; // not a limit: whether the line goes through the triangle
            is_in.then(|| other.dot(side) / turn)
        };
        let mut all: Vec<f64> = (0..self.triangles.len()).filter_map(|i| crossing(self.corners(i))).filter(|far| *far >= 0.0).collect(); // not a limit: what lies ahead
        all.sort_by(f64::total_cmp);
        all
    }

    /// The closed lines that a cut at right angles to an axis shows, in two directions across that axis.
    pub fn cut(&self, middle: DVec3, axis: DVec3) -> Vec<Ring> {
        let (first, second) = sides(axis);
        let height: Vec<f64> = self.points.iter().map(|point| (*point - middle).dot(axis)).collect();
        let above = |point: usize| height[point] >= 0.0; // not a limit: on which side of the cut a corner lies
        let mut next: HashMap<[usize; 2], Vec<[usize; 2]>> = HashMap::new();
        for &[a, b, c] in &self.triangles {
            let crossed: Vec<[usize; 2]> = [[a, b], [b, c], [c, a]].into_iter().filter(|two| above(two[0]) != above(two[1])).collect();
            if let [one, other] = crossed[..] {
                // Along the cut in the same sense for all: from the edge that goes up to the one that goes down.
                let (from, to) = if above(one[1]) { (one, other) } else { (other, one) };
                next.entry(ordered(from)).or_default().push(ordered(to));
            }
        }
        let place = |two: [usize; 2]| {
            let share = height[two[0]] / (height[two[0]] - height[two[1]]);
            let at = self.points[two[0]] + (self.points[two[1]] - self.points[two[0]]) * share - middle;
            [at.dot(first), at.dot(second)]
        };
        let mut starts: Vec<[usize; 2]> = next.keys().copied().collect();
        starts.sort_unstable();
        let mut rings = Vec::new();
        for start in starts {
            let mut ring = Vec::new();
            let mut at = start;
            while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
                ring.push(place(at));
                at = to;
            }
            if !ring.is_empty() {
                rings.push(Ring(ring));
            }
        }
        rings
    }
}

fn ordered([a, b]: [usize; 2]) -> [usize; 2] {
    if a < b { [a, b] } else { [b, a] } // not a limit: the numbers of two corners
}

/// A closed line around something, as a cut shows it.
pub struct Ring(pub Vec<Point>);

/// A line that turns by less doesn't turn, radians. Rounding to 32 bits bends a straight one by less than a tenth of this.
const TURNS: f64 = 1e-3;

impl Ring {
    /// How often it goes around the middle.
    pub fn is_around(&self) -> bool {
        let turn: f64 = self.pairs().map(|[a, b]| (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1])).sum();
        (turn / std::f64::consts::TAU).abs() > 0.5 // not a limit: it goes around once or never
    }

    fn pairs(&self) -> impl Iterator<Item = [Point; 2]> + '_ {
        (0..self.0.len()).map(|i| [self.0[i], self.0[(i + 1) % self.0.len()]])
    }

    /// How far its corners are from the middle at most. Those of a round thing lie on it.
    pub fn radius(&self) -> f64 {
        largest(self.0.iter().map(|at| at[0].hypot(at[1])))
    }

    /// How many sides it has. Two in one line are one.
    pub fn sides(&self) -> usize {
        let long: Vec<Point> = self.pairs().map(|[a, b]| [b[0] - a[0], b[1] - a[1]]).collect();
        let whole: f64 = long.iter().map(|side| side[0].hypot(side[1])).sum();
        let long: Vec<Point> = long.into_iter().filter(|side| side[0].hypot(side[1]) > whole * 1e-6).collect(); // not a limit: two crossings at one place are no side
        let turns = (0..long.len()).filter(|&i| {
            let (a, b) = (long[i], long[(i + 1) % long.len()]);
            (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]).abs() > TURNS // not a limit: whether there is a corner
        });
        turns.count()
    }
}

fn to_triangle(from: DVec3, [a, b, c]: [DVec3; 3]) -> f64 {
    let normal = (b - a).cross(c - a);
    let inside = [(a, b), (b, c), (c, a)].iter().all(|&(from_, to)| (to - from_).cross(from - from_).dot(normal) >= 0.0); // not a limit: whether the point is over the triangle
    if inside {
        return ((from - a).dot(normal) / normal.length()).abs();
    }
    let edge = |a: DVec3, b: DVec3| {
        let along = b - a;
        let share = ((from - a).dot(along) / along.dot(along)).clamp(0.0, 1.0); // not a limit: the nearest point of an edge lies on it
        (a + along * share - from).length()
    };
    edge(a, b).min(edge(b, c)).min(edge(c, a)) // not a limit: the nearest of three edges
}

/// Triangles by where they are, so that those near a point are found at once.
struct Near<'a> {
    skin: &'a Skin,
    all: &'a [usize],
    cell: f64,
    cells: HashMap<[i64; 3], Vec<usize>>,
}

impl<'a> Near<'a> {
    fn new(skin: &'a Skin, all: &'a [usize]) -> Near<'a> {
        Near { skin, all, cell: skin.size().largest() / 48.0, cells: HashMap::new() }.filled()
    }

    fn cell(&self, at: f64) -> i64 {
        (at / self.cell).floor() as i64 // not a limit: the number of a cell
    }

    fn filled(mut self) -> Near<'a> {
        for &i in self.all {
            let corners = self.skin.corners(i);
            let reach = |of: fn(&DVec3) -> f64| {
                let low = -largest(corners.iter().map(|p| -of(p)));
                self.cell(low - PAINT)..=self.cell(largest(corners.iter().map(of)) + PAINT)
            };
            let (x, y, z) = (reach(|p| p.x), reach(|p| p.y), reach(|p| p.z));
            for cell in x.flat_map(|x| y.clone().map(move |y| (x, y))).flat_map(|(x, y)| z.clone().map(move |z| [x, y, z])) {
                self.cells.entry(cell).or_default().push(i);
            }
        }
        self
    }

    /// Whether a triangle lies on one of these.
    fn holds(&self, [a, b, c]: [DVec3; 3]) -> bool {
        [a, b, c, (a + b + c) * (1.0 / 3.0)].iter().all(|&at| {
            let near = self.cells.get(&[at.x, at.y, at.z].map(|x| self.cell(x)));
            near.is_some_and(|all| all.iter().any(|&i| to_triangle(at, self.skin.corners(i)) <= PAINT)) // not a limit: whether it is painted on
        })
    }
}

/// The triangles of the paint that letters and marks are drawn with.
pub fn painted(skin: &Skin) -> Vec<[DVec3; 3]> {
    (0..skin.triangles.len()).filter(|&i| skin.materials[i] == MaterialId::Stencil as u32).map(|i| skin.corners(i)).collect()
}
