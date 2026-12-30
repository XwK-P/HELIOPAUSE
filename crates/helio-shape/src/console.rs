//! Where everything on a Console stands (docs/design/procedures/05, sections 5.1 to 5.8). It follows from the channels of the
//! article, the text, the size of the window and what the player has changed, in whole cells.

use alloc::string::String;
use alloc::vec::Vec;

/// What a Console is laid out from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleOf {
    /// One for each part and one for the stand, in the order of the annunciators.
    pub banks: Vec<BankOf>,
    /// Each bank's in the order of its file.
    pub channels: Vec<ChannelAnchor>,
    /// The controls in the order in which the text first moves them, `on abort` left out.
    pub moved: Vec<String>,
    /// The channels whose strips are wanted, the first first.
    pub strips: Vec<String>,
    pub changes: Changes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BankOf {
    /// The part, such as `oxygen`. A bank of the player's own begins with `own.`.
    pub id: String,
    /// Banks of one family stand together.
    pub family: String,
    /// The gauges without a wire, each by its name and how many cells its control in the title row takes (section 5.9).
    pub gauges: Vec<(String, u32)>,
}

/// A channel of the article, as its family file has it.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelAnchor {
    pub address: String,
    /// The part whose file has it.
    pub part: String,
    pub face: Face,
    /// It is always on the Console.
    pub critical: bool,
    /// Something can light its annunciator.
    pub watched: bool,
    /// For a reading, whether a sensor is fitted.
    pub fitted: bool,
    /// Its row in `[console]` and its place there, from 0. Nothing if no row names it.
    pub row: Option<(u32, u32)>,
    /// For a control, the readings that show that it worked. It stands before the first one (section 5.3).
    pub answers: Vec<String>,
    /// Its short name needs one cell more than the face has.
    pub wider: bool,
}

/// Of section 5.5, which has their sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Face {
    /// A switch under a guard, for an act.
    Guarded,
    Switch,
    Setting,
    Gauge,
    Level,
    /// A number with a short tape.
    Figure,
    /// Of a cockpit.
    Stick,
}

/// What the layout depends on besides that.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsoleRules {
    /// The window, in points.
    pub window: [f64; 2],
    /// 1 is the default size of the text.
    pub text: f64,
    /// How many limits the largest gate of the text has.
    pub gate_limits: u32,
    pub closer: Closer,
}

/// How close the player stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Closer {
    #[default]
    Whole,
    /// One bank alone, with every reading of its part.
    Bank(String),
    /// One instrument alone, by its channel.
    Instrument(String),
}

/// In whole cells from the upper left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cells {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

/// Something that has a place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Spot {
    /// The rows of the frame.
    Top,
    Captions,
    Gate,
    Steps,
    /// By the channel, like the strips and the faces.
    Annunciator(String),
    Strip(String),
    /// Also the line of a channel in a bank that is folded.
    Face(String),
    /// The title row of a bank. Where the list of all banks goes on in another column it stands there again, and counts from 0.
    Title(String, u32),
    /// In a title row: folds and opens the bank.
    Fold(String, u32),
    /// In a title row: goes to a gauge of the bank, by its name.
    Gauge(String, String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsoleDef {
    /// The side of a cell, in points.
    pub cell: f64,
    /// How many whole cells the window has, across and down.
    pub cells: [u32; 2],
    /// The width of the window holds the text back (section 5.1).
    pub text_held_back: bool,
    pub places: Vec<(Spot, Cells)>,
    pub folded: Vec<String>,
    /// All banks are one list (step 9).
    pub one_list: bool,
    /// The changes whose channel isn't there.
    pub without_instrument: Vec<String>,
}

impl ConsoleDef {
    pub fn place(&self, of: &Spot) -> Option<Cells> {
        self.places.iter().find(|(spot, _)| spot == of).map(|(_, cells)| *cells)
    }
}

/// How much a channel's words assume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wording {
    #[default]
    Plain,
    Working,
    Raw,
}

/// What the player has changed on the Console of an assembly. It is kept with the draft as what it means, and not as a place on
/// a screen (section 5.8).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub strips: Option<Vec<String>>,
    /// The banks that were folded or opened by hand.
    pub folded: Vec<(String, bool)>,
    /// In the order in which they are applied. Of two for one channel the later one counts, field by field.
    pub instruments: Vec<Moved>,
}

/// What of an instrument was changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    pub channel: String,
    pub bank: Option<String>,
    pub row: Option<u32>,
    pub place: Option<u32>,
    pub away: Option<bool>,
    pub wording: Option<Wording>,
}

/// One change that the player asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Fold(String, bool),
    Word(String, Wording),
    /// Puts something away, or brings it back.
    Away(Spot, bool),
    Move {
        what: Spot,
        bank: String,
        row: u32,
        place: u32,
    },
    Strips(Vec<String>),
    /// Everything as it was.
    Undone,
}

/// Why a change can't be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NoChange {
    /// A control can't be put away.
    Control,
    /// A reading that is always on the Console can't either.
    AlwaysThere,
    /// Annunciators and the panels of the steps and the gate stand where they stand.
    Fixed,
    /// Chamber pressure stays on the list of the strips.
    ChamberPressure,
    /// There is no such channel or bank.
    Unknown,
}

pub fn layout_console(of: &ConsoleOf, rules: &ConsoleRules) -> ConsoleDef {
    let _ = (of, rules);
    unimplemented!("stand/shapes")
}

/// The player's changes with one more.
///
/// # Errors
/// It isn't one that the player may make.
pub fn change(of: &ConsoleOf, asked: &Change) -> Result<Changes, NoChange> {
    let _ = (of, asked);
    unimplemented!("stand/shapes")
}
