//! The walk back from what happened to what led to it (docs/design/record/04-the-why-trace.md, and docs/simulation/15, PRE-M10 to
//! PRE-M13). It reads the log and shows of it what somebody or something has seen.
#![no_std]
extern crate alloc;

use alloc::vec::Vec;

use helio_record::trace::{Moments, Trace};
use helio_record::{ChannelId, Event, EventId, Names, ObjectId, TestRow, Work};
use helio_time::{SimDuration, SimTime};

/// What there is to read.
#[derive(Clone, Copy, Debug)]
pub struct Log<'a> {
    /// By their ids.
    pub events: &'a [Event],
    pub names: &'a Names,
    pub test: &'a TestRow,
    /// The channels that had a sensor, by unit.
    pub fitted: &'a [(ObjectId, ChannelId)],
    /// For each unit of the test what it had behind it. One that isn't named had nothing.
    pub earlier: &'a [EarlierUse],
    /// When the inspection of this test will be done. Nothing if it is done, or if there will be none.
    pub inspection: Option<SimTime>,
    /// What it costs to fit one sensor to a finished unit, which is the job `fit_sensor`. Nothing where nobody can.
    pub fit: Option<Work>,
    /// Now. What is seen later isn't in it.
    pub at: SimTime,
}

/// "Earlier use: 12 firings, 360 s in all."
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarlierUse {
    pub unit: ObjectId,
    /// Those before this test in which the engine lit, whatever became of them.
    pub firings: u32,
    /// For how long it ran in all of them together, whatever its throttle.
    pub time: SimDuration,
    /// The event of this line: how the latest of them ended. It stands in the log, and for a tank it may be that of another engine than
    /// the one of this test.
    pub last: EventId,
}

/// Something that the test itself offered to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Action {
    /// "Stop the test", with the Procedure's own ending.
    Stop,
    /// A no go at this gate.
    NoGo(EventId),
    Hold,
}

/// Flies the test again in a copy. `helio-driver` does it, and only this walk may ask.
pub trait Again {
    /// Whether nothing is lost if this begins at this time.
    fn is_saved(&mut self, action: Action, at: SimTime) -> bool;

    /// Whether the same part still fails, with these origins as they were and all others at their reference.
    fn still_fails(&mut self, as_it_was: &[EventId]) -> bool;
}

/// The traces of a test, one for each outcome, the worst first. Without the moments, and without what flying again would show.
pub fn walk(log: &Log) -> Vec<Trace> {
    let _ = log;
    unimplemented!("stand/why")
}

/// Adds the last good moment, the time to act and what each origin was worth.
pub fn fly_again(log: &Log, trace: &mut Trace, again: &mut dyn Again) {
    let _ = (log, trace, again);
    unimplemented!("stand/why")
}

/// The sentences about the time that there was to act in, for three times that are known already (section 4.7). `planned` says
/// that a line on the shown chain was past its limit at a gate.
pub fn time_to_act(first_sign: Option<SimTime>, last_good: Option<SimTime>, reaction: SimDuration, planned: bool) -> Moments {
    let _ = (first_sign, last_good, reaction, planned);
    unimplemented!("stand/why")
}
