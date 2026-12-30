//! Turns the World into what may leave the core.

use alloc::vec;
use alloc::vec::Vec;
use helio_math::{chance, max};
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_view::night::{Buttons, Step, Valve, ValveId, View};
use helio_world::{Stage, Stand, World};
use sim_propulsion::{Engine, OXYGEN, Phase};

use crate::sequence::{may_arm, may_fire, may_shut_down, orders, since};
use crate::{callouts, instruments};

fn shown_step(world: &World) -> Step {
    match world.stand.stage {
        Stage::Safe => Step::Safe,
        Stage::Armed => Step::Armed,
        Stage::Count { .. } => Step::Count,
        Stage::Firing { .. } if world.stand.engine.phase == Phase::Mainstage => Step::Mainstage,
        Stage::Firing { .. } => Step::Start,
        Stage::Stopping { .. } => Step::Shutdown,
        Stage::Cooldown { .. } => Step::Cooldown,
    }
}

pub fn view(world: &World, engine: &Engine) -> View {
    let stand = &world.stand;
    let clock = match stand.stage {
        Stage::Count { t_zero } | Stage::Firing { t_zero, .. } => Some(since(world.clock, t_zero).seconds()),
        _ => stand.last_clock,
    };
    View {
        time: world.clock,
        stand: stand.id,
        step: shown_step(world),
        clock,
        planned_seconds: stand.planned_seconds,
        mainstage_seconds: stand.mainstage_seconds,
        tests: stand.tests,
        buttons: Buttons { arm: may_arm(world, engine, stand.planned_seconds), fire: may_fire(world, engine), shutdown: may_shut_down(world) },
        readings: instruments::readings(world, engine),
        valves: valves(world),
        events: world.events.clone(),
        callouts: world.said.iter().map(callouts::callout).collect(),
    }
}

fn valves(world: &World) -> Vec<Valve> {
    let stand = &world.stand;
    let engine = &stand.engine;
    let [oxygen, alcohol] = engine.main_valves();
    let yes = |open: bool| if open { 1.0 } else { 0.0 };
    [
        (ValveId::MainOxygen, oxygen),
        (ValveId::MainAlcohol, alcohol),
        (ValveId::Peroxide, engine.turbine_valve()),
        (ValveId::OxygenBleed, yes(engine.bleed_flow > 0.0)),
        (ValveId::OxygenVent, yes(stand.tanks[OXYGEN].vent_open)),
        (ValveId::Purge, yes(orders(world).engine.purge)),
        (ValveId::Deluge, stand.deluge_valve),
    ]
    .map(|(id, open)| Valve { id, open })
    .to_vec()
}

fn shown_phase(phase: Phase) -> EnginePhase {
    match phase {
        Phase::Off => EnginePhase::Off,
        Phase::Chilldown => EnginePhase::Chilldown,
        Phase::Ready => EnginePhase::Ready,
        Phase::Ignition => EnginePhase::Ignition,
        Phase::Spool => EnginePhase::Spool,
        Phase::Mainstage => EnginePhase::Mainstage,
        Phase::Shutdown => EnginePhase::Shutdown,
    }
}

pub fn seen(world: &World, engine: &Engine) -> Seen {
    let stand = &world.stand;
    let s = &stand.engine;
    let outside = world.site.pressure;
    let fx = EngineFx {
        phase: shown_phase(s.phase),
        chamber: s.chamber_share(),
        chamber_pressure: engine.pressure(s, outside),
        shaft_speed: s.speed(),
        igniter: s.igniter,
        chill_flow: s.bleed_flow,
        lazy_flow: engine.lazy_flow(s),
        turbine_exhaust: s.flows.exhaust,
        wall_temperature: s.walls,
        plume: engine.plume(s, outside),
    };
    Seen {
        time: world.clock,
        engines: vec![fx],
        stand: StandFx {
            deluge_flow: stand.deluge_valve * Stand::DELUGE,
            tank_vent: stand.tanks[OXYGEN].vent_flow,
            floodlights: stand.floodlights,
            beacon: stand.stage != Stage::Safe,
        },
        air: air(world),
        ..Seen::default()
    }
}

/// The site's air, with a wind that rises and falls by a third over several seconds (unconfirmed).
fn air(world: &World) -> SiteAir {
    let site = &world.site;
    let t = world.clock.seconds();
    let gust = |axis: u64| 0.25 * chance::wander(world.seed, 0x3000 + axis, t, 7.0) + 0.1 * chance::wander(world.seed, 0x3010 + axis, t, 1.7);
    let strength = max(0.0, 1.0 + gust(0));
    let across = 0.5 * gust(1);
    let [x, z] = site.wind;
    SiteAir {
        pressure: site.pressure,
        temperature: site.temperature,
        relative_humidity: site.relative_humidity,
        wind: [x * strength - z * across, z * strength + x * across],
    }
}
