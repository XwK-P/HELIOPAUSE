//! What the simulation tells, and by what names (docs/design/record/03-the-log.md). Whoever writes, shows, saves or judges it uses
//! these types: channels and their values, quantities, conditions, failures, events and their causes, and the rows of tests, Calls
//! and Inquiries.
#![no_std]
extern crate alloc;

mod ask;
mod channel;
mod condition;
mod event;
mod failure;
mod history;
mod ids;
mod lasting;
mod link;
mod names;
pub mod night;
mod phrase;
mod place;
mod proven;
mod quantity;
mod row;
mod rules;
mod shares;
pub mod trace;
mod what;

pub use ask::{Answer, NoAnswer, Question};
pub use channel::{Band, ChannelId, Estimate, Value};
pub use condition::{Condition, Harsher, Scale};
pub use event::{Event, Flags, LimitKind};
pub use failure::Mechanism;
pub use history::{HistoryBatch, SampleBlock};
pub use ids::{BandHash, DefinitionHash, EventId, InquiryId, JobId, ObjectId, PlanId, RecordHash, RunId, TestId};
pub use lasting::Lasting;
pub use link::{Link, LinkKind, may_cause, refused};
pub use names::{Component, Name, NameId, NameKind, Names};
pub use phrase::{Phrase, Said};
pub use place::{PageId, Place};
pub use proven::{Likeness, Proven};
pub use quantity::{Quantity, Unit};
pub use row::{
    Aboard, CallKind, CallOutcome, CallQuantity, CallRow, CallValue, ClosedBy, Closing, Counter, Extreme, Finding, InquiryRow, RunRow, StartedBy, TestKind,
    TestMarks, TestResult, TestRow, TextUsed, UnitUsed, Used, Work,
};
pub use rules::{Pace, Rules};
pub use shares::shares;
pub use what::{Kind, Severity, What};
