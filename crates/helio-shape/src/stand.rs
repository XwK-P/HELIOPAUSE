//! Puts the whole site together and places its lamps.

use crate::buildings::{LAMP_POSTS, buildings};
use crate::engine::EngineShape;
use crate::lamps::LampSpec;
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh};
use crate::sweep::Section;
use crate::tower::{DECK_FRONT, FRONT, REAR};
use crate::vec::{UP, V3, step};
use crate::{bucket, decks, desert, engine, feed, piping, rigging, site, tanks, tower, vehicles};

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
        ("stiff arms", NEAR, Box::new(|m, _| engine::stiff_arms(m, l.nozzle_exit, e, [[-tower::GIRDER, 7.4, -1.9], [tower::GIRDER, 7.4, -1.9]], l.deck - 0.67))),
        ("tower", NEAR, Box::new(|m, _| tower::tower(m, l))),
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

/// A few small incandescent lamps, 20 to 50 lux where people work, and one red lamp on top.
fn lamps(m: &mut Mesh, l: &StandLayout) -> Vec<LampSpec> {
    let deck = l.deck;
    let dish = |position: V3, target: V3, candela: f64| LampSpec { position, target, half_angle: 1.05, candela, kelvin: 2800.0 };
    let flood = |position: V3, target: V3, half_angle: f64, candela: f64| LampSpec { position, target, half_angle, candela, kelvin: 2950.0 };
    let post = |i: usize| {
        let [x, z] = LAMP_POSTS[i];
        [x * 0.955, 7.5, z * 0.955]
    };
    let lamps = vec![
        // Under the engine deck: one beside the engine, one behind it on the pipes.
        dish([-1.75, deck - 0.95, 1.35], [-0.5, 6.9, 0.2], 260.0),
        dish([1.7, deck - 0.95, -1.9], [1.3, 5.0, -2.9], 260.0),
        // Inside the tower, low, so that the frame reads as a lantern.
        dish([0.2, 5.0, -5.2], [0.2, 1.5, -5.2], 420.0),
        // On the engine deck, facing the tanks, and above the upper platform.
        flood([3.45, deck + 2.5, DECK_FRONT - 0.15], [-0.6, deck + 2.6, -1.4], 0.62, 950.0),
        dish([-0.6, 16.6, FRONT - 1.6], [-0.4, 13.4, FRONT - 1.4], 380.0),
        // The outside stair, then the pit and the yard behind.
        flood([-4.05, deck - 0.6, 1.15], [-5.6, 2.2, -1.2], 0.60, 900.0),
        flood(post(0), [-1.6, 0.6, 1.4], 0.40, 4200.0),
        flood(post(1), [3.4, 1.6, -3.4], 0.42, 3000.0),
    ];
    let steel = MaterialId::Galvanized.of(1);
    for (i, lamp) in lamps.iter().enumerate() {
        let seed = 700 + i as u32;
        let p = lamp.position;
        let down = [0.0, -1.0, 0.0];
        if lamp.half_angle > 1.0 {
            m.dish_lamp(p, down, 0.21, seed);
            m.rod(step(p, UP, 0.18), step(p, UP, 0.85), 0.012, 8, steel);
        } else {
            m.floodlight(p, lamp.target, 0.15, seed);
        }
    }
    // Pole and brackets for the floods that are not on posts, and hangers for the dishes.
    let p = lamps[3].position;
    m.rod([p[0] + 0.12, deck, p[2]], [p[0] + 0.12, p[1] + 0.35, p[2]], 0.03, 10, steel);
    m.rod([p[0] + 0.12, p[1] - 0.1, p[2]], [p[0] + 0.02, p[1] - 0.1, p[2] + 0.02], 0.02, 8, steel);
    let p = lamps[5].position;
    m.pipe(&[[p[0], p[1] - 0.12, p[2] + 0.05], [p[0], p[1] + 0.28, p[2] + 0.05], [-3.7, p[1] + 0.28, p[2] + 0.05]], 0.02, 0.08, 8, steel);
    let p = lamps[4].position;
    m.beam([p[0], l.tower_top - 0.35, REAR], [p[0], l.tower_top - 0.35, FRONT], Section::Channel(0.12, 0.05), UP, MaterialId::RustySteel.of(2));
    // The red lamp on its mast.
    let mast = [l.tower_half, l.tower_top, FRONT];
    m.rod(mast, step(mast, UP, 1.25), 0.025, 8, steel);
    m.marker_light(step(mast, UP, 1.25), UP, 0.055, MaterialId::RedMarker.of(3));
    lamps
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the triangles go: `cargo test -p helio-shape where_the -- --ignored --nocapture`.
    #[test]
    #[ignore = "prints a table, checks nothing"]
    fn where_the_triangles_go() {
        let e = EngineShape { throat_radius: 0.108, exit_radius: 0.205, chamber_radius: 0.17, chamber_length: 0.42, nozzle_length: 0.42 };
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
