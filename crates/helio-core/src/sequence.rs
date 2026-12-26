//! The automatic test sequence: what the stand does by itself between the player's commands.
//!
//! | Time | What happens |
//! |---|---|
//! | T-10 s | Count starts |
//! | T-8 s | Water on |
//! | T-0.5 s | Igniter |
//! | T-0 | Main valves open. The turbine starts once the chamber burns |
//! | Cutoff | Turbine valve, then main valves close |
//! | +3 s | Purge, for 4 s |
//! | +5 s | Result |
//! | +8 s | Water off |
//! | +12 s | Safe |

use helio_command::{Command, CutoffCause, EventKind, Refusal};
use helio_time::SimTime;
use helio_world::{Line, Stage, Stand, World};
use sim_propulsion::{Engine, Orders, Phase, Trip, cold};

const COUNT: SimTime = SimTime::from_millis(10_000);
const WATER_ON: SimTime = SimTime::from_millis(-8_000);
const IGNITER_ON: SimTime = SimTime::from_millis(-500);
const PURGE_ON: SimTime = SimTime::from_millis(3_000);
const RESULT: SimTime = SimTime::from_millis(5_000);
const PURGE_OFF: SimTime = SimTime::from_millis(7_000);
const WATER_OFF: SimTime = SimTime::from_millis(8_000);
const SAFE: SimTime = SimTime::from_millis(12_000);

/// What the sequence asks of the stand for one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandOrders {
    pub engine: Orders,
    pub pressurize: bool,
    pub deluge: bool,
    pub load: bool,
}

pub fn since(now: SimTime, then: SimTime) -> SimTime {
    SimTime(now.0 - then.0)
}

/// Orders for the step that starts now.
pub fn orders(world: &World) -> StandOrders {
    let now = world.clock;
    let stand = &world.stand;
    let mut o = StandOrders { engine: Orders::default(), pressurize: false, deluge: stand.deluge_by_hand, load: false };
    match stand.stage {
        Stage::Safe => o.load = true,
        Stage::Armed => {
            o.pressurize = true;
            o.engine.chill = true;
        }
        Stage::Count { t_zero } => {
            let t = since(now, t_zero);
            o.pressurize = true;
            o.engine.chill = true;
            o.engine.igniter = t >= IGNITER_ON;
            o.deluge |= t >= WATER_ON;
        }
        Stage::Firing { .. } => {
            o.pressurize = true;
            o.deluge = true;
            o.engine.run = true;
            o.engine.igniter = stand.engine.phase != Phase::Mainstage;
        }
        Stage::Stopping { since: cutoff, .. } => {
            let t = since(now, cutoff);
            o.pressurize = stand.engine.valves != [0.0; 2];
            o.deluge = true;
            o.engine.purge = t >= PURGE_ON;
        }
        Stage::Cooldown { since: cutoff } => o.deluge |= since(now, cutoff) < WATER_OFF,
    }
    o
}

/// Carries out the commands due now.
pub fn deliver(world: &mut World, engine: &Engine) {
    while let Some((&key, &cmd)) = world.waiting.first_key_value() {
        if key.0 > world.clock {
            break;
        }
        world.waiting.remove(&key);
        if let Err(why) = carry_out(world, engine, cmd) {
            world.log(EventKind::Refused { cmd, why });
        }
    }
}

pub fn may_arm(world: &World) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Safe => Ok(()),
        Stage::Armed => Err(Refusal::AlreadyArmed),
        busy => Err(why_busy(busy)),
    }
}

fn why_busy(stage: Stage) -> Refusal {
    match stage {
        Stage::Safe | Stage::Armed => Refusal::NotArmed,
        Stage::Count { .. } => Refusal::CountRunning,
        Stage::Firing { .. } => Refusal::EngineRunning,
        Stage::Stopping { .. } | Stage::Cooldown { .. } => Refusal::StandNotSafe,
    }
}

pub fn may_fire(world: &World, engine: &Engine) -> Result<(), Refusal> {
    let stand = &world.stand;
    if stand.stage != Stage::Armed {
        return Err(why_busy(stand.stage));
    }
    if !cold(stand.engine.pump_temperature) {
        return Err(Refusal::PumpNotChilled);
    }
    let flow = engine.rated.flow;
    let needed = |rate: f64| 1.05 * rate * stand.planned_seconds;
    let usable = stand.usable();
    if needed(flow[0]) > usable[0] || needed(flow[1]) > usable[1] || needed(engine.rated.peroxide_flow) > stand.peroxide {
        return Err(Refusal::NotEnoughPropellant);
    }
    let up = |i: usize| Stand::TANKS[i].pressure(&stand.tanks[i]) > 0.97 * Stand::TANKS[i].flight_pressure;
    if up(0) && up(1) { Ok(()) } else { Err(Refusal::TanksNotPressurized) }
}

pub fn may_shut_down(world: &World) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Armed | Stage::Count { .. } | Stage::Firing { .. } => Ok(()),
        _ => Err(Refusal::NothingToStop),
    }
}

