//! The rows of tests, Calls and Inquiries (docs/design/record, sections 1.3, 2.6 and 5.6). While one is open it stands in the
//! World. When it closes, it is written once to the history and never changed.

use alloc::string::String;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_time::SimTime;

use crate::{Component, Condition, EventId, InquiryId, NameId, ObjectId, PlanId, Quantity, RunId, TestId, Value};

macro_rules! choices {
    ($($(#[$about:meta])* $name:ident { $($(#[$note:meta])* $choice:ident = $number:literal,)* })*) => {
        $(
            $(#[$about])*
            #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
            #[repr(u8)]
            pub enum $name {
                $($(#[$note])* $choice = $number,)*
            }

            impl $name {
                pub const ALL: &[$name] = &[$($name::$choice,)*];

                pub fn from_number(number: u8) -> Option<$name> {
                    $name::ALL.iter().copied().find(|choice| *choice as u8 == number)
                }
            }

            impl Hashed for $name {
                fn walk(&self, d: &mut Digest) {
                    d.word(*self as u64);
                }
            }
        )*
    };
}

choices! {
    /// Of a test.
    TestKind {
        Firing = 1,
        Flight = 2,
        /// A proof load, a leak test and the like.
        Ground = 3,
    }

    /// How a test or a run came out. The numbers are frozen.
    TestResult {
        ReachedItsEnd = 1,
        NoGo = 2,
        StoppedByOrder = 3,
        StoppedByRule = 4,
        Lost = 5,
        WentOnAfterFailure = 6,
        ContactLost = 7,
        /// It touched ground that the installed release doesn't model.
        GroundNotModeled = 8,
        ReplacedByNewOrders = 9,
    }

    /// Who started a run.
    StartedBy {
        Player = 1,
        /// The program, under a certification.
        Certification = 2,
        /// The program, with a waiver.
        Waiver = 3,
    }

    /// What of a unit is used up.
    Counter {
        /// In rated lives.
        Life = 1,
        /// Of a tank.
        Fillings = 2,
        Starts = 3,
    }

    /// What a Call says a number of. The list only grows.
    CallQuantity {
        RunsAt = 1,
        StopsAfter = 2,
        NextGateAfter = 3,
        HighestPoint = 4,
        ComesDownAt = 5,
        CrossesOn = 6,
    }

    /// How an Inquiry was closed.
    ClosedBy {
        Design = 1,
        /// The plan, the Procedure or the hardware's history changed.
        PlanOrHistory = 2,
        Signed = 3,
        /// It went on as part of another one.
        Joined = 4,
    }
}

/// On which scale a Call is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CallKind {
    Value,
    Time,
    Place,
}

impl CallQuantity {
    pub fn id(self) -> &'static str {
        match self {
            CallQuantity::RunsAt => "runs-at",
            CallQuantity::StopsAfter => "stops-after",
            CallQuantity::NextGateAfter => "next-gate-after",
            CallQuantity::HighestPoint => "highest-point",
            CallQuantity::ComesDownAt => "comes-down-at",
            CallQuantity::CrossesOn => "crosses-on",
        }
    }

    pub fn from_id(id: &str) -> Option<CallQuantity> {
        CallQuantity::ALL.iter().copied().find(|quantity| quantity.id() == id)
    }

    pub fn kind(self) -> CallKind {
        match self {
            CallQuantity::RunsAt | CallQuantity::HighestPoint => CallKind::Value,
            CallQuantity::StopsAfter | CallQuantity::NextGateAfter | CallQuantity::CrossesOn => CallKind::Time,
            CallQuantity::ComesDownAt => CallKind::Place,
        }
    }
}

/// What a Call says, or what came of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CallValue {
    /// A pressure or a height in SI units, or a time in seconds.
    Number(f64),
    Date(SimTime),
    /// Latitude and longitude, rad.
    Place([f64; 2]),
}

/// How the outcome of a Call is known (docs/design/record/02-the-call.md, section 2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CallOutcome {
    Measured(CallValue),
    /// The test never got as far.
    NotReached,
    /// No instrument saw it.
    NotObserved,
}

helio_math::state! {
    #[derive(Clone, Debug, PartialEq)]
    pub struct CallRow {
        /// The gate it belongs to, or the warning with which it was offered again.
        saved pub gate: EventId,
        saved pub quantity: CallQuantity,
        saved pub value: CallValue,
        /// Whether the player moved it. Otherwise it says what the plan said.
        saved pub moved: bool,
        saved pub plan: CallValue,
        /// The two edges of the plan's band.
        saved pub band: [CallValue; 2],
        /// Nothing while it is open.
        saved pub outcome: Option<CallOutcome>,
        saved pub when: Option<SimTime>,
    }
}

helio_math::state! {
    /// One part of the article, and what it was on that day.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct UnitUsed {
        /// Such as `engine`.
        saved pub part: NameId,
        saved pub unit: ObjectId,
        saved pub block: ObjectId,
    }
}

helio_math::state! {
    /// What a test took of a unit: the planned rate times the measured seconds.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Used {
        saved pub unit: ObjectId,
        saved pub counter: Counter,
        saved pub amount: f64,
    }
}

helio_math::state! {
    /// Hours of work and days of the calendar.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct Work {
        saved pub hours: f64,
        saved pub days: f64,
    }
}

helio_math::state! {
    /// What a list of tests says beside one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct TestMarks {
        saved pub first: bool,
        saved pub flown_by_hand: bool,
        /// A gate was passed with one of its own limits past.
        saved pub on_an_override: bool,
        saved pub pinned: bool,
        saved pub before_the_campaign: bool,
    }
}

