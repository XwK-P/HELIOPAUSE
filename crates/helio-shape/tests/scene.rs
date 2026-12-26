//! What must hold for the whole site, whatever is added to it.

use std::sync::OnceLock;

use helio_shape::{EngineShape, Mesh, StandLayout, build_scene, ground_height};

type V3 = [f64; 3];

const ENGINE: EngineShape = EngineShape { throat_radius: 0.108, exit_radius: 0.205, chamber_radius: 0.17, chamber_length: 0.42, nozzle_length: 0.42 };

fn scene() -> &'static Mesh {
    static SCENE: OnceLock<Mesh> = OnceLock::new();
    SCENE.get_or_init(|| build_scene(&StandLayout::default(), &ENGINE).0)
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn triangles(m: &Mesh) -> impl Iterator<Item = [V3; 3]> + '_ {
    m.indices.chunks(3).map(|t| [0, 1, 2].map(|k| m.vertices[t[k] as usize].position.map(f64::from)))
}

/// How far along `from` to `to` (0 to 1) the ray meets the triangle.
fn hit(from: V3, to: V3, t: &[V3; 3]) -> Option<f64> {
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

#[test]
fn the_free_jet_is_in_plain_view() {
    let m = scene();
    let l = StandLayout::default();
    let top = l.nozzle_exit[1] - 0.05;
    let mut eyes: Vec<V3> = vec![];
    for x in [-15.0, -10.0, -5.0, 0.0, 5.0] {
        for y in [1.7, 3.3, 5.0] {
            eyes.extend([9.0, 16.0, 30.0].map(|z| [x, y, z]));
        }
    }
    // The direction's own positions: 60 m, the bunker, 1,000 m.
    eyes.extend([[30.0, 1.7, 52.0], [30.0, 4.0, 52.0], l.bunker_eye, [259.0, ground_height(259.0, 966.0) + 1.7, 966.0]]);
    let mut rays = vec![];
    for eye in eyes {
        // The farther to the left, the more the raised lip of the elbow hides the end of the jet.
        let low = 2.55 + (-1.1 * eye[0] / eye[2]).clamp(0.0, 0.62);
        for i in 0..8 {
            rays.push((eye, [0.0, low + (top - low) * f64::from(i) / 7.0, 0.0]));
        }
    }
    let mut blocked = vec![];
    for t in triangles(m).filter(|t| t.iter().any(|p| p[2] > -0.5) && t.iter().any(|p| p[1] > 1.5)) {
        for (eye, target) in &rays {
            if hit(*eye, *target, &t).is_some_and(|k| k > 1e-3 && k < 0.995) {
                blocked.push(format!("from {eye:?} to {target:?} at {:?}", t[0]));
            }
        }
    }
    assert!(blocked.is_empty(), "{} rays blocked, first {:?}", blocked.len(), &blocked[..blocked.len().min(5)]);
}

#[test]
fn every_triangle_has_an_area() {
    let m = scene();
    let flat: Vec<_> = triangles(m).filter(|t| {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        dot(n, n) < 1e-18
    }).collect();
    assert!(flat.is_empty(), "{} triangles without area, first {:?}", flat.len(), &flat[..flat.len().min(5)]);
}

#[test]
fn vertices_are_sound() {
    let m = scene();
    for v in &m.vertices {
        let n = v.normal.map(f64::from);
        assert!((dot(n, n) - 1.0).abs() < 1e-5, "{v:?}");
        assert!(v.position.iter().chain(&v.uv).all(|x| x.is_finite()), "{v:?}");
    }
    assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
}

/// The renderer turns a normal around when the face is seen from behind, so both must agree.
#[test]
fn normals_agree_with_winding() {
    let m = scene();
    let wrong: Vec<_> = m.indices.chunks(3).filter(|t| {
        let p = [0, 1, 2].map(|k| m.vertices[t[k] as usize]);
        // Leaves are shaded as part of a round crown, so theirs differ on purpose.
        if p[0].material == helio_shape::MaterialId::Foliage as u32 {
            return false;
        }
        let q = p.map(|v| v.position.map(f64::from));
        let n = cross(sub(q[1], q[0]), sub(q[2], q[0]));
        let sum = [0, 1, 2].map(|i| p.iter().map(|v| f64::from(v.normal[i])).sum::<f64>());
        dot(n, sum) <= 0.0
    }).map(|t| m.vertices[t[0] as usize]).map(|v| (v.material, v.seed, v.position)).collect();
    assert!(wrong.is_empty(), "{} triangles face away from their normals: {wrong:?}", wrong.len());
}

#[test]
fn the_scene_fits_its_budget() {
    let n = scene().triangles();
    println!("{n} triangles, {} vertices", scene().vertices.len());
    assert!((300_000..450_000).contains(&n), "{n} triangles");
    let reflected = scene().reflected as usize / 3;
    assert!((20_000..80_000).contains(&reflected), "{reflected} of them drawn in reflections");
}

#[test]
fn no_more_than_eight_warm_lamps() {
    let (_, lamps) = build_scene(&StandLayout::default(), &ENGINE);
    assert!(!lamps.is_empty() && lamps.len() <= 8);
    assert!(lamps.iter().all(|l| (2800.0..=2950.0).contains(&l.kelvin)));
}

#[test]
fn the_same_scene_every_time() {
    let start = std::time::Instant::now();
    let again = build_scene(&StandLayout::default(), &ENGINE).0;
    println!("built in {:.2} s", start.elapsed().as_secs_f64());
    assert!(again == *scene());
}
