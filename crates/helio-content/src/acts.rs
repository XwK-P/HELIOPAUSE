//! What the player does on the screen and the core never hears of (docs/design/procedures/04, section 4.12, and
//! docs/design/teaching/02, section 2.3). The guided steps wait for these acts, and a sitting with players writes them down.

use alloc::string::String;

use helio_record::{CallQuantity, CallValue, ChannelId, DefinitionHash, EventId, ObjectId, TestId, Value};
use helio_shape::console::Wording;

use crate::Happens;

/// A place or a view that somebody can go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Spot {
    ObservationPoint,
    /// The engine from close by.
    Engine,
    Console,
    /// A gauge on the stand, which is read by eye.
    Gauge,
    Bench,
    Record,
    Manifest,
}

impl Spot {
    pub const ALL: [Spot; 7] = [Spot::ObservationPoint, Spot::Engine, Spot::Console, Spot::Gauge, Spot::Bench, Spot::Record, Spot::Manifest];

    pub fn id(self) -> &'static str {
        match self {
            Spot::ObservationPoint => "observation-point",
            Spot::Engine => "engine",
            Spot::Console => "console",
            Spot::Gauge => "gauge",
            Spot::Bench => "bench",
            Spot::Record => "record",
            Spot::Manifest => "manifest",
        }
    }

    pub fn from_id(id: &str) -> Option<Spot> {
        Spot::ALL.into_iter().find(|spot| spot.id() == id)
    }
}

/// What a value belongs to that was changed on the Bench.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    /// Of a design, by the part and the name.
    Design { part: String, name: String },
    /// A `given` line.
    Plan(String),
    /// A line of the Procedure, by its number.
    Line(u32),
}

/// What somebody can select or ask about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Thing {
    Channel(ChannelId),
    Call,
    /// A line of the Margin Sheet, such as `engine.throat-wall`.
    Line(String),
    /// Of the glossary, by its name.
    Term(String),
    /// A guided step, by its id.
    Step(String),
    /// A control or a mark, by the name that a bracket has for it.
    Mark(String),
}

impl Thing {
    /// As a file of steps names it after `selected`.
    pub fn id(&self) -> &str {
        match self {
            Thing::Channel(channel) => channel.as_str(),
            Thing::Call => "call",
            Thing::Line(id) | Thing::Term(id) | Thing::Step(id) | Thing::Mark(id) => id,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Went(Spot),
    /// "To the stand" on the Bench.
    ToTheStand {
        article: DefinitionHash,
        unit: ObjectId,
    },
    Selected(Thing),
    /// One instrument fills the space.
    CloseUp(ChannelId),
    CallMoved {
        quantity: CallQuantity,
        was: CallValue,
        now: CallValue,
        plan: CallValue,
    },
    /// Of the start, or of the go at a gate.
    GuardLifted {
        gate: bool,
    },
    ResultClosed(TestId),
    ValueChanged {
        what: Changed,
        was: Value,
        now: Value,
    },
    TraceOpened(TestId),
    /// "Why?" on a link, or "Show the whole chain", and how many links are shown now.
    Why {
        test: TestId,
        link: Option<EventId>,
        shown: u32,
    },
    Asked(Thing),
    WordingSet {
        channel: ChannelId,
        wording: Wording,
    },
    StepsHidden,
    StepsShown,
}

impl Act {
    /// The fact that it is for the steps and the log.
    pub fn fact(&self) -> Happens {
        match self {
            Act::Went(_) => Happens::Went,
            Act::ToTheStand { .. } => Happens::ToTheStand,
            Act::Selected(_) => Happens::Selected,
            Act::CloseUp(_) => Happens::CloseUp,
            Act::CallMoved { .. } => Happens::CallMoved,
            Act::GuardLifted { .. } => Happens::GuardLifted,
            Act::ResultClosed(_) => Happens::ResultClosed,
            Act::ValueChanged { .. } => Happens::ValueChanged,
            Act::TraceOpened(_) => Happens::TraceOpened,
            Act::Why { .. } => Happens::Why,
            Act::Asked(_) => Happens::Asked,
            Act::WordingSet { .. } => Happens::WordingSet,
            Act::StepsHidden => Happens::StepsHidden,
            Act::StepsShown => Happens::StepsShown,
        }
    }

    /// What a file of steps names after the fact.
    pub fn thing(&self) -> Option<&str> {
        match self {
            Act::Went(spot) => Some(spot.id()),
            Act::Selected(thing) | Act::Asked(thing) => Some(thing.id()),
            Act::CloseUp(channel) => Some(channel.as_str()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_act_with_a_thing_is_a_fact_with_one() {
        let channel = ChannelId::new("engine.chamber_pc");
        let acts = [Act::Went(Spot::Bench), Act::Selected(Thing::Call), Act::CloseUp(channel), Act::StepsHidden, Act::ResultClosed(TestId(1))];
        for act in acts {
            assert_eq!(act.thing().is_some(), act.fact().has_a_thing(), "{act:?}");
        }
    }
}
