//! What the Bench knows of the draft that is open (docs/design/articles/02), and what a design comes to. `helio-design` works a
//! [`Design`] out, and the core charges by the same one.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cmp::Ordering;

use helio_record::{Band, BandHash, Condition, DefinitionHash, Estimate, Name, ObjectId, Phrase, Quantity, TestId, Unit, Value, Work};
use helio_time::{SimDuration, SimTime};

use crate::console::{InquiryLine, Line, LineId};
use crate::{CallPanel, JobView};

/// What the runs of a plan give. A Commit names it by its hash, and a test is judged against it.
#[derive(Clone, Debug, PartialEq)]
pub struct Prediction {
    pub hash: BandHash,
    pub lines: Arc<[Line]>,
    /// Those lines of the Margin Sheet that depend on the run.
    pub sheet: Vec<MarginLine>,
    /// The conditions that it will probably reach.
    pub reaches: Vec<(Condition, Estimate)>,
    /// Its Calls, as nobody has moved them yet. The one that is shown first is at the head.
    pub calls: Vec<CallPanel>,
}

/// What a design gives, for one part or for a vehicle with all its parts. If no engine closes, there are only reasons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Design {
    /// The whole stands under the empty name, and each part under its own.
    pub parts: Vec<PartDesign>,
    pub reasons: Vec<Reason>,
}

impl Design {
    /// The closest limit, as the head of the sheet names it (docs/design/articles/05, section 5.5). While a line is past its limit, that
    /// is the worst of those (02, section 2.5), whether or not it may be named otherwise.
    pub fn closest(&self) -> Option<&MarginLine> {
        let lines = || self.parts.iter().flat_map(|part| &part.lines);
        // The first of several that are alike, because `min_by` keeps that one.
        let most = |edge: usize, among: fn(&MarginLine) -> bool| {
            let named = lines().filter(|line| line.may_be_named && among(line)).filter_map(|line| Some((line, line.used?[edge])));
            named.min_by(|(_, one), (_, other)| other.total_cmp(one)).map(|(line, _)| line)
        };
        let worst = lines().filter(|line| line.state() == LineState::Past).min_by(|one, other| one.before(other));
        worst.or_else(|| most(1, |line| line.state() == LineState::Close)).or_else(|| most(0, |_| true))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartDesign {
    /// Such as `engine`, or `stage1.engine` in a rocket.
    pub part: String,
    pub figures: Vec<Figure>,
    /// Of the Margin Sheet, in the order of the document. A line that needs a plan or a Site is absent without one.
    pub lines: Vec<MarginLine>,
    pub hours: Vec<Hours>,
}

/// A calculated figure of the schema, such as `thrust`.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub id: String,
    pub unit: Unit,
    pub value: Estimate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarginLine {
    pub id: LineId,
    pub value: Estimate,
    /// Nobody has described yet how uncertain it is.
    pub no_band_yet: bool,
    /// Nothing on a stand for a line such as the dry mass.
    pub limit: Option<f64>,
    /// How much of the limit is used, by the center and by the bad edge of the band. The limit is 1.
    pub used: Option<[f64; 2]>,
    /// When it is crossed, by the center, in the time of the plan. Before the start for a line that doesn't depend on the run.
    pub crossed: Option<SimDuration>,
    /// Whether the head of the sheet may name it as the closest limit.
    pub may_be_named: bool,
}

/// Of the three states of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LineState {
    Within,
    /// "May pass its limit": the band reaches past it, and the center doesn't.
    Close,
    Past,
}

impl MarginLine {
    pub fn state(&self) -> LineState {
        match self.used {
            Some([center, _]) if center > 1.0 => LineState::Past,
            Some([_, edge]) if edge > 1.0 && self.value.band.is_some() => LineState::Close,
            _ => LineState::Within,
        }
    }

