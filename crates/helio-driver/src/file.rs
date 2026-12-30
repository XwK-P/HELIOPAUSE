//! A campaign that a file keeps (docs/tech/04, sections 2 to 5). The driver holds the file, and nobody else writes to it.
//!
//! While the campaign runs, each real second of `advance` writes what has happened, the commands from outside and the drafts that
//! have changed, also when nothing did. A World is kept at every gate, when a request asks for it, and by itself from time to time.

use std::path::Path;
use std::sync::Arc;

use helio_core::campaign::{StaticData, World};
use helio_record::Rules;
use helio_save::{File, Trouble};

use super::campaign::Campaign;

impl Campaign {
    /// A new campaign on its first day, in a file of its own. The name of the file is its name.
    ///
    /// # Errors
    /// The file is there already or can't be written.
    pub fn create(data: Arc<StaticData>, seed: u64, rules: Rules, path: &Path) -> Result<Campaign, Trouble> {
        let world = World::first_day(&data, seed, rules);
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let file = File::create(path, &name, &world)?;
        Ok(Campaign::begin(data, world, Some(file)))
    }

    /// Goes on where a file ends, also after a crash: with its clock, its drafts and its gates, and with everything that has
    /// happened in the log.
    ///
    /// # Errors
    /// It can't be opened, and what can be done about it.
    pub fn open(data: Arc<StaticData>, path: &Path) -> Result<Campaign, Trouble> {
        let _ = (data, path);
        unimplemented!("stand/saves")
    }

    /// Writes what has happened since the last time, and keeps a World where one is due. `advance` calls it after each real second,
    /// and whatever goes back or keeps by a name calls it first.
    #[expect(dead_code, reason = "stand/runtime calls it from advance")]
    pub(crate) fn write(&mut self) {
        if self.file.is_some() {
            unimplemented!("stand/saves")
        }
    }

    /// The names under which the player has kept the campaign, the last one first. `Request::Load` goes back to one.
    pub fn saved(&self) -> Vec<String> {
        unimplemented!("stand/saves")
    }

    /// Why the last second isn't in the file. Nothing if it is, and nothing without a file.
    pub fn trouble(&self) -> Option<&Trouble> {
        self.trouble.as_ref()
    }
}
