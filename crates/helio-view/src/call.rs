//! The Call, before and after (docs/design/record/02-the-call.md).

use helio_record::{CallOutcome, CallQuantity, CallValue, Phrase};

/// The Call on the Bench or on a panel. Moving it sends nothing to the core: the go takes along where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct CallPanel {
    pub quantity: CallQuantity,
    /// This is the one that is shown, and the go takes it along. Where a gate offers two, the other one isn't.
    pub shown: bool,
    /// Where it stands before the player moves it.
    pub plan: CallValue,
    /// Where the player has put it. Nothing for one that goes with the plan.
    pub moved: Option<CallValue>,
    /// The two edges of the plan's band.
    pub band: [CallValue; 2],
    /// Between these it can be moved, one step at a time.
    pub range: [CallValue; 2],
    /// In SI units. Nothing for a place, which is moved on a map.
    pub step: Option<f64>,
    /// Once it is given, it can't be moved.
    pub locked: Option<CallValue>,
}

/// The Call and what came of it.
#[derive(Clone, Debug, PartialEq)]
pub struct CallLine {
    pub quantity: CallQuantity,
    pub called: CallValue,
    pub moved: bool,
    pub plan: CallValue,
    pub band: [CallValue; 2],
    /// Nothing while it is open.
    pub outcome: Option<CallOutcome>,
    /// "Called 59.0 s. Stopped after 59.1 s. Gap +0.1 s."
    pub sentence: Phrase,
}
