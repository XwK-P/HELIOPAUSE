//! Puts the whole site together and places its lamps.

use crate::buildings::{LAMP_POSTS, POST_TOP, buildings};
use crate::engine::EngineShape;
use crate::lamps::LampSpec;
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::sweep::{Section, hang};
use crate::tower::{DECK_FRONT, FRONT, REAR};
use crate::vec::{UP, V3, step, sub, unit};
use crate::{bucket, decks, desert, engine, feed, piping, rigging, site, tanks, tower, vehicles};
use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

/// Everything solid on the site, and its lamps.
pub fn build_scene(l: &StandLayout, e: &EngineShape) -> (Mesh, Vec<LampSpec>) {
    let mut m = Mesh::default();
    let mut lit = vec![];
    for (_, tolerance, part) in parts(l, e) {
        m.tolerance = tolerance;
        part(&mut m, &mut lit);
    }
    m.put_reflected_first();
    (m, lit)
}

type Part<'a> = Box<dyn Fn(&mut Mesh, &mut Vec<LampSpec>) + 'a>;

/// Every part of the site, and how far its facets may lie from the true shape, m: a third of a pixel
/// from 60 m through the longest lens that the scene is judged with, and more for what is farther away.
fn parts<'a>(l: &'a StandLayout, e: &'a EngineShape) -> Vec<(&'static str, f64, Part<'a>)> {
    const NEAR: f64 = 0.003;
    const FAR: f64 = 0.007;
    vec![
        ("engine", NEAR, Box::new(|m, _| engine::engine(m, l.nozzle_exit, e))),
        ("feed", NEAR, Box::new(|m, _| feed::feed(m, l.nozzle_exit, e))),
        (
            "stiff arms",
            NEAR,
            Box::new(|m, _| {
                engine::stiff_arms(m, l.nozzle_exit, e, [[-tower::GIRDER, 7.2, -1.9], [tower::GIRDER, 7.2, -1.9]], l.deck - 0.05 - tower::GIRDER_DEPTH)
            }),
        ),
        ("tower", NEAR, Box::new(|m, _| tower::tower(m, l, l.nozzle_exit[1] + e.mount_top()))),
        ("decks", NEAR, Box::new(|m, _| decks::decks(m, l))),
        ("rigging", NEAR, Box::new(|m, _| rigging::rigging(m, l))),
        ("tanks", NEAR, Box::new(|m, _| tanks::tanks(m, l))),
        ("piping", NEAR, Box::new(|m, _| piping::piping(m, l))),
        ("bucket", NEAR, Box::new(|m, _| bucket::bucket(m, l))),
        ("trench", NEAR, Box::new(|m, _| bucket::trench(m, l))),
        ("site", NEAR, Box::new(|m, _| site::site(m, l))),
        ("lamps", NEAR, Box::new(|m, lit| *lit = lamps(m, l))),
        ("buildings", FAR, Box::new(|m, _| buildings(m, l))),
        ("vehicles", FAR, Box::new(|m, _| vehicles::vehicles(m))),
        ("desert", FAR, Box::new(|m, _| desert::desert(m, l.bunker_eye))),
    ]
}

/// The end of a post's arm.
fn on_post(i: usize) -> V3 {
    let [x, z] = LAMP_POSTS[i];
    [x * 0.955, POST_TOP - 0.5, z * 0.955]
}

