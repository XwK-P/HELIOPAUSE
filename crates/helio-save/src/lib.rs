//! The campaign file (docs/tech/04). Nobody else opens it. It takes what leaves the core once a second, keeps whole Worlds from
//! time to time, and gives a World back that goes on as if nothing had been.
//!
//! The browser version keeps no campaign. SQLite is a library for every other target than `wasm32`, and there `create` and `open`
//! refuse with [`Trouble::NoFiles`].

use std::path::Path;

use helio_command::{Definition, Stamped};
use helio_core::campaign::World;
use helio_record::{Event, EventId, HistoryBatch, Link};
use helio_time::SimTime;

/// One campaign, open for writing.
pub struct File(());

/// What one real second leaves behind, written in one transaction.
#[derive(Clone, Debug, Default)]
pub struct Second {
    /// Where the clock has got to.
    pub reached: SimTime,
    /// From outside the World.
    pub commands: Vec<Stamped>,
    pub definitions: Vec<Definition>,
    /// Those that were changed, by their numbers. Nothing for one that was thrown away.
    pub drafts: Vec<(u32, Option<String>)>,
    pub history: HistoryBatch,
}

/// Why a World is kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The newest two are kept.
    Auto,
    /// By the event of its gate.
    Gate(EventId),
    /// The player asked.
    Named(String),
}

/// What an open file gives.
#[derive(Clone, Debug)]
pub struct Opened {
    /// The newest World that was read back and found whole.
    pub world: World,
    /// From after it, in their order. Applied to that World, they lead to `reached`.
    pub commands: Vec<Stamped>,
    pub reached: SimTime,
    /// How far another core version has written, so that this one can't do it again. Then `commands` is empty.
    pub lost_since: Option<SimTime>,
    /// By their numbers.
    pub drafts: Vec<(u32, String)>,
    /// The number of the next draft. No draft had it, also none that was thrown away.
    pub next_draft: u32,
}

#[derive(Debug)]
pub enum Trouble {
    System(std::io::Error),
    /// Another program has it open.
    InUse,
    /// A newer version of the game wrote it.
    Newer,
    /// What can't be read any more, and the backup that opens instead.
    Damaged(String, Option<std::path::PathBuf>),
    /// The disk is full. What was written before is whole.
    Full,
    /// This program has no files, as in a browser.
    NoFiles,
}

/// A World as bytes. Real numbers keep every bit.
pub fn encoded(world: &World) -> Vec<u8> {
    let _ = world;
    unimplemented!("stand/saves")
}

/// # Errors
/// The bytes are no World.
pub fn decoded(bytes: &[u8]) -> Result<World, Trouble> {
    let _ = bytes;
    unimplemented!("stand/saves")
}

/// An event as the file has it, without its causes (docs/design/record/03, section 3.2).
pub fn event_row(event: &Event) -> Vec<u8> {
    let _ = event;
    unimplemented!("stand/saves")
}

/// One cause of an event as the file has it.
pub fn link_row(link: &Link) -> Vec<u8> {
    let _ = link;
    unimplemented!("stand/saves")
}

impl File {
    /// A new campaign.
    ///
    /// # Errors
    /// The file is there already or can't be written.
    pub fn create(path: &Path, name: &str, world: &World) -> Result<File, Trouble> {
        let _ = (path, name, world);
        unimplemented!("stand/saves")
    }

    /// Opens a campaign, also after a crash.
    ///
    /// # Errors
    /// It can't be opened, and what can be done about it.
    pub fn open(path: &Path) -> Result<(File, Opened), Trouble> {
        let _ = path;
        unimplemented!("stand/saves")
    }

    /// Writes one second. When it returns, a loss of power takes nothing of it. Rows that are there already are left alone.
    ///
    /// # Errors
    /// It isn't written.
    pub fn write(&mut self, second: &Second) -> Result<(), Trouble> {
        let _ = second;
        unimplemented!("stand/saves")
    }

    /// Keeps a World, reads it back and compares.
    ///
    /// # Errors
    /// It isn't kept.
    pub fn keep(&mut self, why: &Keep, world: &World) -> Result<(), Trouble> {
        let _ = (why, world);
        unimplemented!("stand/saves")
    }

    /// The gates and names that can be gone back to, with their dates.
    ///
    /// # Errors
    /// The file can't be read.
    pub fn kept(&self) -> Result<Vec<(Keep, SimTime)>, Trouble> {
        unimplemented!("stand/saves")
    }

    /// Goes back to a World that was kept, and takes away every later command and row in one transaction. Drafts stay.
    ///
    /// # Errors
    /// There is no such World, or it can't be read.
    pub fn go_back(&mut self, to: &Keep) -> Result<World, Trouble> {
        let _ = to;
        unimplemented!("stand/saves")
    }

    /// Everything that has happened, in the order of its rows.
    ///
    /// # Errors
    /// The file can't be read.
    pub fn history(&self) -> Result<HistoryBatch, Trouble> {
        unimplemented!("stand/saves")
    }

    /// Every command from outside the World, in their order.
    ///
    /// # Errors
    /// The file can't be read.
    pub fn commands(&self) -> Result<Vec<Stamped>, Trouble> {
        unimplemented!("stand/saves")
    }

    /// A closed copy, for a backup or as a campaign of its own.
    ///
    /// # Errors
    /// It can't be written.
    pub fn copy(&self, to: &Path) -> Result<(), Trouble> {
        let _ = to;
        unimplemented!("stand/saves")
    }
}
