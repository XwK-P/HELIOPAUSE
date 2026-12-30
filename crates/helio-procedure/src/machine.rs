//! The machine: it runs a module in steps of 10 ms (docs/tech/05, sections 3, 7 and 8).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_command::{Command, GateId};
use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::{ChannelId, Estimate, RunId, Value};
use helio_time::SimTime;

use crate::Module;

/// What a run may use up in a step of 10 ms, in units of an instruction, and how much of it is kept for limits and the ending.
pub const BUDGET: u32 = 2000;
pub const RESERVED: u32 = 500;

/// Which run ordered something, and at which line of its text. Line 0 is the Commit that began it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cause {
    pub run: RunId,
    pub line: u32,
}

/// What a run knows of the world.
pub trait Host {
    /// The estimate, as an instrument shows it. Nothing for a channel that is gone.
    fn read(&self, channel: &ChannelId) -> Option<Estimate>;
    /// The state of a switch or a contact.
    fn state(&self, channel: &ChannelId) -> Option<Value>;
    /// When the last valid reading was taken.
    fn read_at(&self, channel: &ChannelId) -> Option<SimTime>;
    fn emit(&mut self, command: Command, why: Cause);
    /// A line that is said on the loop.
    fn say(&mut self, words: &str, why: Cause);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Runs,
    /// The answer to this gate is awaited, and until when.
    AtGate(GateId, SimTime),
    /// Its ending runs.
    Ending(String),
    Ended(Ended),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    AtItsEnd,
    /// `stop`, with its words.
    Stopped(String),
    /// `abort`, a limit, a fault, or somebody who stopped the test, with the line at which it stood.
    Aborted(String, u32),
}

/// A text under way.
#[derive(Clone, Debug)]
pub struct Run {
    pub id: RunId,
    pub module: Arc<Module>,
    /// The plan: a value for each `given` line, in their order.
    pub given: Vec<Value>,
    pub state: State,
    /// What each task remembers.
    tasks: Vec<u64>,
    claims: Vec<ChannelId>,
    latched: Vec<ChannelId>,
    /// Its last order for each channel, also if that was dropped.
    ordered: Vec<(ChannelId, Value)>,
}

impl Run {
    pub fn new(id: RunId, module: Arc<Module>, given: Vec<Value>) -> Run {
        Run { id, module, given, state: State::Runs, tasks: Vec::new(), claims: Vec::new(), latched: Vec::new(), ordered: Vec::new() }
    }

    /// Runs what is due at this grid time, with this budget. What it asks for goes to the host.
    pub fn step(&mut self, at: SimTime, host: &mut dyn Host, budget: u32) {
        let _ = (at, host, budget);
        unimplemented!("stand/procedures")
    }

    /// The answer to the gate at which it waits.
    pub fn answer(&mut self, gate: GateId, go: bool) {
        let _ = (gate, go);
        unimplemented!("stand/procedures")
    }

    /// Stops it by its own ending, with these words.
    pub fn abort(&mut self, words: &str) {
        let _ = words;
        unimplemented!("stand/procedures")
    }

    /// The line at which it stands, the innermost first.
    pub fn lines(&self) -> Vec<u32> {
        unimplemented!("stand/procedures")
    }

    /// Where it wants a control to stand.
    pub fn wants(&self, channel: &ChannelId) -> Option<&Value> {
        self.ordered.iter().find(|(ordered, _)| ordered == channel).map(|(_, value)| value)
    }

    /// The channels that it writes.
    pub fn claims(&self) -> &[ChannelId] {
        &self.claims
    }
}

impl Hashed for Run {
    fn walk(&self, d: &mut Digest) {
        let words = |d: &mut Digest, words: &str| d.text(words);
        self.id.walk(d);
        d.word(u64::from_le_bytes(self.module.logic[..8].try_into().unwrap_or_default()));
        self.given.walk(d);
        match &self.state {
            State::Runs => d.word(1),
            State::AtGate(gate, until) => {
                d.word(2);
                gate.walk(d);
                until.walk(d);
            }
            State::Ending(why) => {
                d.word(3);
                words(d, why);
            }
            State::Ended(Ended::AtItsEnd) => d.word(4),
            State::Ended(Ended::Stopped(why)) => {
                d.word(5);
                words(d, why);
            }
            State::Ended(Ended::Aborted(why, line)) => {
                d.word(6);
                words(d, why);
                line.walk(d);
            }
        }
        self.tasks.walk(d);
        self.claims.walk(d);
        self.latched.walk(d);
        self.ordered.walk(d);
    }
}
