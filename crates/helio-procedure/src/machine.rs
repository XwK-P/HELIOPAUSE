//! The machine: it runs a module in steps of 10 ms (docs/tech/05, sections 3, 7 and 8).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_command::{Command, GateId, Refusal};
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
    /// The ending asks for it, which writes above the hand ([`crate::Hands::lets_through`]). A run can come to its ending within a
    /// step.
    pub ending: bool,
}

/// What a run knows of the world.
pub trait Host {
    /// The estimate, as an instrument shows it. Nothing while there is no valid reading. (That a part is gone, and its channels with it,
    /// happens to vehicles only, and comes with them.)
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

/// What somebody says at a gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Go {
        /// The control showed "Go past the limit".
        past: bool,
    },
    NoGo,
}

/// What became of it (docs/design/procedures/03, section 3.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answered {
    Go,
    GoPastLimit,
    NoGo,
    /// The gate stays open.
    Refused(Refusal),
}

helio_math::state! {
    /// A text under way.
    #[derive(Clone, Debug)]
    pub struct Run {
        saved pub id: RunId,
        saved pub module: Arc<Module>,
        /// The plan: a value for each `given` line, in their order.
        saved pub given: Vec<Value>,
        saved pub state: State,
        /// What each task remembers.
        saved tasks: Vec<u64>,
        saved claims: Vec<ChannelId>,
        saved latched: Vec<ChannelId>,
        /// Its last order for each channel, also if that was dropped.
        saved ordered: Vec<(ChannelId, Value)>,
    }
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

    /// The answer to the gate at which it waits. Whether the `needs` of the gate hold is asked of the host at this moment.
    pub fn answer(&mut self, gate: GateId, answer: Answer, host: &dyn Host) -> Answered {
        let _ = (gate, answer, host);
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

impl Hashed for State {
    fn walk(&self, d: &mut Digest) {
        match self {
            State::Runs => d.word(1),
            State::AtGate(gate, until) => {
                d.word(2);
                gate.walk(d);
                until.walk(d);
            }
            State::Ending(why) => {
                d.word(3);
                why.walk(d);
            }
            State::Ended(Ended::AtItsEnd) => d.word(4),
            State::Ended(Ended::Stopped(why)) => {
                d.word(5);
                why.walk(d);
            }
            State::Ended(Ended::Aborted(why, line)) => {
                d.word(6);
                why.walk(d);
                line.walk(d);
            }
        }
    }
}
