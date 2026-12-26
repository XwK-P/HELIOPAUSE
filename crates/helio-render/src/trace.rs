//! Follows straight lines through the solid scene on the processor, for light worked out at load.

use glam::Vec3;
use helio_shape::Mesh;

/// Smaller triangles (bolts, wires) hardly change bounced light and are left out.
const SMALLEST: f32 = 2.5e-3;
const LEAF: usize = 4;

struct Triangle {
    a: Vec3,
    ab: Vec3,
    ac: Vec3,
    material: u32,
}

/// `count` is zero for a branch, whose two children start at `first`.
struct Node {
    low: Vec3,
    high: Vec3,
    first: u32,
    count: u32,
}

pub struct Hit {
    pub distance: f32,
    /// Turned toward where the line came from.
    pub normal: Vec3,
    pub material: u32,
}

pub struct Tracer {
    triangles: Vec<Triangle>,
    nodes: Vec<Node>,
}

impl Tracer {
    pub fn new(mesh: &Mesh) -> Tracer {
        let at = |i: u32| Vec3::from_array(mesh.vertices[i as usize].position);
        let mut triangles: Vec<Triangle> = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|t| {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let (ab, ac) = (b - a, c - a);
                (ab.cross(ac).length() * 0.5 > SMALLEST).then(|| Triangle { a, ab, ac, material: mesh.vertices[t[0] as usize].material })
            })
            .collect();
        let mut nodes = vec![Node { low: Vec3::ZERO, high: Vec3::ZERO, first: 0, count: triangles.len() as u32 }];
        let mut open = vec![0usize];
        while let Some(n) = open.pop() {
            let range = nodes[n].first as usize..(nodes[n].first + nodes[n].count) as usize;
            let part = &mut triangles[range.clone()];
            let (low, high) = bounds(part);
            (nodes[n].low, nodes[n].high) = (low, high);
            if part.len() <= LEAF {
                continue;
            }
            let half = split(part, high - low);
            let child = nodes.len() as u32;
            for (first, count) in [(range.start, half), (range.start + half, part.len() - half)] {
                open.push(nodes.len());
                nodes.push(Node { low, high, first: first as u32, count: count as u32 });
            }
            (nodes[n].first, nodes[n].count) = (child, 0);
        }
        Tracer { triangles, nodes }
    }

    /// First surface along a line, no farther than `reach`.
    pub fn hit(&self, from: Vec3, dir: Vec3, reach: f32) -> Option<Hit> {
        let (distance, i) = self.walk(from, dir, reach, false)?;
        let t = &self.triangles[i];
        let n = t.ab.cross(t.ac).normalize_or(Vec3::Y);
        Some(Hit { distance, normal: if n.dot(dir) > 0.0 { -n } else { n }, material: t.material })
    }

    pub fn blocked(&self, from: Vec3, to: Vec3) -> bool {
        let d = to - from;
        let reach = d.length();
        self.walk(from, d / reach, reach * 0.999, true).is_some()
    }

    fn walk(&self, from: Vec3, dir: Vec3, reach: f32, any: bool) -> Option<(f32, usize)> {
        let inverse = dir.recip();
        let mut best = (reach, usize::MAX);
        let mut stack = [0u32; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let node = &self.nodes[stack[top] as usize];
            if entry(node, from, inverse, best.0).is_none() {
                continue;
            }
            if node.count == 0 {
                let near = |c: u32| entry(&self.nodes[c as usize], from, inverse, best.0).unwrap_or(f32::MAX);
                let (a, b) = (node.first, node.first + 1);
                let (first, second) = if near(a) <= near(b) { (a, b) } else { (b, a) };
                stack[top] = second;
                stack[top + 1] = first;
                top += 2;
                continue;
            }
            let first = node.first as usize;
            for (i, triangle) in (first..).zip(&self.triangles[first..first + node.count as usize]) {
                if let Some(t) = crossing(triangle, from, dir)
                    && t < best.0
                {
                    best = (t, i);
                    if any {
                        return Some(best);
                    }
                }
            }
        }
        (best.1 != usize::MAX).then_some(best)
    }
}

fn bounds(part: &[Triangle]) -> (Vec3, Vec3) {
    part.iter().fold((Vec3::MAX, Vec3::MIN), |(low, high), t| {
        let (b, c) = (t.a + t.ab, t.a + t.ac);
        (low.min(t.a).min(b).min(c), high.max(t.a).max(b).max(c))
    })
}

/// Puts the half of the triangles that lie lower along the longest side first.
fn split(part: &mut [Triangle], size: Vec3) -> usize {
    let axis = if size.x >= size.y && size.x >= size.z {
        0
    } else if size.y >= size.z {
        1
    } else {
        2
    };
    let middle = |t: &Triangle| t.a[axis] + (t.ab[axis] + t.ac[axis]) / 3.0;
    let half = part.len() / 2;
    part.select_nth_unstable_by(half, |a, b| middle(a).total_cmp(&middle(b)));
    half
}

fn entry(node: &Node, from: Vec3, inverse: Vec3, reach: f32) -> Option<f32> {
    let (a, b) = ((node.low - from) * inverse, (node.high - from) * inverse);
    let near = a.min(b).max_element().max(0.0);
    let far = a.max(b).min_element();
    (near <= far && near < reach).then_some(near)
}

/// Möller and Trumbore 1997.
fn crossing(t: &Triangle, from: Vec3, dir: Vec3) -> Option<f32> {
    let p = dir.cross(t.ac);
    let det = t.ab.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = (from - t.a) / det;
    let u = s.dot(p);
    let q = s.cross(t.ab);
    let v = dir.dot(q);
    let d = t.ac.dot(q);
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && d > 1e-4).then_some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use helio_shape::MaterialId;

    #[test]
    fn finds_the_near_face_of_a_box() {
        let mut m = Mesh::default();
        for i in 0..40 {
            let x = f64::from(i) * 3.0;
            m.cuboid([x, 0.0, 0.0], [x + 1.0, 1.0, 1.0], MaterialId::Concrete.of(0));
        }
        let t = Tracer::new(&m);
        let hit = t.hit(Vec3::new(-5.0, 0.5, 0.4), Vec3::X, 100.0).unwrap();
        assert!((hit.distance - 5.0).abs() < 1e-4 && hit.normal == Vec3::NEG_X);
        assert!(t.hit(Vec3::new(-5.0, 1.5, 0.4), Vec3::X, 100.0).is_none());
        assert!(t.blocked(Vec3::new(2.0, 0.5, 0.5), Vec3::new(5.0, 0.5, 0.5)));
        assert!(!t.blocked(Vec3::new(1.5, 0.5, 0.5), Vec3::new(2.5, 0.5, 0.5)));
    }
}
