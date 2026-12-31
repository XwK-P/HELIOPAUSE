//! What the agency knows (docs/simulation/15-prediction-and-explanation.md, sections 3 and 4): how far a kind of engine and one
//! engine may be from the drawing, and what each test has taught about that. Never what is true.
//!
//! How near one drawing is to another also hangs on the thrust in vacuum (PRE-M1). That comes from PRP-M4 in `sim-propulsion`, as it
//! does on the Bench, and never from a second formula.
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
        /// For a block or a unit by the names of PRE-M2 in docs/tech/10, section 4, such as `specific_impulse`. For a stand or a scale by
        /// the name of the reading whose error it is, such as `flow`.
        saved pub parameter: String,
        saved pub of: OffsetOf,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OffsetOf {
    /// Every unit of the block shares it.
    Block(ObjectId),
    Unit(ObjectId),
    /// The error of a stand or a scale. Every reading of one name that it gives shares it.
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
        /// test would reach new ones. The Site is no number and isn't among them.
        saved pub reached: Vec<(Condition, f64)>,
        /// The parameters behind a quantity that came out worse than the bad edge of its band, though the unit survived, each with the
        /// block of this unit. Before the agency learns from such a test, it makes its belief about these offsets of the block twice as
        /// wide, which is 4 times the covariance (PRE-M6). Those of the unit stay.
        saved pub lucky: Vec<(ObjectId, String)>,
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
        /// The unit that it tells of. For the thrust that is the engine.
        saved pub unit: ObjectId,
        /// The stand or the scale that read it.
        saved pub by: ObjectId,
        /// One of `thrust`, `flow` (both propellants together), `mixture` (oxygen over fuel), `chamber_pc`, `oxygen_manifold`,
        /// `fuel_manifold`, `pump_speed`, `throat_wall_temp`, `coolant_temp`, `time_to_90`, `shutdown_impulse` and `dry_mass`. How far
        /// off it may be follows from the name, by the table "How far off each reading may be" of PRE-M3.
        saved pub name: String,
        /// What was read over what the drawing gives. 1 is as drawn, and its logarithm is the *y* of PRE-M3. For the mass of a tank the
        /// drawing gives the basic one, without the allowance for growth (docs/design/articles/04-tank.md, section 4.5).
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

    /// A test is kept. `blocks` are those of its units, by the numbers that `test` has for them. Gives back the readings that lie too
    /// far off to be taken in (PRE-M3, "Out of range").
    ///
    /// How narrow the belief gets doesn't depend on what was read, as long as nothing is that far off. So a copy that learns the
    /// readings that are `expected` says what a test would teach.
    pub fn learn(&mut self, content: &Content, test: Tested, blocks: &[(ObjectId, Arc<Block>)]) -> Vec<Reading> {
        let _ = (content, test, blocks);
        unimplemented!("stand/bands")
    }

    /// A reading that no test gave: the weighing at the end of a build. `block` is that of its unit, by its number. False if the
    /// reading lies too far off to be taken in.
    pub fn take_in(&mut self, content: &Content, reading: &Reading, block: (ObjectId, &Arc<Block>)) -> bool {
        let _ = (content, reading, block);
        unimplemented!("stand/bands")
    }

    /// What `over_drawing` of this reading will be, as far as the agency knows, the error of the stand included. What stands there
    /// isn't asked. `block` is that of its unit and may be a draft that nobody has built.
    pub fn expected(&self, content: &Content, reading: &Reading, block: &Block) -> f64 {
        let _ = (content, reading, block);
        unimplemented!("stand/bands")
    }

    /// How a parameter of PRE-M2 is believed to differ from the drawing: a factor and its 99% band, which reaches 2.576 standard
    /// deviations to both sides (docs/design/articles/05-a-firing.md, section 5.9). Without a unit, for the next one. The block may be a
    /// draft that nobody has built.
    ///
    /// The conditions of a firing on a stand move no offset (PRE-M9). So all firings and all their plans count as made under the same
    /// ones, and nobody has to name them here. The first flight will change that.
    pub fn factor(&self, content: &Content, block: &Block, unit: Option<ObjectId>, parameter: &str) -> (f64, Band) {
        let _ = (content, block, unit, parameter);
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
