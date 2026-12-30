//! The four Rules of a campaign (game design 8.1).

use helio_math::digest::Digest;
use helio_math::state::Hashed;

/// How many people the agency has (docs/design/sites/09, section 9.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pace {
    Lean,
    #[default]
    Standard,
    Generous,
}

helio_math::state! {
    /// They hold for every unit and flight at once.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Rules {
        /// No way back to a gate.
        saved pub permanence: bool,
        saved pub hardware_surprises: bool,
        saved pub navigation_errors: bool,
        saved pub pace: Pace,
    }
}

impl Default for Rules {
    /// Those of a new campaign.
    fn default() -> Rules {
        Rules { permanence: false, hardware_surprises: true, navigation_errors: true, pace: Pace::Standard }
    }
}

impl Hashed for Pace {
    fn walk(&self, d: &mut Digest) {
        d.word(*self as u64);
    }
}
