//! What a player or a program can ask of the simulation (docs/tech/01, section 4). Drawing, sound and both
//! view crates may not depend on this crate.
//!
//! A click that changes nothing in the World isn't here, such as a page that is opened or a Call that is moved: the `Commit`
//! carries the Call. Going back to a gate isn't either, because no World can undo itself. `helio-driver` does it with the copy
//! that it kept, when a [`Request`] asks for it.
#![no_std]
extern crate alloc;

mod commit;
pub mod night;
mod refusal;
mod request;

pub use commit::{Article, CallMade, Closes, Commit, CommitKind, Count, Definition, Level, Text};
pub use helio_record::{ChannelId, Pace, Value};
pub use refusal::Refusal;
pub use request::{Ask, Asked, Edit, Request, ValueOf};

use alloc::boxed::Box;
use alloc::string::String;

use helio_frames::BodyId;
use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::{EventId, InquiryId, ObjectId, RunId, TestId};
use helio_time::SimTime;

/// Whoever sends commands. Each source numbers its own commands from zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub u32);

impl SourceId {
    pub const PLAYER: SourceId = SourceId(0);
    /// What `helio-driver` does by itself, such as keeping a result before the clock runs faster.
    pub const DRIVER: SourceId = SourceId(1);
}

/// A command and when it takes hold. Times round up to the next 10 ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamped<C = Command> {
    pub at: SimTime,
    pub source: SourceId,
    pub seq: u64,
    pub cmd: C,
}

/// Why `apply` turned a command away at once. These are wrong whatever the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    BadValue,
    UnknownTarget,
    /// Not after the clock.
    TooLate,
    /// Not the source's next number.
    WrongNumber {
        expected: u64,
    },
}

/// The gate of a run, by the line at which it stands in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GateId {
    pub run: RunId,
    pub line: u32,
}

/// One of the four Rules of a campaign (game design 8.1). A new one takes hold for every unit and flight at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    Permanence(bool),
    HardwareSurprises(bool),
    NavigationErrors(bool),
    Pace(Pace),
}

/// All of a player's acts that change something in the World. Whether one is allowed is decided when its time comes. If it isn't,
/// it has no effect, and a [`Refusal`] says why.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Tests use it, and no player ever will: keep a craft's numbers about a body whatever the spheres of influence say, or let
    /// them choose again. It changes no force.
    HoldOrigin {
        craft: ObjectId,
        origin: Option<BodyId>,
    },
    /// Whether objects may be computed as coarsely as the fastest warp needs.
    AllowCampaign(bool),
    /// The player takes a seat or a Console: what they command, and the vehicle or Site from which they do. The delay of light
    /// runs between the two.
    Attend {
        what: ObjectId,
        from: ObjectId,
    },
    /// They leave it. Every control in the hand goes back.
    Leave,
    /// Keep what is attended in steps of 10 ms, as long as the clock runs at 10x or less.
    Hold(ObjectId),
    Release(ObjectId),
    /// What costs hours, days or hardware.
    Commit(Box<Commit>),
    NoGo(GateId),
    /// Stops a run by its own ending.
    AbortRun(RunId),
    /// Puts a control somewhere and, unless it is a verb, takes it into the hand. A verb such as `engine.start` has no value.
    Order {
        channel: ChannelId,
        to: Option<Value>,
    },
    /// Gives a control back to the run.
    ReturnChannel(ChannelId),
    /// Gives back all of a vehicle or a stand.
    ReturnAll(ObjectId),
    /// Every caution and warning that was lit in the picture of this time.
    Acknowledge {
        seen: SimTime,
    },
    /// The result of a test counts from now on, and the way back to its gates closes.
    Keep(TestId),
    /// What the player takes to be the cause: an entry of the second list at a gap, or none.
    TakeAsCause {
        inquiry: InquiryId,
        cause: Option<EventId>,
    },
    SetRule(Rule),
    /// The definitions of another version of a pack, by the hash of all static data.
    AdoptContent(u64),
    /// For everything drawn from now on. It is the first command of a campaign that began at somebody's bookmark.
    NewSeed(u64),
    /// Marks a test, so that its full record is kept.
    Pin {
        test: TestId,
        pinned: bool,
    },
    /// The name that the player gave to something, such as a unit.
    Rename {
        what: ObjectId,
        name: String,
    },
}

