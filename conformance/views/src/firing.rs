//! A test of the engine as the real simulation runs it, moment by moment.

use helio_core::{Command, Runner, Seen, SimTime, SourceId, Stamped, View, World};

/// The order to fire comes 6 s after the simulation starts, and the count takes 10 s.
const COMMAND: f64 = 16.0;

pub struct Firing {
    runner: Runner,
}

impl Firing {
    /// A test planned to run for this many seconds. Times below count from the ignition command.
    pub fn planned(seconds: f64) -> Firing {
        let mut runner = Runner::new(World::night_stand(1));
        for (seq, (ms, cmd)) in [(1000, Command::Arm { seconds }), (6000, Command::Fire)].into_iter().enumerate() {
            let order = Stamped { at: SimTime::from_millis(ms), source: SourceId::PLAYER, seq: seq as u64, cmd };
            runner.apply(order).expect("a planned test is a legal order");
        }
        Firing { runner }
    }

    /// Moves on to `time`, which must not go backward.
    pub fn go_to(&mut self, time: f64) {
        let ms = ((time + COMMAND) * 1000.0).round() as i64; // not a limit: the clock counts whole milliseconds
        self.runner.advance(SimTime::from_millis(ms));
    }

    /// What there is to see and hear now.
    pub fn seen(&self) -> Seen {
        (*self.runner.publish().seen).clone()
    }

    /// What the instruments and the callouts say now.
    pub fn view(&self) -> View {
        (*self.runner.publish().view).clone()
    }

    pub fn runner(&self) -> &Runner {
        &self.runner
    }
}
