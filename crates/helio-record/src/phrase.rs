//! What a player is told, before it is put into words. The simulation and the views say which sentence it is and what goes into
//! it, and the text pack has the words (docs/tech/06, section 7). So a wording can change without the program, and no two parts
//! of the program word one thing in two ways.

use alloc::string::String;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_time::{SimDuration, SimTime};

use crate::{ChannelId, Quantity};

/// Something that a sentence has a place for.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// A number in SI units. The quantity gives it its unit and its digits.
    Quantity(f64, Quantity),
    /// A plain number, such as that of an engine.
    Count(u64),
    /// The id of a name, for which the text pack or a definition has the word: a part, a metal, a gate.
    Name(String),
    Channel(ChannelId),
    /// The player's own words, or those of a Procedure. They stand there as they are.
    Text(String),
    Date(SimTime),
    Time(SimDuration),
    Phrase(Phrase),
}

/// A sentence of the text pack by its key, such as `trace.engine-limit.pump-speed`, and what goes into its places by their names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Phrase {
    pub key: String,
    pub with: Vec<(String, Said)>,
}

impl Phrase {
    pub fn new(key: &str) -> Phrase {
        Phrase { key: key.into(), with: Vec::new() }
    }

    pub fn with(mut self, place: &str, said: Said) -> Phrase {
        self.with.push((place.into(), said));
        self
    }

    pub fn said(&self, place: &str) -> Option<&Said> {
        self.with.iter().find(|(name, _)| name == place).map(|(_, said)| said)
    }
}

impl Hashed for Phrase {
    fn walk(&self, d: &mut Digest) {
        d.text(&self.key);
        self.with.walk(d);
    }
}

impl Hashed for Said {
    fn walk(&self, d: &mut Digest) {
        match self {
            Said::Quantity(value, quantity) => {
                d.word(1);
                d.number(*value);
                quantity.walk(d);
            }
            Said::Count(count) => {
                d.word(2);
                d.word(*count);
            }
            Said::Name(name) => {
                d.word(3);
                d.text(name);
            }
            Said::Channel(channel) => {
                d.word(4);
                channel.walk(d);
            }
            Said::Text(text) => {
                d.word(5);
                d.text(text);
            }
            Said::Date(date) => {
                d.word(6);
                date.walk(d);
            }
            Said::Time(time) => {
                d.word(7);
                time.walk(d);
            }
            Said::Phrase(phrase) => {
                d.word(8);
                phrase.walk(d);
            }
        }
    }
}
