//! The words that a player reads (docs/tech/06, section 7), and the guided steps.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use helio_record::Phrase;

use crate::acts::Spot;
use crate::bracket::Mark;
use crate::{Fact, Says};

/// A text pack in one language.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Texts {
    pub language: String,
    /// Every template by its key. What goes into it stands in braces by its place, as in `{measured}`. `{+gap}` puts a sign before
    /// the number, unless it is shown as 0. The minus is "−".
    pub words: BTreeMap<String, String>,
    /// In the order in which they are tried.
    pub steps: Vec<Step>,
    pub terms: Vec<Term>,
}

/// A sentence that the pack can't say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoWords {
    NoKey(String),
    /// Of this key, and the name in braces that the phrase doesn't fill.
    Unfilled(String, String),
}

impl Texts {
    /// Puts a phrase into words, with each number in its unit and with as many digits as its kind has.
    ///
    /// # Errors
    /// The pack has no such sentence, or the phrase leaves a place in it empty.
    pub fn say(&self, phrase: &Phrase) -> Result<String, NoWords> {
        let _ = phrase;
        unimplemented!("stand/content")
    }

    /// The name under this key. If the pack has none, as for a value of a text that the player wrote, it is the id with spaces and a
    /// capital (docs/design/procedures/01, section 1.3).
    pub fn named(&self, key: &str, id: &str) -> String {
        self.words.get(key).cloned().unwrap_or_else(|| {
            let mut letters = id.chars().map(|c| if matches!(c, '-' | '_') { ' ' } else { c });
            letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect()
        })
    }

    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|step| step.id == id)
    }

    pub fn term(&self, name: &str) -> Option<&Term> {
        self.terms.iter().find(|term| term.name == name)
    }
}

/// A row of the guided steps (docs/design/teaching/02, section 2.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub id: String,
    pub when: Vec<Says>,
    /// It has ended for good once one of these comes true.
    pub until: Vec<Fact>,
    pub at: Option<Mark>,
    /// The place to which it leads.
    pub leads: Option<Spot>,
    pub words: String,
    /// The same for a window that has no strip.
    pub at_without_strips: Option<Mark>,
    pub words_without_strips: Option<String>,
    /// What Ask on this step shows.
    pub asked: Option<String>,
}

/// A word of the glossary and its sentence (section 2.6).
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub name: String,
    /// The steps with which it comes up.
    pub with: Vec<String>,
    /// The step whose own sentence says what it means.
    pub given_by: Option<String>,
    pub when: Vec<Says>,
    pub words: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_without_a_name_is_its_id_with_spaces_and_a_capital() {
        let texts = Texts { words: BTreeMap::from([("given.duration".into(), "Run for".into())]), ..Texts::default() };
        assert_eq!(texts.named("given.duration", "duration"), "Run for");
        assert_eq!(texts.named("given.burn_after-drop", "burn_after-drop"), "Burn after drop");
        assert_eq!(texts.named("given.x", ""), "");
    }
}
