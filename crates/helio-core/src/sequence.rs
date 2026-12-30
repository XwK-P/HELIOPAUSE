//! The automatic test sequence: what the stand does by itself between the player's commands.
//!
//! Zero is the ignition command (missions/first-static-firing.md, section 1).
//!
//! | Time | What happens |
//! |---|---|
//! | T-10 s | Count starts |
//! | T-8 s | Recorders on |
//! | T-5 s | Water on |
//! | T-3 s | Oxygen vent closes, tanks pressurized |
//! | T-0 | Igniter, and the engine's own start: first flame after 0.31 s |
//! | Cutoff | Turbine and main valves close, which takes 3.2 s |
//! | +6 s | Result |
//! | +6.5 s | Purge, for 2 s |
//! | +10 s | Water off |
//! | +12 s | Safe |

use helio_command::night::{Command, CutoffCause, EventKind, Refusal};
use helio_time::SimTime;
use helio_world::{Line, Stage, Stand, World};
use sim_propulsion::{Engine, EngineState, OXYGEN, Orders, Phase, TAIL_RESERVE, Trip, cold};

const COUNT: SimTime = SimTime::from_millis(10_000);
const RECORDERS_ON: SimTime = SimTime::from_millis(-8_000);
const WATER_ON: SimTime = SimTime::from_millis(-5_000);
const PRESSURIZE: SimTime = SimTime::from_millis(-3_000);
const RESULT: SimTime = SimTime::from_millis(6_000);
/// Late, so that the leftover alcohol has burned at the nozzle first.
const PURGE_ON: SimTime = SimTime::from_millis(6_500);
const PURGE_OFF: SimTime = SimTime::from_millis(8_500);
const WATER_OFF: SimTime = SimTime::from_millis(10_000);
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
        Stage::Armed => o.engine.chill = true,
        Stage::Count { t_zero } => {
            let t = since(now, t_zero);
            o.pressurize = t >= PRESSURIZE;
            o.engine.chill = true;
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
            o.pressurize = stand.engine.main_valves() != [0.0; 2];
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

/// Whether a run of this many seconds may be armed. The tanks only fill while the stand is safe.
pub fn may_arm(world: &World, engine: &Engine, seconds: f64) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Safe => enough(&world.stand, engine, seconds),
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
    enough(stand, engine, stand.planned_seconds)
}

fn enough(stand: &Stand, engine: &Engine, seconds: f64) -> Result<(), Refusal> {
    let flow = engine.rated.flow;
    let needed = |rate: f64| rate * (1.05 * seconds + TAIL_RESERVE);
    let usable = stand.usable();
    if needed(flow[0]) > usable[0] || needed(flow[1]) > usable[1] || needed(engine.rated.peroxide_flow) > stand.peroxide {
        return Err(Refusal::NotEnoughPropellant);
    }
    Ok(())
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
            may_arm(world, engine, seconds)?;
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

/// Cuts off an engine that has its start command, or stands down before that.
fn stop(world: &mut World, cause: CutoffCause) {
    let now = world.clock;
    if let Stage::Firing { t_zero } = world.stand.stage {
        world.stand.last_clock = Some(since(now, t_zero).seconds());
        world.stand.stage = Stage::Stopping { since: now, cause };
        world.log(EventKind::Cutoff(cause));
        world.say(Line::Shutdown);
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

/// Moves the sequence on after a step, and notes what happened in it. `before` is the engine as it was.
/// `watered` is whether the water had been ordered on.
pub fn follow(world: &mut World, before: &EngineState, watered: bool) {
    match world.stand.stage {
        Stage::Safe | Stage::Armed => {}
        Stage::Count { t_zero } => count(world, since(world.clock, t_zero)),
        Stage::Firing { t_zero } => fire(world, before, since(world.clock, t_zero)),
        Stage::Stopping { since: cutoff, cause } => wind_down(world, before, since(world.clock, cutoff), cutoff, cause),
        Stage::Cooldown { since: cutoff } => {
            let t = since(world.clock, cutoff);
            if t >= SAFE && world.stand.engine.phase == Phase::Ready {
                world.stand.stage = Stage::Safe;
                world.log(EventKind::StandSafe);
            }
        }
    }
    let water = orders(world).deluge;
    if water != watered {
        world.log(if water { EventKind::DelugeOn } else { EventKind::DelugeOff });
    }
}

fn count(world: &mut World, t: SimTime) {
    if t == RECORDERS_ON {
        world.say(Line::RecordersOn);
    }
    if t == PRESSURIZE {
        world.log(EventKind::TanksPressurized);
    }
    for n in 1..=3 {
        if t == SimTime::from_millis(-1000 * n) {
            world.say(Line::Number(n as u8));
        }
    }
    if t >= SimTime::ZERO {
        world.stand.stage = Stage::Firing { t_zero: SimTime(world.clock.0 - t.0) };
        world.stand.tests += 1;
        world.stand.mainstage_seconds = 0.0;
        world.log(EventKind::IgniterLit);
    }
}

fn fire(world: &mut World, before: &EngineState, t: SimTime) {
    if world.stand.engine.main_valves()[OXYGEN] > 0.0 && before.main_valves()[OXYGEN] == 0.0 {
        world.log(EventKind::MainValvesOpen);
    }
    if world.stand.engine.lit() && !before.lit() {
        world.log(EventKind::ChamberLit);
        world.say(Line::Ignition);
    }
    if world.stand.engine.phase == Phase::Mainstage && before.phase != Phase::Mainstage {
        world.log(EventKind::Mainstage);
        world.say(Line::Mainstage);
    }
    if let (Phase::Shutdown, Some(trip)) = (world.stand.engine.phase, world.stand.engine.trip) {
        stop(world, cause_of(trip));
    } else if t.seconds() >= world.stand.planned_seconds {
        stop(world, CutoffCause::PlannedDuration);
    }
}

fn wind_down(world: &mut World, before: &EngineState, t: SimTime, cutoff: SimTime, cause: CutoffCause) {
    if world.stand.engine.main_valves() == [0.0; 2] && before.main_valves() != [0.0; 2] {
        world.log(EventKind::ValvesClosed);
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
