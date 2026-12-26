//! What the camera sees: a real simulated firing, or the engine held at one level.

use helio_core::{Command, Runner, SimTime, SourceId, Stamped, World};
use helio_packets::Plume;
use helio_seen::{EngineFx, EnginePhase, Seen, SiteAir, StandFx};

/// Main valves open this long after the simulation starts: armed at 1 s, a ten second count at 6 s.
const T_ZERO: f64 = 16.0;

pub enum Subject {
    /// Seconds are counted from the opening of the main valves.
    Firing(Box<Runner>),
    Held { chamber: f64, rated: Plume },
}

impl Subject {
    pub fn firing(seconds: f64) -> Subject {
        let mut runner = Runner::new(World::night_stand(1));
        for (seq, (ms, cmd)) in [(1000, Command::Arm { seconds }), (6000, Command::Fire)].into_iter().enumerate() {
            let order = Stamped { at: SimTime::from_millis(ms), source: SourceId::PLAYER, seq: seq as u64, cmd };
            runner.apply(order).expect("a planned firing is a legal order");
        }
        Subject::Firing(Box::new(runner))
    }

    pub fn held(chamber: f64) -> Subject {
        Subject::Held { chamber, rated: rated_exhaust() }
    }

    /// The scene `time` seconds after the main valves open. Times must not go backward.
    pub fn at(&mut self, time: f64) -> Seen {
        match self {
            Subject::Firing(runner) => {
                runner.advance(SimTime::from_millis(((time + T_ZERO) * 1000.0) as i64));
                (*runner.publish().seen).clone()
            }
            Subject::Held { chamber, rated } => held(time, *chamber, rated),
        }
    }
}

/// The engine's steady exhaust at rated pressure.
pub fn rated_exhaust() -> Plume {
    Runner::new(World::night_stand(1)).rated_exhaust()
}

fn held(chamber: f64) -> Subject {
        Subject::Held { chamber, rated: rated_exhaust() }
    }

    /// The scene `time` seconds after the main valves open. Times must not go backward.
    pub fn at(&mut self, time: f64) -> Seen {
        match self {
            Subject::Firing(runner) => {
                runner.advance(SimTime::from_millis(((time + T_ZERO) * 1000.0) as i64));
                (*runner.publish().seen).clone()
            }
            Subject::Held { chamber, rated } => held(time, *chamber, rated),
        }
    }
}

/// The engine's steady exhaust, taken from a firing four seconds in.
pub fn rated_exhaust() -> Plume {
    let plume = Subject::firing(14.0).at(4.0).engines[0];
    Plume { exit_pressure: plume.plume.exit_pressure / plume.chamber, ..plume.plume }
}

fn held(time: f64, chamber: f64, rated: &Plume) -> Seen {
    let engine = EngineFx {
        phase: if chamber > 0.0 { EnginePhase::Mainstage } else { EnginePhase::Off },
        chamber,
        shaft_speed: chamber,
        plume: Plume { exit_pressure: rated.exit_pressure * chamber, mass_flow: rated.mass_flow * chamber, thrust: rated.thrust * chamber, ..*rated },
        ..Default::default()
    };
    Seen {
        time: SimTime::from_millis((time * 1000.0) as i64),
        engines: vec![engine],
        stand: StandFx { deluge_flow: 200.0, tank_vent: 0.05, floodlights: 1.0, beacon: true },
        air: SiteAir { pressure: 101_325.0, temperature: 285.0, relative_humidity: 0.6, wind: [0.8, 0.6] },
    }
}
