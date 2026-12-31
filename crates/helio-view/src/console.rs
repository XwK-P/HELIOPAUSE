//! What a Console knows (docs/design/procedures/04 and 05). It is told of its channels by address, so it needs no line of code for
//! each. How a channel is called, which face it has and where it stands follow from the family files.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_record::{
    Band, BandHash, CallKind, CallQuantity, ChannelId, Component, EventId, InquiryId, ObjectId, Phrase, Quantity, RunId, SampleBlock, TestId, Value,
};
use helio_shape::console::Changes;
use helio_time::{SimDuration, SimTime};

use crate::{CallLine, CallPanel};

#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleView {
    /// The stand or the vehicle.
    pub object: ObjectId,
    /// What stands there.
    pub article: Arc<Article>,
    pub state: TestState,
    pub test: Option<TestId>,
    /// The start command or liftoff, from which the times of this test are counted. Later than the clock while it is only planned.
    pub zero: Option<SimTime>,
    /// Every measured channel that has a sensor, in the order of the article's channels. Also the gauges that need no power, which a
    /// Console doesn't show (docs/design/articles/01, section 1.8).
    pub readings: Vec<Reading>,
    pub controls: Vec<Control>,
    /// Those that are lit or could be, in the order of the readings.
    pub annunciators: Vec<Annunciator>,
    pub steps: Steps,
    /// The predicted traces of this test. They stay the same from the go on, but for what is learned in flight.
    pub lines: Arc<[Line]>,
    /// The readings of this test so far.
    pub strips: Vec<Strip>,
    pub panel: Panel,
    /// The test that was kept last, until the next starting Commit. `zero`, `lines`, `strips` and `panel` are those of the firing ahead by
    /// then.
    pub kept: Option<Arc<Kept>>,
}

/// What a Console goes on showing of a test after its result was kept, until the player closes the panel of the result
/// (docs/design/procedures/05, sections 5.2 and 5.5). Whether it still stands only the Console knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub zero: Option<SimTime>,
    pub lines: Arc<[Line]>,
    pub strips: Vec<Strip>,
    /// Nothing is left to choose in it, and its "Why?" works.
    pub result: Arc<ResultPanel>,
}

impl ConsoleView {
    pub fn reading(&self, channel: &ChannelId) -> Option<&Reading> {
        self.readings.iter().find(|reading| reading.channel == *channel)
    }

    pub fn control(&self, channel: &ChannelId) -> Option<&Control> {
        self.controls.iter().find(|control| control.channel == *channel)
    }

    pub fn line(&self, channel: &ChannelId) -> Option<&Line> {
        self.lines.iter().find(|line| line.channel == *channel)
    }
}

/// What a Console is generated from: the parts, with the design of each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Article {
    /// By name, such as `engine`. A fixed work such as the stand is one too.
    pub parts: Vec<Part>,
    /// The supplied Procedure or the player's, by id and version.
    pub text: (String, u32),
    /// The controls in the order in which that text first moves them, `on abort` left out. The banks stand in it.
    pub moved: Vec<ChannelId>,
    /// How many rows the largest gate of the text has.
    pub gate_rows: u32,
    /// How the player has arranged the Console.
    pub changes: Changes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub unit: ObjectId,
    /// The id of its family file or of the type of the work.
    pub family: String,
    /// The channels that this design has, by their names in the file.
    pub channels: Vec<Channel>,
}

/// What of a channel follows from the design, worked out from the file's expressions.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub name: String,
    pub address: ChannelId,
    /// The end of the gauge, or both ends of a setting. SI.
    pub scale: [f64; 2],
    /// How many are fitted. 0 for a control and for a contact.
    pub sensors: u8,
}

/// The states of a test (section 4.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TestState {
    #[default]
    NoTest,
    /// The booked jobs are done one after another.
    GettingReady,
    Running,
    /// The run has given its last order, and the test hasn't ended.
    RunOver,
    Ended,
}

/// What stands on a channel now.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Live {
    Value(Value),
    /// The last valid one, for half a second after there is none.
    Old(Value),
    #[default]
    NoReading,
    NoPower,
}

impl Live {
    /// The number, if there is a valid one.
    pub fn number(&self) -> Option<f64> {
        match self {
            Live::Value(value) => value.number(),
            _ => None,
        }
    }
}

/// A measured channel beside its Line. In SI units.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub channel: ChannelId,
    pub live: Live,
    /// Of the predicted trace at this moment. Nothing where there is none. The prediction doesn't wait for a reading.
    pub planned: Option<f64>,
    pub band: Option<Band>,
    /// Where a caution and a warning begin now, below and above.
    pub caution: [Option<f64>; 2],
    pub warning: [Option<f64>; 2],
}

