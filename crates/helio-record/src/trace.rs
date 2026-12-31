//! The Why trace as the player may see it: what the walk back has found and what can be told of it
//! (docs/design/record/04-the-why-trace.md). The true causes behind a gap are not in it, and nothing here gives away that they are
//! known.

use alloc::string::String;
use alloc::vec::Vec;

use helio_time::{SimDuration, SimTime};

use crate::{ChannelId, Component, EventId, LinkKind, ObjectId, Phrase, Severity, TestId, What};

/// What stands there before anyone looks (section 4.1).
#[derive(Clone, Debug, PartialEq)]
pub struct FreePart {
    pub event: EventId,
    pub unit: ObjectId,
    pub part: Component,
    /// The first observation of it.
    pub at: SimTime,
}

/// How one of the instruments, people or records showed an event.
#[derive(Clone, Debug, PartialEq)]
pub struct Witness {
    /// The observation.
    pub event: EventId,
    pub seen: Seen,
    /// When it was seen, or found.
    pub at: SimTime,
}

/// The kinds of observation. Their numbers are the words of the type `observation`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    /// By a sensor, whose strip stands beside the sentence.
    Reading(ChannelId),
    /// By the people or the camera at the stand.
    BySomebody,
    ByTheCrew,
    OnRecord,
    AtTheInspection,
    /// By a test of another unit.
    ByAReplica,
}

/// One event of the chain.
#[derive(Clone, Debug, PartialEq)]
pub struct TraceEvent {
    pub event: EventId,
    pub what: What,
    pub severity: Severity,
    pub unit: ObjectId,
    pub part: Option<Component>,
    pub at: SimTime,
    pub sentence: Phrase,
    /// The first one is named, the others when the player asks.
    pub witnesses: Vec<Witness>,
    /// Its causes with a share of a tenth or more, the largest first.
    pub causes: Vec<Cause>,
    /// How many smaller ones there are.
    pub smaller: u32,
    /// How a branch ends here. An event may have it beside causes that are shown: a gap for those that nobody saw, or many small
    /// ones. Nothing where the shown causes are all that count.
    pub end: Option<End>,
}

/// A step from an event back to one that led to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cause {
    /// An event of the same trace.
    pub event: EventId,
    pub kind: LinkKind,
    /// Only where the cause is a sum, because it is printed only there (section 4.3).
    pub share: Option<f64>,
}

/// How a branch ends (section 4.5).
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    Origin(Origin, Option<Worth>),
    Gap(Gap),
    /// With the last thing that was reported.
    LostContact {
        at: SimTime,
        last: Option<EventId>,
    },
    ManySmallCauses,
    /// It would have happened with every cause at its reference too.
    AsPlanned,
}

/// Which kind of cause a chain begins with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    Design,
    Build,
    Procedure,
    Command,
    Environment,
    EarlierDamage,
}

/// What flying the test again has shown of an origin (section 4.8).
#[derive(Clone, Debug, PartialEq)]
pub struct Worth {
    pub sentence: Phrase,
}

/// The box "Unknown beyond this point."
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gap {
    pub would_have_shown: Vec<Missing>,
    /// What is on record and able to cause it, in the order of time. Nothing in it ranks them.
    pub candidates: Vec<Candidate>,
    /// There are earlier ones than those.
    pub and_earlier: bool,
}

/// A reading that would have shown more and wasn't there.
#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    /// Nothing for the inspection.
    pub channel: Option<ChannelId>,
    pub why: NotThere,
    /// Hours and days to fit one.
    pub cost: Option<crate::Work>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotThere {
    NotCarried,
    Stopped(SimTime),
    /// The inspection is done on this day.
    ToCome(SimTime),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub event: EventId,
    pub at: SimTime,
    pub sentence: Phrase,
    pub struck: bool,
    /// The player takes it to be the cause.
    pub taken: bool,
}

/// The three times that stand together, and what there was to act in (section 4.7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moments {
    pub first_sign: Option<SimTime>,
    /// With the action that would have worked.
    pub last_good: Option<(SimTime, Phrase)>,
    pub last_gate: Option<(SimTime, String)>,
    pub time_to_act: Option<SimDuration>,
    pub sentences: Vec<Phrase>,
    /// Lessons from before the firing, the latest first.
    pub before: Vec<Phrase>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trace {
    pub test: TestId,
    pub free: Option<FreePart>,
    /// The outcome comes first, and each event stands before its causes. One with two children is here once.
    pub events: Vec<TraceEvent>,
    /// Nothing while the runs that find them are still flying, and for an outcome without a loss.
    pub moments: Option<Moments>,
}

impl Trace {
    pub fn event(&self, id: EventId) -> Option<&TraceEvent> {
        self.events.iter().find(|event| event.event == id)
    }
}
