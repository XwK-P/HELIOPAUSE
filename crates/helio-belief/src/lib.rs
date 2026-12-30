//! What the agency knows (docs/simulation/15-prediction-and-explanation.md, sections 3 and 4): how far a kind of engine and one
//! engine may be from the drawing, and what each test has taught about that. Never what is true.
#![no_std]
extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use helio_content::{Block, Content};
use helio_record::{Answer, Band, DefinitionHash, NoAnswer, ObjectId, Question, TestId};

/// Any model of the document, by its id. docs/tech/10, section 4, lists what each takes and gives.
///
/// # Errors
/// The question names something that this crate doesn't know, or asks for what can't be.
pub fn ask(question: &Question) -> Result<Answer, NoAnswer> {
    let _ = question;
    unimplemented!("stand/bands")
}

/// Everything that the agency has learned of its blocks and units. It is part of the World.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    /// The offsets that are uncertain, in the order of `spread`.
    offsets: Vec<Offset>,
    /// Their most likely values, as logarithms.
    means: Vec<f64>,
    /// How they hang together, row by row.
    spread: Vec<f64>,
    /// What was fired, with whom and how, for Heritage and for "teaches nothing new".
    tested: Vec<Tested>,
}

/// One number that nobody knows exactly.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Offset {
    /// By the names of PRE-M2, such as `thrust`.
    pub parameter: String,
    pub of: OffsetOf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OffsetOf {
    /// Every unit of the block shares it.
    Block(ObjectId),
    Unit(ObjectId),
    /// Every test on this stand shares it.
    Stand(ObjectId),
}

/// A test that was kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Tested {
    pub test: TestId,
    /// Each part's block and unit.
    pub units: Vec<(ObjectId, ObjectId)>,
    /// What was read, by the names of PRE-M3, SI.
    pub read: Vec<(String, f64)>,
    pub lost: bool,
}

/// What is proven of a subsystem (docs/design/record/06-heritage.md, section 6.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Proof {
    pub subsystem: String,
    /// The block that it is the same in. Nothing if no test had it.
    pub from: Option<ObjectId>,
    /// Another block of its family was tested, and this one differs from all of those in it.
    pub changed: bool,
    pub firings: u32,
    pub units: u32,
}

impl Known {
    /// On the first day of a campaign, from the firings before it.
    pub fn first_day(content: &Content) -> Known {
        let _ = content;
        unimplemented!("stand/bands")
    }

    /// A test is kept.
    pub fn learn(&mut self, content: &Content, test: Tested) {
        let _ = (content, test);
        unimplemented!("stand/bands")
    }

    /// How a parameter of PRE-M2 is believed to differ from the drawing: a factor and its band. Without a unit, for the next one.
    pub fn factor(&self, block: &Block, unit: Option<ObjectId>, parameter: &str) -> (f64, Band) {
        let _ = (block, unit, parameter);
        unimplemented!("stand/bands")
    }

    /// For each subsystem of a design what is proven of it.
    pub fn proven(&self, content: &Content, block: &Block, built: &[(ObjectId, DefinitionHash)]) -> Vec<Proof> {
        let _ = (content, block, built);
        unimplemented!("stand/bands")
    }

    pub fn offsets(&self) -> &[Offset] {
        &self.offsets
    }

    pub fn tested(&self) -> &[Tested] {
        &self.tested
    }

    /// The most likely values and how they hang together, as `offsets` lists them.
    pub fn belief(&self) -> (&[f64], &[f64]) {
        (&self.means, &self.spread)
    }
}