impl Command {
    /// The unit, vehicle, stand or craft that it names, if it names one.
    pub fn object(&self) -> Option<ObjectId> {
        match self {
            Command::HoldOrigin { craft: object, .. } | Command::Rename { what: object, .. } | Command::Attend { what: object, .. } => Some(*object),
            Command::Hold(object) | Command::Release(object) | Command::ReturnAll(object) => Some(*object),
            Command::Commit(commit) => commit.object(),
            _ => None,
        }
    }
}

impl Hashed for SourceId {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.0));
    }
}

impl Hashed for GateId {
    fn walk(&self, d: &mut Digest) {
        self.run.walk(d);
        d.word(u64::from(self.line));
    }
}

impl Hashed for Rule {
    fn walk(&self, d: &mut Digest) {
        let (which, how) = match self {
            Rule::Permanence(on) => (1, u64::from(*on)),
            Rule::HardwareSurprises(on) => (2, u64::from(*on)),
            Rule::NavigationErrors(on) => (3, u64::from(*on)),
            Rule::Pace(pace) => (4, *pace as u64),
        };
        d.word(which);
        d.word(how);
    }
}

impl Command {
    /// The number of a kind never changes, or a World that was saved while one waited would get another hash.
    fn number(&self) -> u64 {
        match self {
            Command::HoldOrigin { .. } => 1,
            Command::AllowCampaign(_) => 2,
            Command::Attend { .. } => 3,
            Command::Leave => 4,
            Command::Hold(_) => 5,
            Command::Release(_) => 6,
            Command::Commit(_) => 7,
            Command::NoGo(_) => 8,
            Command::AbortRun(_) => 9,
            Command::Order { .. } => 10,
            Command::ReturnChannel(_) => 11,
            Command::ReturnAll(_) => 12,
            Command::Acknowledge { .. } => 13,
            Command::Keep(_) => 14,
            Command::TakeAsCause { .. } => 15,
            Command::SetRule(_) => 16,
            Command::AdoptContent(_) => 17,
            Command::NewSeed(_) => 18,
            Command::Pin { .. } => 19,
            Command::Rename { .. } => 20,
        }
    }
}

impl Hashed for Command {
    fn walk(&self, d: &mut Digest) {
        d.word(self.number());
        match self {
            Command::HoldOrigin { craft, origin } => {
                craft.walk(d);
                origin.walk(d);
            }
            Command::AllowCampaign(allow) => allow.walk(d),
            Command::Attend { what, from } => {
                what.walk(d);
                from.walk(d);
            }
            Command::Leave => {}
            Command::Hold(what) | Command::Release(what) | Command::ReturnAll(what) => what.walk(d),
            Command::Commit(commit) => commit.walk(d),
            Command::NoGo(gate) => gate.walk(d),
            Command::AbortRun(run) => run.walk(d),
            Command::Order { channel, to } => {
                channel.walk(d);
                to.walk(d);
            }
            Command::ReturnChannel(channel) => channel.walk(d),
            Command::Acknowledge { seen } => seen.walk(d),
            Command::Keep(test) => test.walk(d),
            Command::TakeAsCause { inquiry, cause } => {
                inquiry.walk(d);
                cause.walk(d);
            }
            Command::SetRule(rule) => rule.walk(d),
            Command::AdoptContent(hash) => hash.walk(d),
            Command::NewSeed(seed) => seed.walk(d),
            Command::Pin { test, pinned } => {
                test.walk(d);
                pinned.walk(d);
            }
            Command::Rename { what, name } => {
                what.walk(d);
                name.walk(d);
            }
        }
    }
}
