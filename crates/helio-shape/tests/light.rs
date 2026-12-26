//! The night before a test: pools of lamplight where people work, darkness between them.

mod support;

use helio_shape::{LampSpec, MaterialId};
use support::{V3, cross, dot, hit, lamps, scene, sub, triangles};

const UP: V3 = [0.0, 1.0, 0.0];

/// Places where somebody works, and which way the surface there faces.
const WORK: [(&str, V3, V3); 13] = [
    ("engine, right", [0.27, 7.03, 0.137], [0.89, 0.0, 0.45]),
    ("engine, front", [0.0, 7.03, 0.3], [0.0, 0.0, 1.0]),
    ("valves behind the jet", [0.6, 4.6, -2.3], [0.0, 0.0, 1.0]),
    ("deck, front left", [-1.6, 9.03, 1.0], UP),
    ("deck, front right", [1.9, 9.03, 0.9], UP),
    ("deck, rear", [0.6, 9.03, -4.6], UP),
    ("platform", [-0.2, 13.43, -4.2], UP),
    ("stair, lower flight", [-4.72, 1.62, -1.46], UP),
    ("stair, lower landing", [-5.2, 3.05, -3.5], UP),
    ("stair, middle flight", [-5.72, 4.62, -1.29], UP),
    ("stair, upper landing", [-5.2, 6.05, 0.8], UP),
    ("pit rim, front", [-0.6, 0.27, 2.45], UP),
    ("pit rim, left", [-2.4, 0.27, 0.8], UP),
];

/// Light on one side of a surface from one lamp, lux, before shadow. The same beam as light.wgsl draws.
fn lux(lamp: &LampSpec, p: V3, n: V3) -> f64 {
    let d = sub(p, lamp.position);
    let r2 = dot(d, d);
    let to = sub(lamp.target, lamp.position);
    let c = dot(d, to) / (r2 * dot(to, to)).sqrt();
    let (outer, inner) = (lamp.half_angle.cos(), (lamp.half_angle * 0.55).cos());
    let t = ((c - outer) / (inner - outer)).clamp(0.0, 1.0);
    let edge = t * t * (3.0 - 2.0 * t);
    lamp.candela * edge * edge * (-dot(d, n)).max(0.0) / (r2 * r2.sqrt())
}

/// The mean over a small cross around each point, so that the shadow of one rail does not count.
fn lit_crosses(points: &[(V3, V3)]) -> Vec<f64> {
    let spread: Vec<(V3, V3)> = points
        .iter()
        .flat_map(|(p, n)| {
            // Along the engine, or over a floor: farther across a stair than along it, where the next step begins.
            let [a, b] = if n[1].abs() > 0.5 { [[0.07, 0.0, 0.0], [0.0, 0.0, 0.02]] } else { [[0.0, 0.025, 0.0]; 2] };
            (-4..=4).flat_map(move |i| [a, b].map(|d| ([0, 1, 2].map(|k| p[k] + d[k] * f64::from(i)), *n)))
        })
        .collect();
    lit(&spread).chunks(18).map(|c| c.iter().sum::<f64>() / 18.0).collect()
}

/// For each point, the light from all lamps that nothing stands in the way of.
fn lit(points: &[(V3, V3)]) -> Vec<f64> {
    let mut rays: Vec<(usize, V3, V3, f64)> = vec![];
    for (i, (p, n)) in points.iter().enumerate() {
        for lamp in lamps() {
            let e = lux(lamp, *p, *n);
            if e > 0.5 {
                // The fixture around the lamp casts no shadow, as in the renderer.
                let d = sub(*p, lamp.position);
                let near = 0.32 / dot(d, d).sqrt();
                rays.push((i, [0, 1, 2].map(|k| lamp.position[k] + d[k] * near), [0, 1, 2].map(|k| p[k] + n[k] * 0.02), e));
            }
        }
    }
    let mut open = vec![true; rays.len()];
    for t in triangles(scene()) {
        for (free, (_, a, b, _)) in open.iter_mut().zip(&rays) {
            if *free && hit(*a, *b, &t).is_some() {
                *free = false;
            }
        }
    }
    let mut out = vec![0.0; points.len()];
    for ((i, _, _, e), free) in rays.into_iter().zip(open) {
        if free {
            out[i] += e;
        }
    }
    out
}

#[test]
fn people_can_see_what_they_do() {
    let found = lit_crosses(&WORK.map(|(_, p, n)| (p, n)));
    let table: Vec<String> = WORK.iter().zip(&found).map(|((name, ..), e)| format!("{name:24} {e:5.1} lux")).collect();
    println!("{}", table.join("\n"));
    // The lamp that lights the stair can't be stronger, or its posts would glare: the lowest steps get 18.5 lux.
    let least = |name: &str| if name == "stair, lower flight" { 18.0 } else { 20.0 };
    assert!(WORK.iter().zip(&found).all(|((name, ..), e)| (least(name)..=50.0).contains(e)), "\n{}", table.join("\n"));
}

#[test]
fn no_lamp_glares_at_a_wall() {
    let m = scene();
    let mut bright: Vec<(V3, V3)> = vec![];
    for (t, i) in triangles(m).zip(m.indices.chunks(3)) {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        let twice = dot(n, n).sqrt();
        let p = [0, 1, 2].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
        let close = lamps().iter().any(|l| dot(sub(p, l.position), sub(p, l.position)) < 0.7 * 0.7);
        if twice < 1e-4 || close || m.vertices[i[0] as usize].material == MaterialId::LampGlass as u32 {
            continue;
        }
        for side in [1.0, -1.0] {
            let n = n.map(|x| x * side / twice);
            if lamps().iter().map(|l| lux(l, p, n)).sum::<f64>() > 85.0 {
                bright.push((p, n));
            }
        }
    }
    let mut over: Vec<(f64, V3)> = lit(&bright).into_iter().zip(&bright).filter(|(e, _)| *e > 85.0).map(|(e, b)| (e, b.0)).collect();
    over.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(over.is_empty(), "{} places over 85 lux, the brightest {:.2?}", over.len(), &over[..over.len().min(12)]);
}

#[test]
fn the_oxygen_tank_is_no_brighter_than_the_deck() {
    let (axis, radius) = ([-1.25, 0.0, -1.35], 1.05);
    let mut tank = vec![];
    for i in 0..24 {
        let a = f64::from(i) / 24.0 * std::f64::consts::TAU;
        let n = [a.cos(), 0.0, a.sin()];
        tank.extend((0..7).map(|k| ([axis[0] + n[0] * (radius + 0.01), 10.4 + 0.5 * f64::from(k), axis[2] + n[2] * (radius + 0.01)], n)));
    }
    let most = lit(&tank).into_iter().fold(0.0, f64::max);
    println!("tank: at most {most:.0} lux");
    // Frost sends back about twice as much light as the steel floor.
    assert!((8.0..30.0).contains(&most), "{most:.0} lux");
}
