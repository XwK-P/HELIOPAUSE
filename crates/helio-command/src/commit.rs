//! The Commit: what costs hours, days or hardware (docs/design/procedures/03 and 04, section 4.12). It carries what the player had
//! in view, so a campaign that is played again from its commands gets the same rows.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::{BandHash, CallQuantity, CallValue, DefinitionHash, Finding, InquiryId, ObjectId, Value};

use crate::GateId;

/// The whole text of a block, a vehicle or a Procedure and its fingerprint. A Commit never points to a draft, which could be edited
/// later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    pub hash: DefinitionHash,
    pub text: Arc<str>,
}

/// Which text runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Text {
    /// One that the World has, such as `base.static-fire`.
    Known { id: String, version: u32 },
    /// One that the player has changed. The Commit makes the next version of it.
    New { id: String, lines: Arc<str> },
}

/// What stands on the stand, and which units.
#[derive(Clone, Debug, PartialEq)]
pub struct Article {
    pub design: Definition,
    /// By the names that the design has for its parts, such as `engine`.
    pub units: Vec<(String, ObjectId)>,
}

/// A Call as it stood at the go. Moving it before that sends nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallMade {
    pub quantity: CallQuantity,
    pub value: CallValue,
    /// Whether the player moved it.
    pub moved: bool,
}

/// What the Commit that starts a count fixes.
#[derive(Clone, Debug, PartialEq)]
pub struct Count {
    pub stand: ObjectId,
    pub article: Article,
    pub text: Text,
    /// A value for each `given` line, by its name.
    pub given: Vec<(String, Value)>,
    /// The prediction that was shown, trace and band. [`BandHash::NONE`] if none was, which a screen never sends.
    pub prediction: BandHash,
    /// Only if the text has no gate that would take it.
    pub call: Option<CallMade>,
}

/// How carefully a unit is built (docs/design/articles/01, section 1.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Level {
    A = 1,
    B = 2,
    #[default]
    C = 3,
    D = 4,
}

/// An Inquiry that this Commit answers. The player saw the line and left it set.
#[derive(Clone, Debug, PartialEq)]
pub struct Closes {
    pub inquiry: InquiryId,
    /// As it was shown.
    pub finding: Finding,
    /// The value that is another one now, with its old and its new state.
    pub change: Option<(String, Value, Value)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CommitKind {
    /// "Start the count".
    Count(Count),
    /// The go at an open gate.
    Go {
        gate: GateId,
        /// The control showed "Go past the limit".
        past: bool,
        /// As in [`Count`].
        prediction: BandHash,
        call: Option<CallMade>,
    },
    /// Units of a design, which becomes a block if it isn't one yet.
    Build { site: ObjectId, design: Definition, level: Level, count: u32 },
    /// A finished unit gets the sensors of this design, which differs from its own in nothing else.
    FitSensors { unit: ObjectId, design: Definition },
    /// "The cause is understood and accepted." It does nothing but close an Inquiry.
    Sign,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Commit {
    pub kind: CommitKind,
    pub closes: Vec<Closes>,
}

impl Commit {
    /// The stand, the Site or the unit that it is about.
    pub fn object(&self) -> Option<ObjectId> {
        match &self.kind {
            CommitKind::Count(count) => Some(count.stand),
            CommitKind::Build { site: object, .. } | CommitKind::FitSensors { unit: object, .. } => Some(*object),
            CommitKind::Go { .. } | CommitKind::Sign => None,
        }
    }
}

impl From<CommitKind> for Commit {
    fn from(kind: CommitKind) -> Commit {
        Commit { kind, closes: Vec::new() }
    }
}

impl Hashed for Definition {
    /// The hash stands for the text.
    fn walk(&self, d: &mut Digest) {
        self.hash.walk(d);
    }
}

impl Hashed for Text {
    fn walk(&self, d: &mut Digest) {
        match self {
            Text::Known { id, version } => {
                d.word(1);
                id.walk(d);
                version.walk(d);
            }
            Text::New { id, lines } => {
                d.word(2);
                id.walk(d);
                d.text(lines);
            }
        }
    }
}

impl Hashed for CallMade {
    fn walk(&self, d: &mut Digest) {
        self.quantity.walk(d);
        self.value.walk(d);
        self.moved.walk(d);
    }
}

impl Hashed for Count {
    fn walk(&self, d: &mut Digest) {
        self.stand.walk(d);
        self.article.design.walk(d);
        self.article.units.walk(d);
        self.text.walk(d);
        self.given.walk(d);
        self.prediction.walk(d);
        self.call.walk(d);
    }
}

impl Hashed for Closes {
    fn walk(&self, d: &mut Digest) {
        self.inquiry.walk(d);
        self.finding.walk(d);
        self.change.walk(d);
    }
}

impl Hashed for Commit {
    fn walk(&self, d: &mut Digest) {
        match &self.kind {
            CommitKind::Count(count) => {
                d.word(1);
                count.walk(d);
            }
            CommitKind::Go { gate, past, prediction, call } => {
                d.word(2);
                gate.walk(d);
                past.walk(d);
                prediction.walk(d);
                call.walk(d);
            }
            CommitKind::Build { site, design, level, count } => {
                d.word(3);
                site.walk(d);
                design.walk(d);
                d.word(*level as u64);
                count.walk(d);
            }
            CommitKind::FitSensors { unit, design } => {
                d.word(4);
                unit.walk(d);
                design.walk(d);
            }
            CommitKind::Sign => d.word(5),
        }
        self.closes.walk(d);
    }
}
