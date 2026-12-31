//! What can be measured on the triangles of a part: whether they close, how large the part is, and what a cut through it shows.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use conformance_register::{largest, smallest};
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

/// A table that is fast rather than safe against somebody who chooses the keys: a finest level has half a million triangles.
type Table<K, V> = HashMap<K, V, BuildHasherDefault<Fast>>;

#[derive(Default)]
struct Fast(u64);

impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        for some in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..some.len()].copy_from_slice(some);
            self.0 = (self.0.rotate_left(23) ^ u64::from_le_bytes(word)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

/// Triangles that are joined to bodies, each with another one of its body, or with itself where it stands for the whole.
struct Bodies(Vec<usize>);

impl Bodies {
    fn root(&mut self, mut of: usize) -> usize {
        while self.0[of] != of {
            self.0[of] = self.0[self.0[of]];
            of = self.0[of];
        }
        of
    }

    fn join(&mut self, one: usize, other: usize) {
        let (one, other) = (self.root(one), self.root(other));
        self.0[other] = one;
    }
}

/// Of a part that couldn't be built.
pub const NOT_BUILT: Closed = Closed { open_edges: f64::NAN, before: f64::NAN, behind: f64::NAN };

/// What is open and lies as near as this to a closed body is taken for painted on it, m. Whether it lies there as it has to is
/// measured. What is farther away is a body with holes.
const PAINTED: f64 = 2e-3;

/// How well a mesh closes.
#[derive(Clone, Copy, Debug)]
pub struct Closed {
    /// Edges that keep it from being closed. Not a number if there is nothing at all.
    pub open_edges: f64,
    /// How far what is painted on it lies before the triangles that it is on, and how far behind them, m. Nothing painted is 0.
    pub before: f64,
    pub behind: f64,
}

impl Skin {
    pub fn of(mesh: &Mesh) -> Skin {
        let mut known: Table<[u32; 3], usize> = Table::default();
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

    /// Which body each triangle belongs to, by one of the triangles of that body. Those of one material that share a corner are one
    /// body. Those of two materials are one where they share an edge that neither closes without the other, so paint that lies exactly
    /// on a body and shares corners with it is still a body of its own.
    fn bodies(&self) -> Vec<usize> {
        let mut bodies = Bodies((0..self.triangles.len()).collect());
        // The first triangle at each point, and the first one of every other material there.
        let mut first = vec![None; self.points.len()];
        let mut others: Table<(usize, u32), usize> = Table::default();
        for (i, corners) in self.triangles.iter().enumerate() {
            for &point in corners {
                let known = *first[point].get_or_insert(i);
                let of_two = self.materials[known] != self.materials[i];
                bodies.join(if of_two { *others.entry((point, self.materials[i])).or_insert(i) } else { known }, i);
            }
        }
        let mut is_mixed = vec![false; self.points.len()];
        others.keys().for_each(|&(point, _)| is_mixed[point] = true);
        let edges = self.triangles.iter().enumerate().flat_map(|(i, &[a, b, c])| [[a, b], [b, c], [c, a]].map(|two| (two, i)));
        let mixed = edges.filter(|(two, _)| two.iter().all(|&point| is_mixed[point]));
        let mut mixed: Vec<_> = mixed.map(|(two, i)| (ordered(two), self.materials[i], if ordered(two) == two { 1 } else { -1 }, i)).collect();
        mixed.sort_unstable();
        for same in mixed.chunk_by(|one, other| one.0 == other.0) {
            let needs_another = same.chunk_by(|one, other| one.1 == other.1).filter(|of| of.iter().map(|edge| edge.2).sum::<i32>() != 0);
            let all: Vec<usize> = needs_another.map(|of| of[0].3).collect();
            all.windows(2).for_each(|two| bodies.join(two[0], two[1]));
        }
        (0..self.triangles.len()).map(|i| bodies.root(i)).collect()
    }

    /// At a closed surface each edge has as many triangles that run along it one way as the other way, and the surface faces
    /// outward. What is only painted on a closed body doesn't have to close.
    pub fn closed(&self) -> Closed {
        if self.triangles.is_empty() {
            return NOT_BUILT;
        }
        let bodies = self.bodies();
        let open = self.unpaired(&bodies);
        let (mut own, mut volumes) = (vec![0; bodies.len()], vec![0.0; bodies.len()]);
        for (i, &body) in bodies.iter().enumerate() {
            let [a, b, c] = self.corners(i);
            own[body] += 1;
            volumes[body] += a.dot(b.cross(c)) / 6.0;
        }
        let [closed, gaping] = [true, false].map(|is| (0..bodies.len()).filter(|&i| (open[bodies[i]] == 0) == is).collect::<Vec<_>>());
        let near = Near::new(self, &closed, &gaping, PAINTED);
        // How high the triangles of each open body lie on a closed one. Nothing if one of them doesn't lie on any.
        let mut painted: Table<usize, Option<Vec<[f64; 2]>>> = Table::default();
        for &i in &gaping {
            let all = painted.entry(bodies[i]).or_insert_with(|| Some(Vec::new()));
            match near.heights(self.corners(i)) {
                Some(ends) => all.iter_mut().for_each(|all| all.push(ends)),
                None => *all = None,
            }
        }
        // not a limit: which of the triangles stand for a body
        let edges = (0..bodies.len()).filter(|&body| own[body] > 0).map(|body| match open[body] {
            0 if volumes[body] > 0.0 => 0, // not a limit: which way the surface faces
            0 => 3 * own[body],
            _ if painted[&body].is_some() => 0,
            edges => edges,
        });
        // not a limit: a body that lies on nothing counts by its open edges
        let all: Vec<&[f64; 2]> = painted.values().flatten().flatten().collect();
        let most = |i: usize| largest(all.iter().map(|ends| ends[i]).chain([0.0]));
        Closed { open_edges: edges.sum::<usize>() as f64, before: most(0), behind: most(1) }
    }

    /// How many edges of each body have more triangles that run along them one way than the other way.
    fn unpaired(&self, bodies: &[usize]) -> Vec<usize> {
        // The edges stand together by the lower one of their two points.
        let mut from = vec![0; self.points.len() + 1];
        let edges = || self.triangles.iter().zip(bodies).flat_map(|(&[a, b, c], &body)| [([a, b], body), ([b, c], body), ([c, a], body)]);
        edges().for_each(|(two, _)| from[ordered(two)[0] + 1] += 1);
        (1..from.len()).for_each(|i| from[i] += from[i - 1]);
        let mut next = from.clone();
        let mut all = vec![(0, 0, 0); 3 * self.triangles.len()];
        for (two, body) in edges() {
            let [low, high] = ordered(two);
            all[next[low]] = (high, body, if two[0] == low { 1 } else { -1 });
            next[low] += 1;
        }
        let mut open = vec![0; bodies.len()];
        for ends in from.windows(2) {
            let here = &mut all[ends[0]..ends[1]];
            here.sort_unstable();
            for same in here.chunk_by(|one, other| (one.0, one.1) == (other.0, other.1)) {
                open[same[0].1] += usize::from(same.iter().map(|(_, _, way)| way).sum::<i32>() != 0);
            }
        }
        open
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
        let mut next: Table<[usize; 2], Vec<[usize; 2]>> = Table::default();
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

/// The nearest point of a triangle.
fn on_triangle(from: DVec3, [a, b, c]: [DVec3; 3]) -> DVec3 {
    let normal = (b - a).cross(c - a);
    let inside = [(a, b), (b, c), (c, a)].iter().all(|&(from_, to)| (to - from_).cross(from - from_).dot(normal) >= 0.0); // not a limit: whether the point is over the triangle
    if inside {
        return from - normal * ((from - a).dot(normal) / normal.dot(normal));
    }
    let edge = |a: DVec3, b: DVec3| {
        let along = b - a;
        let share = ((from - a).dot(along) / along.dot(along)).clamp(0.0, 1.0); // not a limit: the nearest point of an edge lies on it
        a + along * share
    };
    let far = |at: &DVec3| (*at - from).length();
    // not a limit: the nearest of three edges
    [edge(a, b), edge(b, c), edge(c, a)].into_iter().min_by(|one, other| far(one).total_cmp(&far(other))).expect("there are three")
}

fn to_triangle(from: DVec3, corners: [DVec3; 3]) -> f64 {
    (on_triangle(from, corners) - from).length()
}

/// Triangles by where they are, so that those near a point are found at once.
struct Near<'a> {
    skin: &'a Skin,
    reach: f64,
    cell: f64,
    cells: Table<[i64; 3], Vec<usize>>,
}

/// Into how many parts each side of a triangle is divided to look at it. Its middle is one of the places then.
const PARTS: u32 = 6;

/// Where a triangle is looked at to see whether it lies on others.
fn looked_at([a, b, c]: [DVec3; 3]) -> Vec<DVec3> {
    let steps = (0..=PARTS).flat_map(|i| (0..=PARTS - i).map(move |j| [i, j].map(|n| f64::from(n) / f64::from(PARTS))));
    steps.map(|[i, j]| a + (b - a) * i + (c - a) * j).collect()
}

impl<'a> Near<'a> {
    /// All these, as far as they are within reach of one that is asked for.
    fn new(skin: &'a Skin, all: &[usize], asked: &[usize], reach: f64) -> Near<'a> {
        // The more triangles there are, the smaller the cells, so that none holds many of them.
        let cell = (skin.size().largest() / (all.len() as f64).sqrt().max(48.0)).max(reach); // not a limit: only for speed
        let mut near = Near { skin, reach, cell, cells: Table::default() };
        let places: Vec<DVec3> = asked.iter().flat_map(|&i| looked_at(skin.corners(i))).collect();
        near.cells = places.iter().map(|at| (near.cell_of(*at), Vec::new())).collect();
        let [low, high] = ends(&places);
        for &i in all {
            let corners = skin.corners(i);
            let [from, to] = ends(&corners);
            let apart = [0, 1, 2].iter().any(|&n| from[n] - reach > high[n] || to[n] + reach < low[n]); // not a limit: far from everything that is asked for
            if !apart {
                near.add(i, [from.map(|x| near.along(x - reach)), to.map(|x| near.along(x + reach))]);
            }
        }
        near
    }

    fn along(&self, at: f64) -> i64 {
        (at / self.cell).floor() as i64 // not a limit: the number of a cell
    }

    fn cell_of(&self, at: DVec3) -> [i64; 3] {
        at.to_array().map(|x| self.along(x))
    }

    fn add(&mut self, triangle: usize, [from, to]: [[i64; 3]; 2]) {
        for x in from[0]..=to[0] {
            for y in from[1]..=to[1] {
                for z in from[2]..=to[2] {
                    if let Some(cell) = self.cells.get_mut(&[x, y, z]) {
                        cell.push(triangle);
                    }
                }
            }
        }
    }

    /// How far a triangle that was asked for lies before the nearest of these at most, and how far behind. Nothing if a place on
    /// it is out of reach of them all.
    fn heights(&self, triangle: [DVec3; 3]) -> Option<[f64; 2]> {
        let all: Vec<f64> = looked_at(triangle).into_iter().map(|at| self.height(at)).collect::<Option<_>>()?;
        Some([1.0, -1.0].map(|sign| largest(all.iter().map(|height| sign * height))))
    }

    /// How far a place lies before the nearest of these, or behind it if that is less than 0.
    fn height(&self, from: DVec3) -> Option<f64> {
        let place = from.to_array();
        let is_far = |corners: &[DVec3; 3]| {
            let [low, high] = ends(corners);
            (0..3).any(|n| low[n] > place[n] + self.reach || high[n] < place[n] - self.reach) // not a limit: only for speed
        };
        let near = self.cells.get(&self.cell_of(from))?.iter().map(|&i| self.skin.corners(i)).filter(|corners| !is_far(corners)).map(|corners| {
            let away = from - on_triangle(from, corners);
            let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            (away.length(), away.dot(normal) / normal.length())
        });
        let near: Vec<(f64, f64)> = near.filter(|(far, _)| *far <= self.reach).collect(); // not a limit: whether it is painted on
        let least = smallest(near.iter().map(|(far, _)| *far));
        // Beside an edge two triangles are equally near, and the one that sees the place more from above knows the side.
        let nearest = near.iter().filter(|(far, _)| far - least < 1e-9).map(|(_, over)| *over); // not a limit: equally near
        let over = nearest.max_by(|one, other| one.abs().total_cmp(&other.abs()))?; // not a limit: which of them says the side
        Some(least.copysign(over))
    }
}

/// The lowest and the highest of each coordinate.
fn ends(points: &[DVec3]) -> [[f64; 3]; 2] {
    points.iter().map(|at| at.to_array()).fold([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]], |[low, high], at| {
        // not a limit: a box around points
        [[0, 1, 2].map(|i| if at[i] < low[i] { at[i] } else { low[i] }), [0, 1, 2].map(|i| if at[i] > high[i] { at[i] } else { high[i] })]
    })
}

/// The triangles of the paint that letters and marks are drawn with.
pub fn painted(skin: &Skin) -> Vec<[DVec3; 3]> {
    (0..skin.triangles.len()).filter(|&i| skin.materials[i] == MaterialId::Stencil as u32).map(|i| skin.corners(i)).collect()
}
