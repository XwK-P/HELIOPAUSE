//! What a player asks of the one engine that burns at night. The whole game's commands stand at the head of this crate.

pub use helio_record::night::{Command, CutoffCause, Event, EventKind, LONGEST_TEST, Refusal, StandId, USUAL_TEST};

pub type Stamped = crate::Stamped<Command>;
