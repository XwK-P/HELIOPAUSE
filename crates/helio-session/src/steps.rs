//! Which guided step and which term stand on the screen (docs/design/teaching/02, sections 2.2 and 2.6). It is fed with facts and
//! knows nothing else, so a test can feed it with a list.

use std::collections::{BTreeMap, BTreeSet};

use helio_content::acts::Thing;
use helio_content::{Happens, Holds, Texts};
use helio_ui::frame::Showing;

/// What is kept with the settings of the player, and not with the campaign.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    pub hidden: bool,
    /// The steps that have ended for good, by their ids.
    pub ended: BTreeSet<String>,
    /// The terms that have had their sentence, by their names.
    pub given: BTreeSet<String>,
}

/// What happened at one moment, and what holds since.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moment {
    /// In their order.
    pub happened: Vec<Happened>,
    pub begun: Vec<Holds>,
    pub ended: Vec<Holds>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    pub fact: Happens,
    /// Such as a channel or a place.
    pub thing: Option<String>,
    /// No act of the player, though the fact is one as a rule.
    pub by_itself: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Steps {
    kept: Kept,
    holding: BTreeSet<Holds>,
    showing: Showing,
}

impl Steps {
    pub fn new(kept: Kept) -> Steps {
        let showing = Showing { hidden: kept.hidden, ..Showing::default() };
        Steps { kept, showing, ..Steps::default() }
    }

    /// Takes in a moment. Two moments aren't the same as one with both.
    pub fn take(&mut self, texts: &Texts, moment: &Moment) {
        let _ = (texts, moment);
        unimplemented!("stand/game")
    }

    /// Ask, on a term, a step, a mark or a control. The answer stands in the row of the term until the next act. For a step without
    /// an `asked` of its own it is the first term that names the step, or else what the bracket stands around.
    pub fn ask(&mut self, texts: &Texts, thing: &Thing) {
        let _ = (texts, thing);
        unimplemented!("stand/game")
    }

    pub fn hide(&mut self, hidden: bool) {
        self.kept.hidden = hidden;
        self.showing.hidden = hidden;
    }

    /// The names of the keys, whenever they change or another device is used.
    pub fn call_keys(&mut self, keys: BTreeMap<String, String>) {
        self.showing.keys = keys;
    }

    /// Every row and every term is new again.
    pub fn show_all_again(&mut self) {
        self.kept.ended.clear();
        self.kept.given.clear();
    }

    /// What is due, whether the steps are hidden or not.
    pub fn due(&self) -> &Showing {
        &self.showing
    }

    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    pub fn holding(&self) -> &BTreeSet<Holds> {
        &self.holding
    }
}
