//! What an interface can ask of the program that runs the core, `helio-driver`. A screen returns these and can do nothing else.
//!
//! Only `Send` and `Commit` go to the core and into the log of commands. The World doesn't know how fast its clock runs, which page
//! is open, or what the player is drawing.

use alloc::string::String;
use alloc::vec::Vec;

use helio_record::{BandHash, CallQuantity, CallValue, ChannelId, DefinitionHash, EventId, InquiryId, ObjectId, Place, Quantity, Value};
use helio_shape::console::Change;

use crate::{Command, GateId, Level};

#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// For the next step. While the clock stands, for whatever reason, the answer at a gate and an acknowledgment wait for the first
    /// step after it, and every other command is dropped (docs/design/procedures/04, section 4.2). Only after a loss, when the clock
    /// waits for the choice, `Keep` goes through at once and lets it go on (docs/design/record/01, section 1.2).
    Send(Command),
    /// A Commit, by what the screen showed of it. The driver adds the rest from the last picture that it gave: the stand, the article
    /// with its units, the text, the plan and the finding of each Inquiry. If the prediction or the design has another hash by now,
    /// nothing is sent. So a Commit never carries what the player hasn't seen. Where this Commit locks the Call, that goes along as
    /// the requests before this one have left it. While the clock stands, the same holds as for `Send`. With [`BandHash::NONE`] nothing
    /// is sent either.
    Commit(Asked),
    /// Shows the Call about this quantity, where a gate offers two. On the Bench it is that of the draft, and on the Console that of
    /// the count or the gate on its panel, so the place that is open decides.
    TakeCall(CallQuantity),
    /// Puts the Call that is shown in this place here, or back to where the plan has it. The driver keeps it beside the plan like a
    /// draft, from the Bench on until the go locks it, and the core hears nothing before (docs/design/procedures/03, section 3.7).
    MoveCall(Option<CallValue>),
    /// How many seconds of the campaign go by in one of the player's. 0 is a pause.
    Rate(f64),
    /// To let the clock run as fast as it can until something happens, or no longer.
    RunAhead(bool),
    /// Back to a gate that is kept, by its event.
    GoBack(EventId),
    /// To another place, or to another page of the Record.
    Go(Place),
    Bench(Edit),
    /// To arrange the Console of what is attended in another way.
    Console(Change),
    /// Keeps the campaign as it is now under this name.
    Save(String),
    /// Back to what was kept under this name, after the campaign as it is now was kept under a name of its own. The drafts stay.
    Load(String),
    /// Takes back the answer that was given at a gate while the clock stands. It acts only once the clock runs.
    TakeBack,
}

/// What a screen knows of a Commit. Whoever has the whole of it, such as a script, may `Send` a [`crate::Commit`] instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub what: Ask,
    /// The Inquiries whose line was set beside the Commit, or the one whose page it is on.
    pub closes: Vec<InquiryId>,
}

/// The kinds of a Commit, as [`crate::CommitKind`] has them.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// "Start the count", for what the panel shows.
    Count { prediction: BandHash },
    /// The go at an open gate.
    Go {
        gate: GateId,
        /// The control showed "Go past the limit".
        past: bool,
        prediction: BandHash,
    },
    /// Units of a part of the open draft, by the hash that its line has on the Bench, or of the whole draft if it has no parts.
    Build { design: DefinitionHash, level: Level, count: u32 },
    /// A finished unit gets the sensors of such a design.
    FitSensors { unit: ObjectId, design: DefinitionHash },
    /// "The cause is understood and accepted."
    Sign,
}

/// A value of a draft, by its part and its name. A part that is alone has the empty name, and so has the whole of an assembly.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValueOf {
    pub part: String,
    pub name: String,
}

/// An act on the Bench (docs/design/articles/02 and docs/design/procedures/01, section 1.1). It costs nothing and can be undone.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// A new draft of this block. If it is of a kind of part that the open draft has, it takes that part's place.
    Take(DefinitionHash),
    /// Another draft, by its number, or none.
    Open(Option<u32>),
    Rename(String),
    Discard(u32),
    /// The part of an assembly that is worked on.
    OpenPart(String),
    /// A value, typed or dragged. While the hand is still on it, no new runs start.
    Set {
        of: ValueOf,
        to: Value,
        dragged: bool,
    },
    /// The program sizes it.
    Auto(ValueOf),
    /// A result that the player holds, such as 230 kN for `thrust`, and the value that is solved for it.
    Hold {
        of: ValueOf,
        figure: String,
        at: f64,
    },
    /// No longer.
    LetGo(ValueOf),
    /// How many sensors a channel of a part has.
    Sensors {
        of: ValueOf,
        count: u8,
    },
    /// A `given` line of the text, by its name. Nothing puts its default back.
    Plan {
        name: String,
        to: Option<Value>,
    },
    /// Another Procedure, by its id and version.
    TakeText {
        id: String,
        version: u32,
    },
    /// The whole text, as the player has written it.
    Write(String),
    /// The number in a limit, by its line and its place among the comparisons of that line.
    Limit {
        line: u32,
        row: u32,
        to: f64,
    },
    /// The value of the plan becomes the default of its line.
    MakeDefault(String),
    /// Whose bands the sheet shows. Nothing for the first unit of a new block.
    Unit(Option<ObjectId>),
    /// The unit that would go onto the stand for a part.
    Mount {
        part: String,
        unit: ObjectId,
    },
    /// A channel whose Line is wanted too.
    ShowLine {
        channel: ChannelId,
        shown: bool,
    },
    /// Which values move this line of the Margin Sheet?
    Moves {
        part: Option<String>,
        line: Quantity,
    },
    Undo,
    Redo,
}