/// A few small incandescent lamps, 20 to 50 lux where people work, and one red lamp on top.
fn lamps(m: &mut Mesh, l: &StandLayout) -> Vec<LampSpec> {
    let deck = l.deck;
    let dish = |position: V3, candela: f64| LampSpec {
        position,
        target: [position[0] + 0.03, position[1] - 1.0, position[2] + 0.02],
        half_angle: 1.05,
        candela,
        kelvin: 2800.0,
    };
    let flood = |position: V3, target: V3, half_angle: f64, candela: f64| LampSpec { position, target, half_angle, candela, kelvin: 2950.0 };
    let lamps = vec![
        // Under the front edge of the engine deck: the engine, the valves behind the jet, the pit's rim.
        flood([1.15, deck - 1.0, 2.35], [0.0, 6.7, -0.2], 0.72, 330.0),
        flood([-3.3, deck - 1.1, 2.5], [0.2, 3.8, -2.9], 0.44, 1800.0),
        flood([-1.5, deck - 1.0, 2.5], [-0.8, 0.2, 2.1], 0.50, 1700.0),
        // Over the engine deck in front of the tanks, over its rear half, and over the platform.
        dish([0.1, 12.45, 1.5], 420.0),
        dish([0.2, 12.85, -5.2], 520.0),
        dish([-0.6, 16.6, FRONT - 1.6], 380.0),
        // From the left post the stair, from the right post the side of the tower.
        flood(on_post(0), [-5.3, 4.1, -1.4], 0.46, 5300.0),
        flood(on_post(1), [3.4, 3.4, -4.0], 0.42, 3600.0),
    ];
    let steel = MaterialId::Galvanized.of(1);
    for (i, lamp) in lamps.iter().enumerate() {
        let (p, seed) = (lamp.position, 700 + i as u32);
        let axis = unit(sub(lamp.target, p));
        if lamp.half_angle > 1.0 {
            m.shaded_bulb(p, axis, 0.21, 0.13, seed);
            m.rod(step(p, UP, 0.14), step(p, UP, 0.85), 0.012, 8, steel);
        } else {
            m.shaded_bulb(p, axis, 0.17, 0.22, seed);
            m.stirrup(step(p, axis, -0.05), axis, step([0.0; 3], UP, 0.24), 0.17, steel);
        }
    }
    hangers(m, l, &lamps);
    // The red lamp on its mast.
    let mast = [l.tower_half, l.tower_top, FRONT];
    m.rod(mast, step(mast, UP, 1.25), 0.025, 8, steel);
    m.marker_light(step(mast, UP, 1.25), UP, 0.055, MaterialId::RedMarker.of(3));
    lamps
}

/// What the lamps hang from: brackets under the deck, wires, a beam.
fn hangers(m: &mut Mesh, l: &StandLayout, lamps: &[LampSpec]) {
    let steel = MaterialId::Galvanized.of(4);
    for i in [0, 1, 2] {
        let p = lamps[i].position;
        m.pipe(&[step(p, UP, -0.12), step(p, UP, 0.24), [p[0], p[1] + 0.24, p[2] - 0.12], [p[0], l.deck - 0.12, p[2] - 0.12]], 0.02, 0.06, 8, steel);
    }
    // The front deck lamp hangs from a wire between two poles that somebody tied to the railing.
    let p = lamps[3].position;
    let ends = [-3.62, 3.62].map(|x| [x, p[1] + 1.15, DECK_FRONT - 0.08]);
    for e in ends {
        m.rod([e[0], l.deck, e[2]], step(e, UP, 0.12), 0.028, 10, steel);
    }
    let hook = [p[0], p[1] + 0.85, p[2]];
    let black = MaterialId::Rubber.of(5);
    for e in ends {
        m.tube(&hang(e, hook, 0.10, 10), 0.010, 6, black);
    }
    m.tube(&hang(hook, [0.35, l.tower_top - 0.6, FRONT], 0.05, 6), 0.010, 6, black);
    let p = lamps[5].position;
    m.beam([p[0], l.tower_top - 0.35, REAR], [p[0], l.tower_top - 0.35, FRONT], Section::Channel(0.12, 0.05), UP, MaterialId::RustySteel.of(2));
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::println;

    /// Where the triangles go: `cargo test -p helio-shape where_the -- --ignored --nocapture`.
    #[test]
    #[ignore = "prints a table, checks nothing"]
    fn where_the_triangles_go() {
        let e = EngineShape { throat_radius: 0.120, exit_radius: 0.240, chamber_radius: 0.21, chamber_length: 0.45, nozzle_length: 0.46 };
        let mut m = Mesh::default();
        for (name, tolerance, part) in parts(&StandLayout::default(), &e) {
            let before = m.triangles();
            m.tolerance = tolerance;
            part(&mut m, &mut vec![]);
            println!("{name:12} {:7}", m.triangles() - before);
        }
        println!("{:12} {:7}", "all", m.triangles());
        m.put_reflected_first();
        println!("{:12} {:7}", "reflected", m.reflected / 3);
    }
}
