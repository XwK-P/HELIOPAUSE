//! What things are called for good. An id is counted up in its campaign and never used twice.

use helio_math::digest::Digest;
use helio_math::state::Hashed;

macro_rules! ids {
    ($($(#[$about:meta])* $name:ident,)*) => {
        $(
            $(#[$about])*
            #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct $name(pub u64);

            impl Hashed for $name {
                fn walk(&self, d: &mut Digest) {
                    d.word(self.0);
                }
            }
        )*
    };
}

ids! {
    /// Of anything that things happen to: a unit, a vehicle, a Site, a person or a block. A part with a serial number of its
    /// own is an object.
    ObjectId,
    /// The place of an event in the log. A cause has a smaller one than what it caused.
    EventId,
    /// A test or a flight.
    TestId,
    /// A Procedure that runs or ran.
    RunId,
    InquiryId,
    /// Flights Committed as one plan share it.
    PlanId,
    /// A job of a crew.
    JobId,
    /// The fingerprint of a definition: a family, a block, a vehicle, a Site or a text.
    DefinitionHash,
    /// The fingerprint of a prediction as it was shown, trace and band (docs/tech/04, section 3).
    BandHash,
    /// The fingerprint of a flight that a job flies ahead of the clock.
    RecordHash,
}

impl BandHash {
    /// No prediction was shown. Only a script or a test may start a firing like this, by a whole `Commit` of its own. The clock then waits
    /// for no band, no reading can leave one (event 42 comes only as `past-rule`), and what is kept of the test has no predicted trace. No
    /// fingerprint is 0.
    pub const NONE: BandHash = BandHash(0);
}
