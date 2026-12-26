//! The automatic test sequence.

use helio_command::{Command, CutoffCause, EventKind, Refusal};
use helio_time::SimTime;
use helio_world::{Stage, World};

/// Length of the count before the main valves open.
pub const COUNT: SimTime = SimTime::from_millis(10_000);
const STEP: f64 = 0.01;

/// Carries out the commands due now.
pub fn deliver(world: &mut World) {
    while let Some((&key, &cmd)) = world.waiting.first_key_value() {
        if key.0 > world.clock {
            break;
        }
        world.waiting.remove(&key);
        if let Err(why) = carry_out(world, cmd) {
            world.log(EventKind::Refused { cmd, why });
        }
    }
}

pub fn may_arm(world: &World) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Safe => Ok(()),
        Stage::Armed => Err(Refusal::AlreadyArmed),
        Stage::Count { .. } => Err(Refusal::CountRunning),
        Stage::Firing { .. } => Err(Refusal::EngineRunning),
        Stage::Stopping { .. } | Stage::Cooldown { .. } => Err(Refusal::StandNotSafe),
    }
}

pub fn may_fire(world: &World) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Armed => Ok(()),
        Stage::Safe => Err(Refusal::NotArmed),
        Stage::Count { .. } => Err(Refusal::CountRunning),
        Stage::Firing { .. } => Err(Refusal::EngineRunning),
        Stage::Stopping { .. } | Stage::Cooldown { .. } => Err(Refusal::StandNotSafe),
    }
}

pub fn may_shut_down(world: &World) -> Result<(), Refusal> {
    match world.stand.stage {
        Stage::Armed | Stage::Count { .. } | Stage::Firing { .. } => Ok(()),
        _ => Err(Refusal::NothingToStop),
    }
}

fn carry_out(world: &mut World, cmd: Command) -> Result<(), Refusal> {
    match cmd {
        Command::Attend(id) => world.attended = Some(id),
        Command::Arm { seconds } => {
            may_arm(world)?;
            world.stand.stage = Stage::Armed;
            world.stand.planned_seconds = seconds;
            world.log(EventKind::Armed);
        }
        Command::Fire => {
            may_fire(world)?;
            world.stand.stage = Stage::Count { t_zero: world.clock.plus_ticks(COUNT.0) };
            world.log(EventKind::CountStarted);
        }
        Command::Shutdown => {
            may_shut_down(world)?;
            stop(world, CutoffCause::Commanded);
        }
        Command::SetFloodlights(b) => world.stand.floodlights = b,
        Command::SetDeluge(on) => {
            if !on && matches!(world.stand.stage, Stage::Firing { .. }) {
                return Err(Refusal::DelugeNeeded);
            }
            world.stand.deluge_by_hand = on;
        }
    }
    Ok(())
}

fn stop(world: &mut World, cause: CutoffCause) {
    if let Stage::Firing { t_zero, .. } = world.stand.stage {
        world.stand.last_clock = Some(seconds_since(world.clock, t_zero));
        world.stand.stage = Stage::Stopping { since: world.clock };
        world.log(EventKind::Cutoff(cause));
    } else {
        world.stand.stage = Stage::Safe;
        world.log(EventKind::StoodDown);
    }
}

pub fn seconds_since(now: SimTime, then: SimTime) -> f64 {
    SimTime(now.0 - then.0).seconds()
}

/// One 10 ms step of the stand.
pub fn step(world: &mut World) {
    let now = world.clock;
    match world.stand.stage {
        Stage::Count { t_zero } if now >= t_zero => {
            world.stand.stage = Stage::Firing { t_zero, mainstage: false };
            world.stand.tests += 1;
            world.stand.mainstage_seconds = 0.0;
            world.log(EventKind::MainValvesOpen);
        }
        Stage::Firing { t_zero, mainstage } => {
            if !mainstage && world.stand.engine.chamber > 0.9 {
                world.stand.stage = Stage::Firing { t_zero, mainstage: true };
                world.log(EventKind::Mainstage);
            }
            if seconds_since(now, t_zero) >= world.stand.planned_seconds {
                stop(world, CutoffCause::PlannedDuration);
            }
        }
        Stage::Stopping { since } if seconds_since(now, since) > 3.0 => {
            world.stand.stage = Stage::Cooldown { since: now };
        }
        Stage::Cooldown { since } if seconds_since(now, since) > 5.0 => {
            world.stand.stage = Stage::Safe;
            world.log(EventKind::StandSafe);
        }
        _ => {}
    }
    let firing = matches!(world.stand.stage, Stage::Firing { .. });
    let wet = world.stand.deluge_by_hand || !matches!(world.stand.stage, Stage::Safe | Stage::Armed);
    world.stand.engine.step(firing, STEP);
    world.stand.deluge_flow += ((if wet { 400.0 } else { 0.0 }) - world.stand.deluge_flow) * STEP / 1.5;
}