/// A channel that can be moved.
#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub channel: ChannelId,
    pub kind: ControlKind,
    /// Where it stands. Nothing for a verb.
    pub stands_at: Option<Value>,
    /// Where the run wants it, if it ever moved it.
    pub run_wants: Option<Value>,
    /// When the run last moved it, if it did. For 2 s of the campaign's clock from then on the run's bracket stands around it
    /// (docs/design/procedures/05, section 5.5). An order to go where it stands already moves nothing.
    pub moved: Option<SimTime>,
    /// The player has taken it from the run.
    pub in_hand: bool,
    /// Why it can't act now. The core refuses an order for the same reason.
    pub refused: Option<Phrase>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ControlKind {
    /// An act under a guard, such as the start.
    Verb,
    Switch,
    Setting,
    /// From -1 to 1, and 0 when nobody holds it.
    Stick,
}

/// A lit field that is named after its reading, never after a cause (section 4.5).
#[derive(Clone, Debug, PartialEq)]
pub struct Annunciator {
    /// Its name in the text pack, such as `annunciator.oxygen-gas`. Several channels can share one.
    pub name: Phrase,
    pub channels: Vec<ChannelId>,
    pub lit: Option<Lit>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lit {
    pub level: Level,
    pub since: SimTime,
    pub acknowledged: bool,
    /// The reading is still past its limit.
    pub still_past: bool,
    /// The words of the rule that tripped.
    pub words: Option<Phrase>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Caution,
    Warning,
}

/// The steps panel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Steps {
    pub run: Option<RunId>,
    /// In the order of the text. While the ending runs, its step is the one that runs.
    pub steps: Vec<Step>,
    pub waits: Option<Waits>,
    /// When the run will stop the engine, in the time of this test.
    pub stops_in: Option<SimDuration>,
    /// What stands there while no step runs, such as which job is being done and when the count ends.
    pub words: Vec<Phrase>,
    pub in_hand: Vec<ChannelId>,
    /// The last order that had no effect because the player holds the control.
    pub dropped: Option<Phrase>,
    /// Why "Stop the test" can't be used. Nothing if it can.
    pub no_stop: Option<Phrase>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Where it begins in the text.
    pub line: u32,
    /// As it stands in the text.
    pub name: String,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepState {
    Done,
    Running,
    ToCome,
}

/// What the run waits for.
#[derive(Clone, Debug, PartialEq)]
pub enum Waits {
    Time(SimDuration),
    /// The sentence of the condition, its channels, and how long it may take.
    Condition {
        sentence: Phrase,
        channels: Vec<ChannelId>,
        left: Option<SimDuration>,
    },
    Gate,
}

/// The predicted trace of a channel, with its band. The times count from `zero` of the Console or of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub channel: ChannelId,
    pub points: Arc<[LinePoint]>,
    /// Where the runs part ways, each with the words of the event that tells it apart.
    pub branches: Vec<(Phrase, Arc<[LinePoint]>)>,
    /// It comes from the sensitivities and not from runs. Its band has a dotted edge.
    pub approximate: bool,
    /// The first limit that is crossed: when, and which line of the Margin Sheet. What follows is drawn dimly.
    pub past: Option<(SimDuration, LineId)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinePoint {
    pub at: SimDuration,
    pub center: f64,
    pub band: Option<Band>,
}

/// A line of the Margin Sheet of an assembly: the part it belongs to, if any, and what it says.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LineId {
    pub part: Option<String>,
    pub line: Quantity,
}

/// What a channel has read.
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub channel: ChannelId,
    /// One after another. A block that is full doesn't change any more.
    pub blocks: Vec<Arc<SampleBlock>>,
}

/// What stands at the foot of the right column.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Panel {
    #[default]
    Empty,
    Count(Arc<CountPanel>),
    Gate(Arc<GatePanel>),
    Result(Arc<ResultPanel>),
}

