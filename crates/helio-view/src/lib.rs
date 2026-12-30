//! What the control room sees: readings, estimates and what is asked of the player, never the hidden truth (docs/tech/01,
//! section 4). An instrument draws from it and from nothing else.
//!
//! **A view holds no finished words.** It holds a [`Phrase`], which `helio-content` puts into the player's words. And it says
//! only what changes: the name of a channel, its scale and its unit stand in the family file of its part.
#![no_std]
extern crate alloc;

pub mod bench;
mod call;
pub mod console;
pub mod night;
pub mod pages;
mod screen;
mod site;

pub use call::{CallLine, CallPanel};
pub use console::ConsoleView;
pub use helio_record::{PageId, Place};
pub use screen::{Chosen, ClockFace, Given};
pub use site::{BlockView, CrewView, JobView, SiteView, StoreView, UnitState, UnitView};

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_frames::{FrameId, State};
use helio_record::{ObjectId, Phrase, Rules, TestId};
use helio_time::SimTime;

/// Everything that instruments and pages may know at one moment. What hasn't changed is shared with the one before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub time: SimTime,
    pub rules: Rules,
    /// What needs the player, the oldest first.
    pub alerts: Vec<Alert>,
    /// Commands that had no effect, the latest last.
    pub refused: Vec<Refused>,
    /// The latest lines of the loop, the oldest first.
    pub said: Vec<Callout>,
    /// One for each stand and vehicle whose Console may be opened.
    pub consoles: Vec<Arc<ConsoleView>>,
    pub sites: Vec<Arc<SiteView>>,
    /// Every unit that was ever built, by its id.
    pub units: Arc<[UnitView]>,
    pub blocks: Arc<[BlockView]>,
    /// Every craft that the agency follows.
    pub tracks: Vec<Arc<Track>>,
}

impl View {
    pub fn console(&self, of: ObjectId) -> Option<&ConsoleView> {
        self.consoles.iter().find(|console| console.object == of).map(Arc::as_ref)
    }

    pub fn unit(&self, id: ObjectId) -> Option<&UnitView> {
        self.units.iter().find(|unit| unit.id == id)
    }

    pub fn block(&self, id: ObjectId) -> Option<&BlockView> {
        self.blocks.iter().find(|block| block.id == id)
    }
}

/// Something needs the player (docs/design/procedures/04, section 4.7).
#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    /// Counted up in the campaign. An alert keeps its number as long as it is in the list.
    pub number: u64,
    pub at: SimTime,
    pub kind: AlertKind,
    /// The stand, the vehicle or the unit where it happens.
    pub object: ObjectId,
    pub test: Option<TestId>,
    pub words: Phrase,
    pub clock: ForClock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlertKind {
    GateWaits,
    Warning,
    Caution,
    TestEnded,
    /// The run gave up, and its text has no ending.
    RunGaveUp,
    /// The inspection found something.
    Found,
    StandFree,
    UnitFinished,
    VehicleReady,
}

/// What an alert asks of the clock. The World doesn't know how fast that runs, so the driver obeys.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ForClock {
    #[default]
    Nothing,
    /// Back to 1x when it appears, and stopped if the clock ran at more than 10x.
    Slows,
    /// Not faster than this many times 1x as long as it is in the list.
    AtMost(f64),
    /// Stopped when it appears, if Run Ahead was on.
    EndsRunAhead,
    /// The clock stands until the player has chosen.
    Holds,
}

/// A command had no effect when its time came.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub at: SimTime,
    /// The source of the command and its number there.
    pub source: u32,
    pub seq: u64,
    pub why: Phrase,
}

/// A line said on the loop. `at` is the moment it begins.
#[derive(Clone, Debug, PartialEq)]
pub struct Callout {
    /// Counted up in the campaign.
    pub number: u64,
    pub at: SimTime,
    pub speaker: Speaker,
    pub line: Phrase,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// A position by its id, such as `test-conductor`. The text pack has its title.
    Position(String),
    /// A `note` in a text that the player wrote. It is captioned as typed and never spoken.
    Procedure,
}

/// Where the agency believes a craft to be.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub craft: ObjectId,
    pub name: Phrase,
    /// What the place is measured from.
    pub frame: FrameId,
    pub estimate: State,
    /// Half the width of the band, m and m/s.
    pub uncertain: [f64; 2],
    /// When the last signal left it. Everything after that is worked out.
    pub reported: SimTime,
    /// The predicted path, in the same frame.
    pub path: Arc<[(SimTime, State)]>,
    pub in_contact: bool,
}