    /// Which of two lines that are past their limit is worse: one that has nothing to count with, then the one that is crossed first, then
    /// the one with the least room left.
    fn before(&self, other: &MarginLine) -> Ordering {
        let share = |line: &MarginLine| line.used.map_or(0.0, |used| used[0]);
        let (one, two) = (share(self), share(other));
        // All that is crossed before the start is crossed at one moment. A line that doesn't say when comes last.
        let when = |line: &MarginLine| line.crossed.map_or(i64::MAX, |at| at.0.max(-1));
        two.is_infinite().cmp(&one.is_infinite()).then(when(self).cmp(&when(other))).then(two.total_cmp(&one))
    }
}

/// The seven groups of the Margin Sheet, always in this order. One without lines stays in place and says so
/// (docs/design/articles/01, section 1.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    Mass,
    Propellant,
    Power,
    Heat,
    Consumables,
    Dose,
    /// "Loads and wear".
    Wear,
}

impl Group {
    pub const ALL: [Group; 7] = [Group::Mass, Group::Propellant, Group::Power, Group::Heat, Group::Consumables, Group::Dose, Group::Wear];
}

impl LineId {
    /// Where the line stands on the sheet (docs/design/articles/05, section 5.5). Nothing for a quantity that is no line of it.
    pub fn group(&self) -> Option<Group> {
        Some(match self.line {
            Quantity::DRY_MASS | Quantity::INSTRUMENTS => Group::Mass,
            Quantity::LEFT => Group::Propellant,
            Quantity::PUMP_POWER | Quantity::ELECTRIC_POWER => Group::Power,
            Quantity::THROAT_WALL | Quantity::BURNOUT | Quantity::COOLANT_OUTLET => Group::Heat,
            Quantity::TURBINE_GAS | Quantity::NITROGEN | Quantity::BOIL_OFF => Group::Consumables,
            Quantity::CHAMBER_PRESSURE | Quantity::PUMP_SPEED | Quantity::OXYGEN_SUCTION | Quantity::FUEL_SUCTION => Group::Wear,
            Quantity::CHUG | Quantity::TONE | Quantity::SEPARATION | Quantity::WALL_STRENGTH | Quantity::WEAR => Group::Wear,
            Quantity::RELIEF | Quantity::SKIN | Quantity::OUTSIDE_PRESSURE | Quantity::CYCLES | Quantity::THRUST_ON_STAND => Group::Wear,
            _ => return None,
        })
    }
}

/// An entry of a table of work, such as `nozzle` of `[work.build]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Hours {
    /// The table, such as `build`.
    pub table: String,
    pub entry: String,
    pub hours: f64,
}

/// Why a draft can't be worked out, or no engine closes.
#[derive(Clone, Debug, PartialEq)]
pub struct Reason {
    /// From the closed lists of the documents, such as `out-of-range` or `walls-never-settle`.
    pub id: String,
    pub part: String,
    /// The value of the draft that it is about.
    pub value: Option<String>,
    pub sentence: Phrase,
}

/// Which of the four answers stands on the Bench.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Verdict {
    #[default]
    Closes,
    /// The worst line, which is that of [`Design::closest`], with its sentence.
    PastLimit(LineId, Phrase),
    /// It could be built and can't be mounted here.
    DoesNotFit(Phrase),
    NothingCloses,
}

/// How far the calculation has come after an edit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Worked {
    /// By `design` and the sensitivities. The band has a dotted edge.
    #[default]
    Approximate,
    /// By runs of the plan. A Commit wants these.
    ByRuns,
}

/// A value of the draft or of the plan, and what the player can make of it.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueView {
    /// Of an assembly its part, and nothing for a value of the plan or of the whole.
    pub part: String,
    pub name: String,
    pub value: Value,
    pub offers: Offers,
    /// What it was in the block that the draft came from, if that was something else.
    pub was: Option<Value>,
    /// The program sizes it.
    pub auto: bool,
    /// The result that the player holds by it: its figure and what that is to be.
    pub held: Option<(String, f64)>,
    /// The player asked for more than its range has, or for less, and it went to the end of that.
    pub at_its_end: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Offers {
    /// SI. The value is a whole number of steps, counted from zero.
    Range {
        min: f64,
        max: f64,
        step: f64,
    },
    OneOf(Vec<String>),
}

/// The Procedure beside the plan (docs/design/procedures/01).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextView {
    /// Such as `base.static-fire`, or `own.static-fire` for the player's copy.
    pub id: String,
    pub name: Phrase,
    /// Nothing while it is a draft, which no test has run yet.
    pub version: Option<u32>,
    pub text: Arc<str>,
    pub limits: Vec<LimitRow>,
    pub wrong: Vec<WrongLine>,
}

