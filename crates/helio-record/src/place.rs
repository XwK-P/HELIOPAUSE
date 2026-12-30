//! Where the player can be. The view says it, and a request asks for it.

use crate::{ObjectId, TestId};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// Outside, with the camera free.
    #[default]
    World,
    /// Behind the glass of the stand, or in a seat.
    Seat(ObjectId),
    Console(ObjectId),
    Bench,
    Record(PageId),
    Manifest,
}

/// A page of the Record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PageId {
    /// All tests, the latest first.
    #[default]
    Tests,
    Test(TestId),
    Heritage,
    Unit(ObjectId),
    Inquiries,
}
