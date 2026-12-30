//! What the agency has and what its people do: Sites with their crews, jobs and stores, units and blocks.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_record::{Counter, DefinitionHash, InquiryId, JobId, ObjectId, Phrase, TestId};
use helio_time::SimTime;

#[derive(Clone, Debug, PartialEq)]
pub struct SiteView {
    pub id: ObjectId,
    /// Of its file, such as `base.stand`.
    pub definition: String,
    /// When its stand is free again, if somebody works there.
    pub busy_until: Option<SimTime>,
    /// By the names of the Site file.
    pub crews: Vec<CrewView>,
    pub stores: Vec<StoreView>,
    /// Those that run and those that wait, in the order in which they are done.
    pub jobs: Vec<JobView>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrewView {
    pub name: String,
    pub people: f64,
    /// Of work a day, all of them together.
    pub hours_per_day: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StoreView {
    pub name: String,
    /// kg.
    pub left: f64,
    pub full: f64,
}

/// A job that is booked, or was ordered.
#[derive(Clone, Debug, PartialEq)]
pub struct JobView {
    pub id: JobId,
    /// By the name of the Site file, such as `check_out`.
    pub job: String,
    pub crew: String,
    /// The one that booked it.
    pub test: Option<TestId>,
    pub unit: Option<ObjectId>,
    pub hours: f64,
    pub begins: SimTime,
    pub ends: SimTime,
    /// It runs now.
    pub begun: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnitView {
    pub id: ObjectId,
    pub block: ObjectId,
    /// Its number in the family.
    pub serial: u32,
    pub name: Option<String>,
    /// From 1, which is A, to 4.
    pub level: u8,
    pub state: UnitState,
    /// Rated amounts: what is used and what there is.
    pub used: Vec<(Counter, f64, f64)>,
    /// How many tests it was in.
    pub tests: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitState {
    InWork,
    OnHand,
    Mounted,
    /// A count waits for it, or it is in a test.
    InUse,
    Lost,
    Scrapped,
}

/// A design that was built, or a vehicle.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockView {
    pub id: ObjectId,
    /// Such as `base.tank`, and `vehicle` for an assembly of parts, like the supplied one on the stand. A `Count` takes its design
    /// from there.
    pub family: String,
    /// Its number in the family.
    pub number: u32,
    pub hash: DefinitionHash,
    /// Its text, which the Bench opens.
    pub text: Arc<str>,
    pub from: Option<ObjectId>,
    /// Inquiries that are open on it, with the subsystem, and whether they ground it for crews.
    pub inquiries: Vec<(InquiryId, String, bool)>,
    /// What stands beside it wherever it is offered.
    pub notes: Vec<Phrase>,
}