/// A comparison in a gate or a rule, as one row.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitRow {
    /// Of the declaration or the statement that it stands in.
    pub line: u32,
    /// Which comparison of this line, from 0.
    pub row: u32,
    pub words: Phrase,
    /// What can be changed in it. SI. Nothing if there is no number of its own in it.
    pub number: Option<f64>,
}

/// Why a text can't run.
#[derive(Clone, Debug, PartialEq)]
pub struct WrongLine {
    /// Counted from 1 in the file, like the column.
    pub line: u32,
    pub column: u32,
    pub words: Phrase,
}

/// What a firing costs, in work and days.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bill {
    /// In the order in which they are done, those after the fire too.
    pub jobs: Vec<BillLine>,
    pub before: Work,
    pub after: Work,
    pub fire: Option<SimTime>,
    pub free: Option<SimTime>,
    /// If it breaks, and if it explodes.
    pub if_it_breaks: Option<[Work; 2]>,
    /// To build the unit, for each quality level from A to D.
    pub build: Option<[Work; 4]>,
    /// For drawings and tools, which a new block needs once.
    pub drawings: Option<Work>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BillLine {
    pub job: String,
    pub work: Work,
}

/// What a test would teach (section 2.6).
#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub test: Phrase,
    /// The unit that fires, and the next one of its block: for each line its band now and after the test.
    pub this_unit: Vec<Narrowed>,
    pub next_unit: Vec<Narrowed>,
    pub days: f64,
    /// Such as "reaches 60% thrust".
    pub reaches: Vec<Phrase>,
    pub teaches_nothing_new: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Narrowed {
    pub id: LineId,
    pub before: Band,
    pub after: Band,
}

/// Which values move a line, the strongest first. It is worked out when the player picks one.
#[derive(Clone, Debug, PartialEq)]
pub struct Moves {
    pub line: LineId,
    pub values: Vec<Phrase>,
}

/// A part of the design that is open, and what stands there.
#[derive(Clone, Debug, PartialEq)]
pub struct PartLine {
    /// Such as `engine`.
    pub part: String,
    /// Of the part as the draft has it. Whoever builds it names it by this.
    pub hash: DefinitionHash,
    pub holds: PartHolds,
}

/// A finished unit that could get the sensors of a design (docs/design/articles/01, section 1.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub unit: ObjectId,
    pub work: Work,
    /// What stands beside this Commit. It closes none: "Inquiry 1 stays open".
    pub inquiries: Vec<InquiryLine>,
    /// Why not now, such as a test that it is in.
    pub refused: Option<Phrase>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartHolds {
    /// A block. It never changes.
    Block(ObjectId),
    /// The part is drawn here, and so far no block is like it.
    Open,
    /// Another draft, by its number. It was a block until a rewind took that back (docs/tech/04, section 5).
    Draft(u32),
}

