//! One firing of the real simulation, step by step.

use conformance_views::firing::Firing;
use helio_seen::{EnginePhase, Seen};

/// Steps of the simulation in a second.
pub const STEPS: usize = 100;
/// Seconds before the ignition command at which a trace begins.
pub const BEFORE: usize = 10;

/// What was to be seen and heard at every step, from `BEFORE` seconds before the ignition command.
#[derive(Clone)]
pub struct Trace(pub Vec<Seen>);

impl Trace {
    /// A test planned to run for `firing` seconds, recorded until `until` seconds after the ignition command.
    pub fn new(firing: usize, until: usize) -> Trace {
        let mut test = Firing::planned(firing as f64);
        let record = |i: usize| {
            test.go_to(i as f64 / STEPS as f64 - BEFORE as f64);
            test.seen()
        };
        Trace((0..(BEFORE + until) * STEPS).map(record).collect())
    }

    /// The first step at which this is so, if it ever is.
    pub fn first(&self, so: impl Fn(&Seen) -> bool) -> Option<usize> {
        self.0.iter().position(so)
    }

    /// The step of the cutoff command.
    pub fn cutoff(&self) -> usize {
        self.first(|seen| seen.engines[0].phase == EnginePhase::Shutdown).expect("the test ends")
    }

    /// The step at which the first gas leaves the nozzle and burns.
    pub fn first_flame(&self) -> usize {
        self.first(|seen| seen.engines[0].plume.mass_flow != 0.0).expect("the engine lights")
    }

    /// The same night with an engine that stops changing before this step.
    pub fn frozen(&self, step: usize) -> Trace {
        let mut trace = self.clone();
        let engines = self.0[step - 1].engines.clone();
        trace.0[step..].iter_mut().for_each(|seen| seen.engines.clone_from(&engines));
        trace
    }
}

/// Seconds after the ignition command.
pub fn seconds(step: usize) -> f64 {
    step as f64 / STEPS as f64 - BEFORE as f64
}