fn carry_out(world: &mut World, engine: &Engine, cmd: Command) -> Result<(), Refusal> {
    match cmd {
        Command::Attend(id) => world.attended = Some(id),
        Command::Arm { seconds } => {
            may_arm(world)?;
            world.stand.stage = Stage::Armed;
            world.stand.planned_seconds = seconds;
            world.stand.last_clock = None;
            world.log(EventKind::Armed);
            world.say(Line::StandClear);
        }
        Command::Fire => {
            may_fire(world, engine)?;
            world.stand.stage = Stage::Count { t_zero: world.clock.plus_ticks(COUNT.0) };
            world.log(EventKind::CountStarted);
        }
        Command::Shutdown => {
            may_shut_down(world)?;
            stop(world, CutoffCause::Commanded);
        }
        Command::SetFloodlights(b) => world.stand.floodlights = b,
        Command::SetDeluge(on) => {
            if !on && matches!(world.stand.stage, Stage::Count { .. } | Stage::Firing { .. } | Stage::Stopping { .. }) {
                return Err(Refusal::DelugeNeeded);
            }
            world.stand.deluge_by_hand = on;
        }
    }
    Ok(())
}

/// Cuts off a burning engine, or stands down before the valves have opened.
fn stop(world: &mut World, cause: CutoffCause) {
    let now = world.clock;
    if let Stage::Firing { t_zero } = world.stand.stage {
        world.stand.last_clock = Some(since(now, t_zero).seconds());
        world.stand.stage = Stage::Stopping { since: now, cause };
        world.log(EventKind::Cutoff(cause));
    } else {
        world.stand.stage = Stage::Safe;
        world.log(EventKind::StoodDown);
        world.say(Line::Stopped);
    }
}

fn cause_of(trip: Trip) -> CutoffCause {
    match trip {
        Trip::NoIgnition => CutoffCause::NoIgnition,
        Trip::SlowStart => CutoffCause::SlowStart,
        Trip::ChamberPressureHigh => CutoffCause::ChamberPressureHigh,
        Trip::ChamberPressureLow => CutoffCause::ChamberPressureLow,
        Trip::WallTooHot => CutoffCause::WallTooHot,
        Trip::PropellantLow => CutoffCause::PropellantLow,
    }
}

/// Moves the sequence on after a step, and notes what happened in it.
pub fn follow(world: &mut World) {
    match world.stand.stage {
        Stage::Safe | Stage::Armed => {}
        Stage::Count { t_zero } => count(world, since(world.clock, t_zero)),
        Stage::Firing { t_zero } => fire(world, since(world.clock, t_zero)),
        Stage::Stopping { since: cutoff, cause } => wind_down(world, since(world.clock, cutoff), cutoff, cause),
        Stage::Cooldown { since: cutoff } => {
            let t = since(world.clock, cutoff);
            if t == WATER_OFF {
                world.log(EventKind::DelugeOff);
            }
            if t >= SAFE && world.stand.engine.phase == Phase::Ready {
                world.stand.stage = Stage::Safe;
                world.log(EventKind::StandSafe);
            }
        }
    }
}

fn count(world: &mut World, t: SimTime) {
    if t == WATER_ON {
        world.log(EventKind::DelugeOn);
        world.say(Line::RecordersOn);
    }
    for n in 1..=3 {
        if t == SimTime::from_millis(-1000 * n) {
            world.say(Line::Number(n as u8));
        }
    }
    if t == IGNITER_ON {
        world.log(EventKind::IgniterLit);
    }
    if t >= SimTime::ZERO {
        world.stand.stage = Stage::Firing { t_zero: SimTime(world.clock.0 - t.0) };
        world.stand.tests += 1;
        world.stand.mainstage_seconds = 0.0;
        world.log(EventKind::MainValvesOpen);
    }
}

fn fire(world: &mut World, t: SimTime) {
    let already = |world: &World, kind: EventKind| world.events.iter().rev().take_while(|e| e.kind != EventKind::MainValvesOpen).any(|e| e.kind == kind);
    if world.stand.engine.lit() && !already(world, EventKind::ChamberLit) {
        world.log(EventKind::ChamberLit);
        world.say(Line::Ignition);
    }
    if world.stand.engine.phase == Phase::Mainstage && !already(world, EventKind::Mainstage) {
        world.log(EventKind::Mainstage);
        world.say(Line::Mainstage);
    }
    if let (Phase::Shutdown, Some(trip)) = (world.stand.engine.phase, world.stand.engine.trip) {
        stop(world, cause_of(trip));
    } else if t.seconds() >= world.stand.planned_seconds {
        stop(world, CutoffCause::PlannedDuration);
    }
}

fn wind_down(world: &mut World, t: SimTime, cutoff: SimTime, cause: CutoffCause) {
    let shut = world.stand.engine.valves == [0.0; 2];
    if shut && !world.events.iter().rev().take_while(|e| e.at >= cutoff).any(|e| e.kind == EventKind::ValvesClosed) {
        world.log(EventKind::ValvesClosed);
        world.say(Line::Shutdown);
    }
    if t == PURGE_ON {
        world.log(EventKind::PurgeStarted);
    }
    if t == RESULT {
        let seconds = helio_math::floor(world.stand.last_clock.unwrap_or(0.0) + 0.5) as u32;
        let asked = matches!(cause, CutoffCause::Commanded | CutoffCause::PlannedDuration);
        world.say(Line::Result { seconds, cause, good: asked && world.stand.mainstage_seconds > 0.0 });
    }
    if t >= PURGE_OFF {
        world.stand.stage = Stage::Cooldown { since: cutoff };
    }
}