/// One of the drafts that the player has.
#[derive(Clone, Debug, PartialEq)]
pub struct DraftLine {
    /// They count up in a campaign, and no later draft gets a number that one had.
    pub number: u32,
    pub name: String,
    /// The block that it came from, and nothing for one whose block was taken back.
    pub from: Option<ObjectId>,
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BenchView {
    /// The name the player gave the draft, or the one it was given.
    pub name: String,
    /// The block that it came from, and the one that it is, if a value doesn't differ.
    pub from: Option<ObjectId>,
    pub block: Option<ObjectId>,
    pub hash: DefinitionHash,
    /// Of an assembly, in its order.
    pub parts: Vec<PartLine>,
    /// The part under edit, or the whole.
    pub open: String,
    /// In the order of the document.
    pub values: Vec<ValueView>,
    pub sensors: Vec<ValueView>,
    pub plan: Vec<ValueView>,
    pub text: TextView,
    pub verdict: Verdict,
    pub design: Arc<Design>,
    /// That of the block it came from.
    pub was: Option<Arc<Design>>,
    pub worked: Worked,
    pub lines: Arc<[Line]>,
    /// Whose bands these are. Nothing for the first unit of a new block.
    pub unit: Option<ObjectId>,
    pub units_on_hand: Vec<ObjectId>,
    /// What stands at the head of the sheet, such as "Hardware surprises are off" and the closest limit.
    pub head: Vec<Phrase>,
    /// Nothing for an article that doesn't go on this stand.
    pub bill: Option<Bill>,
    pub lessons: Vec<Lesson>,
    pub booked: Vec<JobView>,
    /// A result that waits to be kept, and how many bands will narrow then.
    pub waits: Option<(TestId, u32)>,
    /// The nearest value that closes, if none does.
    pub nearest: Option<(Name, Value)>,
    pub moves: Option<Moves>,
    /// For each subsystem what is proven of it: "Kept from block 1: 7 firings by 7 units".
    pub heritage: Vec<(String, Phrase)>,
    /// It stands on the strip of its channel, and can be moved here already.
    pub calls: Vec<CallPanel>,
    /// Beside the Commit that builds the part that is open.
    pub inquiries: Vec<InquiryLine>,
    /// Why that can't be built. Nothing if it can.
    pub no_build: Option<Phrase>,
    /// Finished units from which the part that is open differs in its sensors and in nothing else.
    pub fits: Vec<Fit>,
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    fn line(line: Quantity, used: [f64; 2], crossed: Option<i64>) -> MarginLine {
        let id = LineId { part: None, line };
        let value = Estimate { band: Some(Band { low: 0.0, high: 0.0 }), ..Estimate::default() };
        MarginLine { id, value, no_band_yet: false, limit: Some(1.0), used: Some(used), crossed: crossed.map(SimDuration), may_be_named: true }
    }

    fn closest(lines: Vec<MarginLine>) -> Option<Quantity> {
        Design { parts: vec![PartDesign { lines, ..PartDesign::default() }], reasons: vec![] }.closest().map(|line| line.id.line)
    }

    #[test]
    fn the_head_names_what_has_used_most_and_never_the_start() {
        let start = MarginLine { may_be_named: false, ..line(Quantity::CHAMBER_PRESSURE, [0.91, 1.02], None) };
        let within = vec![line(Quantity::TONE, [0.78, 0.96], None), start, line(Quantity::CHUG, [0.83, 0.91], None)];
        assert_eq!(closest(within.clone()), Some(Quantity::CHUG));
        let close = [within, vec![line(Quantity::WEAR, [0.7, 1.01], None), line(Quantity::BURNOUT, [0.6, 1.2], None)]].concat();
        assert_eq!(closest(close), Some(Quantity::BURNOUT));
        assert_eq!(closest(vec![]), None);
    }

    #[test]
    fn past_a_limit_the_first_crossing_counts() {
        let start = MarginLine { may_be_named: false, ..line(Quantity::CHAMBER_PRESSURE, [2.0, 2.1], Some(3)) };
        let past =
            vec![line(Quantity::LEFT, [1.2, 1.3], Some(9)), start, line(Quantity::BURNOUT, [1.1, 1.2], Some(3)), line(Quantity::CHUG, [0.9, 0.99], None)];
        assert_eq!(closest(past.clone()), Some(Quantity::CHAMBER_PRESSURE));
        // How long before the start doesn't count, only how much room is left.
        let set = vec![line(Quantity::SKIN, [1.5, 1.5], Some(-20)), line(Quantity::ELECTRIC_POWER, [1.7, 1.7], Some(-10))];
        assert_eq!(closest([past.clone(), set].concat()), Some(Quantity::ELECTRIC_POWER));
        let empty = line(Quantity::OXYGEN_SUCTION, [f64::INFINITY, f64::INFINITY], Some(5));
        assert_eq!(closest([past, vec![empty]].concat()), Some(Quantity::OXYGEN_SUCTION));
    }

    #[test]
    fn every_line_has_a_group() {
        let group = |line: Quantity| LineId { part: None, line }.group();
        assert!(Quantity::ALL.iter().all(|quantity| group(*quantity).is_some() == quantity.is_line()));
        assert_eq!(group(Quantity::THRUST_ON_STAND), Some(Group::Wear));
    }
}
