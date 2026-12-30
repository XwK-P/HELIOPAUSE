//! What led to what (docs/design/record/03-the-log.md, section 3.5).

use helio_math::digest::Digest;
use helio_math::state::Hashed;

use crate::{Event, EventId, Kind, Lasting, What};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum LinkKind {
    Caused = 1,
    Enabled = 2,
    /// One of several that add up.
    Contributed = 3,
    Commanded = 4,
    Observed = 5,
    /// From the row that ends a state to the one that began it. No walk back follows it.
    Ends = 6,
}

impl LinkKind {
    pub const ALL: [LinkKind; 6] = [LinkKind::Caused, LinkKind::Enabled, LinkKind::Contributed, LinkKind::Commanded, LinkKind::Observed, LinkKind::Ends];

    pub fn id(self) -> &'static str {
        match self {
            LinkKind::Caused => "caused",
            LinkKind::Enabled => "enabled",
            LinkKind::Contributed => "contributed",
            LinkKind::Commanded => "commanded",
            LinkKind::Observed => "observed",
            LinkKind::Ends => "ends",
        }
    }
}

helio_math::state! {
    /// A cause of the event that holds this.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Link {
        saved pub parent: EventId,
        saved pub kind: LinkKind,
        /// What part of the change came from there, as [`shares`](crate::shares) gives it: 0 for a cause at its reference, and less for
        /// one that worked against it. Where the comparison is only yes or no, each cause has an equal part. Nothing where nothing was
        /// compared, such as for what an observation observes. The walk follows such a link as if it had the whole.
        saved pub share: Option<f64>,
        /// The parent is the latest of several, "earlier use".
        saved pub stands_for_several: bool,
    }
}

impl Link {
    pub fn new(parent: EventId, kind: LinkKind) -> Link {
        Link { parent, kind, share: None, stands_for_several: false }
    }
}

/// Types as bits, the first one lowest.
type Set = u64;

const fn types(first: u8, last: u8) -> Set {
    (u64::MAX >> (63 - (last - first))) << (first - 1)
}

const fn one(kind: Kind) -> Set {
    types(kind as u8, kind as u8)
}

/// Engines, tanks and what leaks.
const P: Set = types(1, 9);
/// Structure, separation and entry.
const S: Set = types(10, 16);
/// Control, computers, sensors and navigation.
const C: Set = types(17, 21);
/// Power and heat.
const W: Set = types(22, 25);
/// Cabin, other parts and people.
const L: Set = types(26, 31);
/// Weather and space.
const E: Set = types(36, 39);
/// Contact.
const K: Set = one(Kind::Contact);
/// Orders, phases and decisions.
const O: Set = one(Kind::Command) | one(Kind::Abort) | one(Kind::Phase) | one(Kind::Decision);
/// Ground work, the build of the unit included.
const G: Set = one(Kind::GroundWork);
/// What nearly every failure of hardware may come from.
const HARDWARE: Set = P | S | C | W | one(Kind::PartFailed) | one(Kind::Slip) | E | K | O | G;

/// The types that may have led to one of this type.
const fn parents(child: Kind) -> Set {
    use Kind::*;
    match child {
        LeakOrFire => HARDWARE | one(CabinAir),
        Control => HARDWARE | types(28, 31),
        CabinPressure | CabinAir | PartFailed => HARDWARE | types(26, 28),
        CrewLimit | Health | Slip => HARDWARE | L,
        Command => types(31, 35) | one(Signal) | one(BandLeft) | one(Decision) | one(Observation),
        Gate => one(Gate) | one(Phase) | one(BandLeft) | one(Decision) | one(Observation),
        Abort => one(Command) | one(Gate) | one(BandLeft) | one(GroundWork) | one(Observation),
        Phase => P | S | C | W | L | K | O | one(Gate) | one(SpaceWeather) | one(Signal),
        Weather | SpaceWeather => 0,
        Lightning => O,
        ParticleHit => P | S | K,
        Contact => P | S | C | W | L | E | K | O,
        Signal => P | S | C | W | one(PartFailed) | one(Phase) | one(SpaceWeather) | K | O,
        BandLeft => types(1, 46) & !(one(BandLeft) | one(Observation)),
        GroundWork => types(32, 33) | one(Phase) | types(43, 45),
        Decision => types(32, 33) | types(42, 45),
        Observation => types(1, 46),
        Person => types(29, 30) | one(Phase) | types(43, 44) | one(Person),
        _ => HARDWARE,
    }
}

/// Whether an event of the one type may have led to one of the other. Of the links that the log may hold this is the table of
/// types alone. [`refused`] asks everything.
pub fn may_cause(parent: Kind, child: Kind) -> bool {
    parents(child) & one(parent) != 0
}

/// Whether both rows tell of the same state, and not of the same trouble with another unit or another quantity (section 3.6). A row
/// of another type names its own part, such as the pump whose failure ends the ringing of a chamber. So then only the unit is
/// compared.
fn of_one_state(began: &Event, ends: &Event) -> bool {
    let of_a_quantity = matches!(began.what.begins(), Some(Lasting::LimitPassed | Lasting::OutsideBand));
    let same = began.component == ends.component && (!of_a_quantity || began.quantity == ends.quantity);
    began.object == ends.object && (same || began.kind() != ends.kind())
}

/// Why the log may not hold this link, or nothing if it may. A build for testing asks it of every link that is written.
pub fn refused(link: &Link, parent: &Event, child: &Event) -> Option<&'static str> {
    if link.parent != parent.id || parent.id >= child.id {
        return Some("a parent has a smaller id than its child");
    }
    match link.kind {
        LinkKind::Ends if !child.what.ends(parent.what) => Some("only the row that ends a state points to the one that began it"),
        LinkKind::Ends if !of_one_state(parent, child) => Some("it ends a state of something else"),
        LinkKind::Ends => None,
        LinkKind::Observed if child.kind() != Kind::Observation => Some("only an observation observes"),
        LinkKind::Observed if parent.kind() == Kind::Observation && child.what != What::ObservationReport => {
            Some("of an observation only its arrival is observed")
        }
        LinkKind::Observed => None,
        _ if child.kind() == Kind::Observation => Some("an observation has no other causes"),
        _ if !may_cause(parent.kind(), child.kind()) => Some("such an event doesn't lead to such a one"),
        _ if parent.what == What::PhaseRegime || child.what == What::PhaseRegime => Some("a regime causes nothing"),
        _ if matches!(parent.what, What::ContactRestedUnmodeled | What::ContactStruckUnmodeled) => Some("a touch on ground without a model causes nothing"),
        _ => None,
    }
}

impl Hashed for LinkKind {
    fn walk(&self, d: &mut Digest) {
        d.word(*self as u64);
    }
}
