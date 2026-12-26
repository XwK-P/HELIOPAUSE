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
    engine::engine(&mut m, l.nozzle_exit, e);
    feed::feed(&mut m, l.nozzle_exit, e);
    engine::stiff_arms(&mut m, l.nozzle_exit, e, [[-tower::GIRDER, 7.4, -1.9], [tower::GIRDER, 7.4, -1.9]], l.deck - 0.67);
    tower::tower(&mut m, l);
    decks::decks(&mut m, l);
    rigging::rigging(&mut m, l);
    tanks::tanks(&mut m, l);
    piping::piping(&mut m, l);
    bucket::bucket(&mut m, l);
    bucket::trench(&mut m, l);
    site::site(&mut m, l);
    let lamps = lamps(&mut m, l);
    buildings(&mut m, l);
    vehicles::vehicles(&mut m);
    desert::desert(&mut m, l.bunker_eye);
    (m, lamps)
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
