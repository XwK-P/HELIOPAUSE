//! What the agency knows (docs/simulation/15-prediction-and-explanation.md, sections 3 and 4): how far a kind of engine and one
//! engine may be from the drawing, and what each test has taught about that. Never what is true.
#![no_std]
extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_content::{Block, Content};
use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::{Answer, Band, Condition, Likeness, Mechanism, NoAnswer, ObjectId, Proven, Question, TestId};

/// Any model of the document, by its id. docs/tech/10, section 4, lists what each takes and gives.
///
/// # Errors
/// The question names something that this crate doesn't know, or asks for what can't be.
pub fn ask(question: &Question) -> Result<Answer, NoAnswer> {
    let _ = question;
    unimplemented!("stand/bands")
}

helio_math::state! {
    /// Everything that the agency has learned of its blocks and units. It is part of the World.
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Known {
        /// The offsets that are uncertain, in the order of `spread`.
        saved offsets: Vec<Offset>,
        /// Their most likely values, as logarithms.
        saved means: Vec<f64>,
        /// How they hang together, row by row.
        saved spread: Vec<f64>,
        /// What was fired, with whom and how, for Heritage and for "teaches nothing new".
        saved tested: Vec<Tested>,
        /// The blocks of `tested`. How near a new block is to one of them follows from its values.
        saved blocks: BTreeMap<ObjectId, Arc<Block>>,
    }
}

helio_math::state! {
    /// One number that nobody knows exactly.
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Offset {
        /// By the names of PRE-M2 in docs/tech/10, section 4, such as `thrust`.
        saved pub parameter: String,
        saved pub of: OffsetOf,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OffsetOf {
    /// Every unit of the block shares it.
    Block(ObjectId),
    Unit(ObjectId),
    /// Every test on this stand shares it.
    Stand(ObjectId),
}

impl Hashed for OffsetOf {
    fn walk(&self, d: &mut Digest) {
        let (which, of) = match self {
            OffsetOf::Block(block) => (1, block),
            OffsetOf::Unit(unit) => (2, unit),
            OffsetOf::Stand(stand) => (3, stand),
        };
        d.word(which);
        of.walk(d);
    }
}

helio_math::state! {
    /// A test that was kept.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Tested {
        saved pub test: TestId,
        /// Each part's block and unit.
        saved pub units: Vec<(ObjectId, ObjectId)>,
        /// What was read of them.
        saved pub read: Vec<Reading>,
        /// The conditions that it reached, from its readings (docs/design/record/06-heritage.md, section 6.6). They say whether another
        /// test would reach new ones.
        saved pub reached: Vec<(Condition, f64)>,
        /// The subsystems that worked, each with its unit: those of an engine if it ran for 3 s or more, those of a tank if it was
        /// filled and under pressure.
        saved pub worked: Vec<(ObjectId, String)>,
        /// What broke, in which subsystem of which unit.
        saved pub failed: Vec<(ObjectId, String, Mechanism)>,
    }
}

helio_math::state! {
    /// What a test read of a unit, against what the drawing gives for the same plan. It says itself which parameters move it, so nobody
    /// needs an engine to teach the agency something.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Reading {
        /// The unit that it tells of. For the thrust that is the engine, though the stand reads it.
        saved pub unit: ObjectId,
        /// One of `thrust`, `flow` (both propellants together), `mixture` (oxygen over fuel), `chamber_pc`, `oxygen_manifold`,
        /// `fuel_manifold`, `pump_speed`, `throat_wall_temp`, `coolant_temp`, `time_to_90`, `shutdown_impulse` and `dry_mass`. Bias and
        /// noise follow from the name (PRE-M3, PRP-M18).
        saved pub name: String,
        /// What was read over what the drawing gives. 1 is as drawn.
        saved pub over_drawing: f64,
        /// By how many percent it grows when a parameter of its unit grows by 1%: a row of the matrix *H* of PRE-M3. The names are those of
        /// PRE-M2. What isn't named doesn't move it. Thrust has `thrust` with 1, and flow has that and `specific_impulse` with -1.
        saved pub feels: Vec<(String, f64)>,
    }
}

/// What is proven of a subsystem (docs/design/record/06-heritage.md, section 6.2).
#[derive(Clone, Debug, PartialEq)]
pub struct Proof {
    pub subsystem: String,
    pub proven: Proven,
    /// For `Kept` the tested block in which it is the same, and for `Changed` the nearest one that was tested.
    pub block: Option<ObjectId>,
    /// For `Changed`: how near that block is.
    pub likeness: Option<Likeness>,
    /// Of that block: the tests in which the subsystem worked, how many units did, and what broke in it how often.
    pub tests: u32,
    pub units: u32,
    pub failed: Vec<(Mechanism, u32)>,
    /// A block in which it is the same, and which was built and never tested.
    pub untested_twin: Option<ObjectId>,
}

impl Known {
    /// Before anything was fired: what the simulation's document says of a drawing that nobody has built. The first day of a campaign
    /// then learns the six firings before it, whose readings are drawn from this campaign's own hidden truth
    /// (docs/design/record/06-heritage.md, section 6.7).
    pub fn before_any(content: &Content) -> Known {
        let _ = content;
        unimplemented!("stand/bands")
    }

    /// A test is kept. `blocks` are those of its units, by the numbers that `test` has for them. How narrow the belief gets doesn't
    /// depend on what was read, unless a reading is too far off to be taken in, so a copy that learns readings of 1 says what a test
    /// would teach.
    pub fn learn(&mut self, content: &Content, test: Tested, blocks: &[(ObjectId, Arc<Block>)]) {
        let _ = (content, test, blocks);
        unimplemented!("stand/bands")
    }

    /// How a parameter of PRE-M2 is believed to differ from the drawing: a factor and its band, 99%. Without a unit, for the next one.
    /// The block may be a draft that nobody has built.
    pub fn factor(&self, block: &Block, unit: Option<ObjectId>, parameter: &str) -> (f64, Band) {
        let _ = (block, unit, parameter);
        unimplemented!("stand/bands")
    }

    /// For each subsystem of a block or a draft what is proven of it. `built` is every block that has a unit, tested or not.
    pub fn proven(&self, content: &Content, block: &Block, built: &[(ObjectId, Arc<Block>)]) -> Vec<Proof> {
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