helio_math::state! {
    /// Somebody aboard, and how they were at the end.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Aboard {
        saved pub seat: NameId,
        saved pub person: ObjectId,
        /// The row that says so, if they were hurt or ill or died.
        saved pub harm: Option<EventId>,
        /// Sv.
        saved pub dose: f64,
        /// The highest, in g.
        saved pub load: f64,
    }
}

helio_math::state! {
    /// A test or a flight.
    #[derive(Clone, Debug, PartialEq)]
    pub struct TestRow {
        saved pub id: TestId,
        saved pub kind: TestKind,
        saved pub plan: Option<PlanId>,
        /// In the order in which they began. A firing has one.
        saved pub runs: Vec<RunRow>,
        /// The block of the assembly.
        saved pub article: ObjectId,
        saved pub parts: Vec<UnitUsed>,
        /// The gates it passed, the one that began it first.
        saved pub gates: Vec<EventId>,
        saved pub began: SimTime,
        /// The start command or liftoff, from which its times are counted.
        saved pub started: Option<SimTime>,
        saved pub ended: Option<SimTime>,
        saved pub kept: Option<SimTime>,
        /// Nothing while it runs.
        saved pub result: Option<TestResult>,
        /// The worst first, at most four.
        saved pub outcomes: Vec<EventId>,
        /// For each outcome its free part.
        saved pub free: Vec<EventId>,
        saved pub inquiry: Option<InquiryId>,
        saved pub used: Vec<Used>,
        saved pub charged: Work,
        saved pub marks: TestMarks,
        /// The name of its full record, if it is kept.
        saved pub recording: Option<String>,
        saved pub aboard: Vec<Aboard>,
    }
}

helio_math::state! {
    /// A text that ran, and with what.
    #[derive(Clone, Debug, PartialEq)]
    pub struct TextUsed {
        /// Such as `base.static-fire`.
        saved pub id: String,
        saved pub version: u32,
        /// A value for each `given` line.
        saved pub given: Vec<(NameId, Value)>,
    }
}

helio_math::state! {
    /// The worst that was read of something that has a limit, in one stretch of a run between two gates.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Extreme {
        /// The part, or the line of the Procedure.
        saved pub of: Component,
        /// The line of the Margin Sheet, or the quantity of the reading.
        saved pub quantity: Quantity,
        /// 0 up to the first gate that the run passes on its way.
        saved pub stretch: u32,
        /// Nothing if no reading showed it. It is never filled from the plan.
        saved pub worst: Option<f64>,
        /// As shown at the last gate before.
        saved pub center: Option<f64>,
        saved pub bad_edge: Option<f64>,
    }
}

helio_math::state! {
    /// A Procedure that ran in a test.
    #[derive(Clone, Debug, PartialEq)]
    pub struct RunRow {
        saved pub id: RunId,
        saved pub text: TextUsed,
        saved pub began: SimTime,
        saved pub ended: Option<SimTime>,
        saved pub result: Option<TestResult>,
        saved pub by: StartedBy,
        /// The first control that a person took.
        saved pub taken: Option<EventId>,
        /// What was reached. A condition that no instrument read stands here without a value.
        saved pub conditions: Vec<(Condition, Option<f64>)>,
        saved pub extremes: Vec<Extreme>,
        /// 0 for certified, or the question that said no first. Nothing until its part is taken in, and always nothing at the Stand.
        saved pub verdict: Option<u8>,
    }
}

helio_math::state! {
    /// What was found when an Inquiry closed, as it was shown.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Finding {
        /// The origins and gaps by their events.
        saved pub causes: Vec<EventId>,
        /// The names of the wordings of docs/design/record/04, section 4.8, one for each cause.
        saved pub wording: Vec<String>,
        /// The first sign, the Last Good Moment, and the last gate at which a no-go would have saved it.
        saved pub times: [Option<SimTime>; 3],
    }
}

helio_math::state! {
    #[derive(Clone, Debug, PartialEq)]
    pub struct Closing {
        saved pub event: EventId,
        saved pub by: ClosedBy,
        /// The value that changed, its old and its new state.
        saved pub change: Option<(NameId, Value, Value)>,
    }
}

helio_math::state! {
    #[derive(Clone, Debug, PartialEq)]
    pub struct InquiryRow {
        saved pub id: InquiryId,
        saved pub opened: SimTime,
        saved pub closed: Option<SimTime>,
        /// The first one first.
        saved pub tests: Vec<TestId>,
        /// The outcomes of each test and their free parts.
        saved pub outcomes: Vec<EventId>,
        /// For each outcome, what could have caused its gaps, at most 200 events.
        saved pub listed: Vec<Vec<EventId>>,
        saved pub blocks: Vec<ObjectId>,
        saved pub subsystem: Option<NameId>,
        /// Whether it grounds crewed flight.
        saved pub grounds: bool,
        /// What the player takes to be the cause.
        saved pub taken: Option<EventId>,
        /// What a replica has struck off.
        saved pub struck: Vec<EventId>,
        saved pub finding: Option<Finding>,
        saved pub close: Option<Closing>,
    }
}

impl Hashed for CallValue {
    fn walk(&self, d: &mut Digest) {
        match self {
            CallValue::Number(number) => {
                d.word(1);
                d.number(*number);
            }
            CallValue::Date(date) => {
                d.word(2);
                date.walk(d);
            }
            CallValue::Place(place) => {
                d.word(3);
                d.numbers(place);
            }
        }
    }
}

impl Hashed for CallOutcome {
    fn walk(&self, d: &mut Digest) {
        match self {
            CallOutcome::Measured(value) => {
                d.word(1);
                value.walk(d);
            }
            CallOutcome::NotReached => d.word(2),
            CallOutcome::NotObserved => d.word(3),
        }
    }
}
