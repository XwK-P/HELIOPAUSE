//! One 10 ms step of everything physical on the stand.

use helio_math::{clamp, max, min};
use helio_world::{Stand, World};
use sim_propulsion::{Engine, Feed, OXYGEN};

use crate::sequence::StandOrders;

const DT: f64 = 0.01;
/// Loading from the site's stores while people may approach, kg/s: oxygen, alcohol, peroxide (unconfirmed).
const LOADING: [f64; 3] = [8.0, 6.0, 0.25];
/// The water valve opens and closes in this time, s.
const DELUGE_TRAVEL: [f64; 2] = [2.5, 4.0];

pub fn step(world: &mut World, engine: &Engine, orders: &StandOrders) {
    let site = world.site;
    let stand = &mut world.stand;
    let drawn_before = stand.engine.flows.drawn;
    let feed = Feed {
        inlet: [0, 1].map(|i| Stand::TANKS[i].inlet_pressure(&stand.tanks[i], drawn_before[i])),
        usable: stand.usable(),
        peroxide: stand.peroxide,
        outside: site.pressure,
        alcohol_temperature: site.temperature,
    };
    let drawn = engine.step(&mut stand.engine, &orders.engine, &feed, DT);
    for (i, design) in Stand::TANKS.iter().enumerate() {
        let room = max(0.0, design.capacity - stand.tanks[i].liquid);
        let filled = if orders.load { min(LOADING[i] * DT, room) } else { 0.0 };
        design.step(&mut stand.tanks[i], orders.pressurize, drawn.propellant[i], filled, DT);
    }
    let filled = if orders.load { min(LOADING[2] * DT, Stand::PEROXIDE_CAPACITY - stand.peroxide) } else { 0.0 };
    stand.peroxide = max(0.0, stand.peroxide - drawn.peroxide + filled);
    let travel = if orders.deluge { DT / DELUGE_TRAVEL[0] } else { -DT / DELUGE_TRAVEL[1] };
    stand.deluge_valve = clamp(stand.deluge_valve + travel, 0.0, 1.0);
    if stand.engine.phase == sim_propulsion::Phase::Mainstage {
        stand.mainstage_seconds += DT;
    }
    debug_assert!(stand.engine.chamber_share().is_finite() && stand.tanks[OXYGEN].liquid.is_finite());
}
