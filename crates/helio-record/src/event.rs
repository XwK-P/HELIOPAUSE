//! A row of the log (docs/design/record/03-the-log.md, section 3.2).

use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_time::SimTime;

use crate::{Component, EventId, Kind, Link, NameId, ObjectId, Quantity, Severity, What};

/// Who drew the limit that a row speaks of. It decides whether the limit may be printed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LimitKind {
    /// A line of the Margin Sheet, a rating or a law of nature. It may always be printed.
    Known = 0,
    /// A gate or a rule of a Procedure. It may always be printed.
    Procedure = 1,
    /// This unit's own, such as the life of its bearing. Only an observation of the part itself may print it.
    OwnToUnit = 2,
    #[default]
    None = 3,
}

/// What a row says of itself besides its numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Flags {
    /// The agency knew it at once, such as an order. Such an event is its own observation.
    pub known_when_made: bool,
    pub automatic: bool,
    pub crewed: bool,
    pub on_ground: bool,
    pub limit: LimitKind,
    /// The row ends a state that another one began.
    pub ends: bool,
    /// The row stands for several.
    pub several: bool,
}

impl Flags {
    /// The byte of the file, bit by bit as the document counts them.
    pub fn byte(self) -> u8 {
        let bits = [self.known_when_made, self.automatic, self.crewed, self.on_ground, false, false, self.ends, self.several];
        bits.iter().zip(0..).fold((self.limit as u8) << 4, |byte, (bit, place)| byte | u8::from(*bit) << place)
    }

    pub fn from_byte(byte: u8) -> Flags {
        let bit = |place: u8| byte >> place & 1 == 1;
        let limit = [LimitKind::Known, LimitKind::Procedure, LimitKind::OwnToUnit, LimitKind::None][usize::from(byte >> 4 & 3)];
        Flags { known_when_made: bit(0), automatic: bit(1), crewed: bit(2), on_ground: bit(3), limit, ends: bit(6), several: bit(7) }
    }
}

helio_math::state! {
    /// Something that happened. **It tells the player nothing by itself:** what a page or a script may read is an observation of it,
    /// which is a later event ([`Kind::Observation`]), or the event if it was known when it was made.
    ///
    /// What `value`, `limit` and `expected` hold, the table of the document says for each type. An empty one is never 0.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Event {
        saved pub id: EventId,
        /// For an observation, when the instrument or the person saw it.
        saved pub at: SimTime,
        saved pub object: ObjectId,
        saved pub component: Option<Component>,
        saved pub what: What,
        saved pub quantity: Option<Quantity>,
        saved pub value: Option<f64>,
        saved pub limit: Option<f64>,
        saved pub expected: Option<f64>,
        saved pub severity: Severity,
        /// How the object was computed. It is never shown.
        saved pub regime: u8,
        saved pub flags: Flags,
        /// Such as the line of a Procedure, a job or a phase.
        saved pub detail: Option<NameId>,
        /// What led to it, the earliest first.
        saved pub causes: Vec<Link>,
    }
}

impl Event {
    /// One with nothing but what every event has. The caller fills in the rest.
    pub fn new(id: EventId, at: SimTime, object: ObjectId, what: What) -> Event {
        Event {
            id,
            at,
            object,
            component: None,
            what,
            quantity: None,
            value: None,
            limit: None,
            expected: None,
            severity: what.severity(),
            regime: 0,
            flags: Flags::default(),
            detail: None,
            causes: Vec::new(),
        }
    }

    pub fn kind(&self) -> Kind {
        self.what.kind()
    }
}

impl Hashed for Flags {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.byte()));
    }
}
