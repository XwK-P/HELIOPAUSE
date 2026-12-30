//! The pages of the Record (docs/design/record). They are read from the log when somebody opens them, by `helio-driver`.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_record::trace::Trace;
use helio_record::{ChannelId, EventId, InquiryId, InquiryRow, ObjectId, Phrase, TestId, TestRow};
use helio_time::SimTime;

use crate::bench::Narrowed;
use crate::console::{Line, Strip};
use crate::{CallLine, UnitView};

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// All tests, the latest first.
    Tests(Vec<TestLine>),
    Test(Box<TestPage>),
    Heritage(Vec<HeritageOf>),
    Unit(UnitPage),
    /// Open ones first.
    Inquiries(Vec<InquiryPage>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestLine {
    pub test: TestId,
    pub at: SimTime,
    pub words: Phrase,
}

/// The page of a test (section 1.4), from top to bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct TestPage {
    pub row: TestRow,
    /// Nobody has chosen yet whether the result counts.
    pub open: bool,
    pub head: Phrase,
    pub call: Option<CallLine>,
    /// On the strip of time, by time.
    pub marks: Vec<Mark>,
    /// One for each outcome.
    pub traces: Vec<Arc<Trace>>,
    /// What can be done at each end of a trace, by its event.
    pub offers: Vec<(EventId, Vec<Offer>)>,
    pub inquiry: Option<InquiryPage>,
    /// Limits that the plan was past and that no sensor read.
    pub unread: Vec<Phrase>,
    pub taught: Taught,
    pub strips: Vec<Strip>,
    pub lines: Arc<[Line]>,
    /// Readings that the agency doesn't believe.
    pub not_believed: Vec<(ChannelId, Phrase)>,
    pub orders: Vec<OrderLine>,
    /// What the inspection found, with its date.
    pub found: Vec<(SimTime, Phrase)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub at: SimTime,
    pub kind: MarkKind,
    pub event: Option<EventId>,
    pub words: Phrase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MarkKind {
    Start,
    Stop,
    Gate,
    Crossing,
    FirstSign,
    LastGoodMoment,
}

/// A way to go on from an end of a trace (docs/design/record/04, section 4.9). It names a place and a value, and never a better
/// number.
#[derive(Clone, Debug, PartialEq)]
pub enum Offer {
    OpenDraft { block: ObjectId, part: String, value: Option<String> },
    OpenPlan { value: Option<String> },
    OpenText { id: String, version: u32, line: u32 },
    OpenOrders(SimTime),
    OrderUnit(ObjectId),
    InspectOthers { units: Vec<ObjectId>, hours: f64 },
    OpenUnit(ObjectId),
    MountAnother(Vec<ObjectId>),
    OpenGate(EventId),
    FitSensor { channel: ChannelId, units: Vec<ObjectId>, work: helio_record::Work },
    Rehearse(SimTime),
    CloseInquiry(InquiryId),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taught {
    pub this_unit: Vec<Narrowed>,
    pub next_unit: Vec<Narrowed>,
    /// Conditions that were reached for the first time.
    pub reached: Vec<Phrase>,
}

/// An order of the run or of a hand, a guard that was lifted, or a line of the loop.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderLine {
    pub at: SimTime,
    pub by_hand: bool,
    /// Where it stands in the text.
    pub line: Option<u32>,
    pub words: Phrase,
}

/// A family with its blocks, the latest first.
#[derive(Clone, Debug, PartialEq)]
pub struct HeritageOf {
    pub family: String,
    pub blocks: Vec<BlockHeritage>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockHeritage {
    pub block: ObjectId,
    pub subsystems: Vec<SubsystemHeritage>,
    pub figures: Vec<FigureHeritage>,
    pub units: Vec<ObjectId>,
}

/// What the agency believes of a figure of a block, and how it came to believe it.
#[derive(Clone, Debug, PartialEq)]
pub struct FigureHeritage {
    pub figure: String,
    /// Before the first test and now.
    pub band: Narrowed,
    /// Half its width after each test.
    pub after: Vec<(TestId, f64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SubsystemHeritage {
    pub subsystem: String,
    pub proven: Proven,
    pub words: Phrase,
    pub tests: Vec<TestId>,
    /// "Held" and "failed at", each with its unit and its test.
    pub pushed: Vec<Phrase>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Proven {
    Kept,
    Changed,
    Untested,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnitPage {
    pub unit: UnitView,
    pub head: Vec<Phrase>,
    /// Its life, by date.
    pub life: Vec<(SimTime, Option<EventId>, Phrase)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InquiryPage {
    pub row: InquiryRow,
    pub happened: Vec<Phrase>,
    pub finding: Vec<Phrase>,
    pub covers: Vec<Phrase>,
    /// What closes it. The Commits that would do so carry the same line.
    pub closes_by: Vec<Phrase>,
}
