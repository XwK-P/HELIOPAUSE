//! What a campaign begins with: the blocks and units of the first day and the firings before it (docs/design/record/06-heritage.md,
//! section 6.7).

use alloc::string::String;
use alloc::vec::Vec;

use helio_record::{TestResult, Value};
use helio_time::SimTime;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Campaign {
    pub begins: SimTime,
    /// By their ids. The order gives them their numbers.
    pub blocks: Vec<String>,
    pub units: Vec<BeforeUnit>,
    pub before: Vec<Fired>,
    /// By their ids.
    pub sites: Vec<String>,
    /// What stands on the stand on the first morning.
    pub article: Option<String>,
}

/// A unit that is there on the first day.
#[derive(Clone, Debug, PartialEq)]
pub struct BeforeUnit {
    pub block: String,
    pub serial: u32,
    /// From 1, which is A, to 4.
    pub level: u8,
    pub built: SimTime,
}

/// A firing before the campaign. What was read in it is drawn from the hidden truth of the campaign that begins, so it isn't here.
#[derive(Clone, Debug, PartialEq)]
pub struct Fired {
    pub at: SimTime,
    pub units: Vec<(String, u32)>,
    pub plan: Vec<(String, Value)>,
    pub result: TestResult,
}
