//! Turns the World into what may leave the core.

use alloc::vec;
use helio_packets::Plume;
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};
use helio_view::{Buttons, Channel, Reading, Step, Valve, ValveId, View};
use helio_world::{Stage, World};

use crate::sequence::{may_arm, may_fire, may_shut_down, seconds_since};

fn shown_step(stage: Stage) -> Step {
    match stage {
        Stage::Safe => Step::Safe,
        Stage::Armed => Step::Armed,
        Stage::Count { .. } => Step::Count,
        Stage::Firing { mainstage: false, .. } => Step::Start,
        Stage::Firing { mainstage: true, .. } => Step::Mainstage,
        Stage::Stopping { .. } => Step::Shutdown,
        Stage::Cooldown { .. } => Step::Cooldown,
    }
}

pub fn view(world: &World) -> View {
    let stand = &world.stand;
    let clock = match stand.stage {
        Stage::Count { t_zero } | Stage::Firing { t_zero, .. } => Some(seconds_since(world.clock, t_zero)),
        _ => stand.last_clock,
    };
    let c = stand.engine.chamber;
    let reading = |channel, value, full_scale, rated| Reading { channel, value, full_scale, rated: Some(rated), low: None, high: None };
    View {
        time: world.clock,
        stand: stand.id,
        step: shown_step(stand.stage),
        clock,
        planned_seconds: stand.planned_seconds,
        mainstage_seconds: stand.mainstage_seconds,
        tests: stand.tests,
        buttons: Buttons { arm: may_arm(world), fire: may_fire(world), shutdown: may_shut_down(world) },
        readings: vec![
            reading(Channel::ChamberPressure, 20e5 * c, 30e5, 20e5),
            reading(Channel::Thrust, 93e3 * c, 120e3, 93e3),
            reading(Channel::PumpSpeed, 1000.0 * c, 1200.0, 1000.0),
        ],
        valves: vec![Valve { id: ValveId::MainOxygen, open: c }],
        events: world.events.clone(),
        callouts: vec![],
    }
}

pub fn seen(world: &World) -> Seen {
    let stand = &world.stand;
    let c = stand.engine.chamber;
    let phase = match stand.stage {
        Stage::Firing { mainstage: true, .. } => EnginePhase::Mainstage,
        Stage::Firing { .. } => EnginePhase::Spool,
        Stage::Stopping { .. } => EnginePhase::Shutdown,
        _ => EnginePhase::Ready,
    };
    let engine = EngineFx {
        phase,
        chamber: c,
        chamber_pressure: 20e5 * c,
        shaft_speed: c,
        igniter: 0.0,
        chill_flow: 0.1,
        lazy_flow: 0.0,
        turbine_exhaust: 0.6 * c,
        wall_temperature: [300.0 + 400.0 * c; 2],
        plume: Plume {
            exit_radius: 0.205,
            separation_radius: 0.205,
            exit_angle: 0.244,
            exit_pressure: 1.1e5 * c,
            exit_temperature: 1900.0,
            exit_mach: 2.4,
            exit_velocity: 2200.0,
            gamma: 1.2,
            gas_constant: 380.0,
            mass_flow: 44.0 * c,
            thrust: 93e3 * c,
            mixture_ratio: 1.3,
            ambient_pressure: 101_325.0,
            ..Plume::default()
        },
    };
    Seen {
        time: world.clock,
        engines: vec![engine],
        stand: StandFx {
            deluge_flow: stand.deluge_flow,
            tank_vent: 0.05,
            floodlights: stand.floodlights,
            beacon: stand.stage != Stage::Safe,
        },
        air: SiteAir { pressure: 101_325.0, temperature: 288.15, relative_humidity: 0.7, wind: [2.0, -0.6] },
    }
}
