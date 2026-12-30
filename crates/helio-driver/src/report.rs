//! What is written down when something goes wrong in the core (docs/tech/02, section 16), so that whoever reads it sees the same
//! thing go wrong again.

use std::sync::Arc;

use helio_core::campaign::{SimTime, Stamped, StaticData, World};
use helio_record::ObjectId;

#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    /// The numbers of this object stop being numbers soon after this time. The World stands at the last commit.
    NotANumber { at: SimTime, object: ObjectId },
    /// The program broke off after this time, with these words.
    Crash { after: SimTime, said: String },
}

/// The last World that was kept and everything since. What a test has planted is in that World, because planting keeps a new one.
#[derive(Clone, Debug)]
pub struct Report {
    /// Of the core. Another one may give other numbers.
    pub version: String,
    pub world: World,
    /// From outside the World, since then.
    pub commands: Vec<Stamped>,
    /// The last commit: its time and its hash.
    pub reached: SimTime,
    pub hash: u64,
    pub fault: Fault,
}

impl Report {
    /// Does it again, and gives the World of the last commit and what goes wrong after it. Nothing goes wrong if that has been
    /// mended.
    pub fn again(&self, data: &Arc<StaticData>) -> (World, Option<Fault>) {
        let _ = data;
        unimplemented!("stand/runtime")
    }
}
