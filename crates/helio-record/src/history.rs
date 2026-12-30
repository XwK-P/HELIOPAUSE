//! What leaves the World for the campaign file (docs/tech/04, section 2). No rule ever reads it back.

use alloc::vec::Vec;

use helio_time::SimTime;

use crate::{CallRow, ChannelId, Event, InquiryRow, Name, NameId, ObjectId, TestRow};

/// The thinned trace of one channel over a stretch of time.
#[derive(Clone, Debug, PartialEq)]
pub struct SampleBlock {
    pub object: ObjectId,
    pub channel: ChannelId,
    /// The times go up. A gap in the readings has a time and no value.
    pub samples: Vec<(SimTime, Option<f64>)>,
}

/// What has happened since the last one was taken.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HistoryBatch {
    /// Rows are counted from the start of the campaign, and re-simulating gives the same numbers. So a row that is already in the
    /// file is skipped.
    pub first_row: u64,
    pub events: Vec<Event>,
    /// Closed ones, like the Calls and the Inquiries.
    pub tests: Vec<TestRow>,
    pub calls: Vec<CallRow>,
    pub inquiries: Vec<InquiryRow>,
    pub samples: Vec<SampleBlock>,
    /// The names that these events use for the first time.
    pub names: Vec<(NameId, Name)>,
}