/// The Commit that starts a count (docs/design/procedures/03, section 3.2).
#[derive(Clone, Debug, PartialEq)]
pub struct CountPanel {
    pub title: Phrase,
    /// "Engine 7, oxygen tank 1, alcohol tank 2".
    pub article: Phrase,
    pub text: Phrase,
    /// Values that differ from their default.
    pub plan: Vec<Phrase>,
    /// Past their limit, the worst first, or the closest one.
    pub limits: Vec<Phrase>,
    pub costs: Vec<Phrase>,
    pub inquiries: Vec<InquiryLine>,
    /// One for each quantity that it offers.
    pub calls: Vec<CallPanel>,
    /// What this Commit names. Nothing while its bands are being worked out, and until then it is refused.
    pub prediction: Option<BandHash>,
    /// Why it can't be made. Nothing if it can.
    pub refused: Option<Phrase>,
}

/// What a Commit does to an open Inquiry, in a line beside it (docs/design/record/05, section 5.4).
#[derive(Clone, Debug, PartialEq)]
pub struct InquiryLine {
    pub inquiry: InquiryId,
    /// "Closes Inquiry 1: run for 45 s, was 70 s", or "Inquiry 1 stays open".
    pub words: Phrase,
    /// Where there is only one row: "Inquiry 1 waits for 8 January."
    pub short: Phrase,
    /// Whether it is set at first. The player can change that. It is unset while an inspection may still show more, and after a person
    /// was hurt or died. Nothing for an Inquiry that this Commit doesn't close.
    pub set: Option<bool>,
}

/// A gate of the text, whether it is open or not (section 3.4).
#[derive(Clone, Debug, PartialEq)]
pub struct GatePanel {
    pub run: RunId,
    pub line: u32,
    pub title: String,
    pub state: GateState,
    /// Of its condition, in the order of the text.
    pub rows: Vec<GateRow>,
    /// "Opens in about 1 min 20 s", "Waiting for your Commit", or what the Record will say of a go past the limit.
    pub next: Phrase,
    /// "No go: Draining both tanks", and the time left.
    pub way_out: Phrase,
    pub time_left: Option<SimDuration>,
    /// Findings, the worst line past its limit, the wear.
    pub spends: Vec<Phrase>,
    pub calls: Vec<CallPanel>,
    /// What a go names. Nothing while its bands are being worked out.
    pub prediction: Option<BandHash>,
    /// The go stands under a guard.
    pub guarded: bool,
    pub answer: Option<(Answer, SimTime)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GateState {
    /// Still to come.
    Shut,
    Go,
    /// Some row isn't as it should be. The go is then one past the limit.
    NoGo,
    Answered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Answer {
    Go,
    PastTheLimit,
    NoGo,
}

/// A piece of the condition of a gate (section 3.3).
#[derive(Clone, Debug, PartialEq)]
pub struct GateRow {
    pub state: RowState,
    pub form: RowForm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowState {
    Go,
    NoGo,
    /// It has no reading, and is no go for that reason.
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowForm {
    Limit {
        channel: ChannelId,
        limit: RowLimit,
        live: Live,
        planned: Option<f64>,
        band: Option<Band>,
    },
    /// Anything else, with the channels that are in it.
    Sentence {
        words: Phrase,
        channels: Vec<ChannelId>,
    },
}

/// In SI units. `within` is a distance from the first number.
#[derive(Clone, Debug, PartialEq)]
pub enum RowLimit {
    Under(f64),
    AtMost(f64),
    Over(f64),
    AtLeast(f64),
    Within(f64, f64),
    AtMostFrom(f64, f64),
    Is(String),
    IsNot(String),
}

/// After a test (docs/design/record/01, section 1.2). In the panel of a Console it waits to be kept.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultPanel {
    pub test: TestId,
    pub call: Option<CallLine>,
    /// Of the worst outcome, if something was lost.
    pub free: Option<Free>,
    /// What passed a limit, and lines past their limit that no sensor read.
    pub passed: Vec<Phrase>,
    /// What is lost and what it takes to go on.
    pub lost: Vec<Phrase>,
    pub keep: Choice,
    /// The gates that are kept, the last one first.
    pub back: Vec<WayBack>,
    /// When the World keeps the result by itself. Never after a loss.
    pub kept_at: Option<SimTime>,
}

/// "Engine number 7, pumps. 59.1 s after the start."
#[derive(Clone, Debug, PartialEq)]
pub struct Free {
    pub event: EventId,
    pub unit: ObjectId,
    pub part: Component,
    pub sentence: Phrase,
}

/// What a choice does, in full and before it is chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub words: Vec<Phrase>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WayBack {
    /// The gate's event. The driver finds the copy by it.
    pub gate: EventId,
    pub title: Phrase,
    pub at: SimTime,
    pub does: Choice,
}

impl CallPanel {
    pub fn kind(&self) -> CallKind {
        CallQuantity::kind(self.quantity)
    }
}
