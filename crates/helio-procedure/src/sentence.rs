//! The sentence view, the plan as fields and the limits as rows (docs/design/procedures/01, sections 1.2 to 1.4).

use alloc::string::String;
use alloc::vec::Vec;

use helio_record::{ChannelId, Phrase, Value};
use helio_units::Step;

use crate::{Channels, Procedure};

/// A line of the text as a sentence.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Its number (section 1.7).
    pub line: u32,
    /// How many blocks it stands in.
    pub depth: u32,
    pub words: Phrase,
}

/// A `given` line as a field.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    /// The controls that it sets, whose range, step and unit it has.
    pub sets: Vec<ChannelId>,
    pub default: Value,
    /// In SI units. Nothing if neither a control nor the schema knows one.
    pub range: Option<(f64, f64, Step)>,
    /// The text sets a control of it again later, so the field gives the first value alone.
    pub changes_during_the_run: bool,
}

impl Field {
    /// A value that somebody typed or dragged to, put on its step. If it was beyond the range, it goes to the end of that, and
    /// the second is true, so that the field can say so.
    pub fn takes(&self, typed: &Value) -> (Value, bool) {
        let _ = typed;
        unimplemented!("stand/procedures")
    }
}

/// A comparison in the `needs` of a gate or in a `limit` line, as a row.
#[derive(Clone, Debug, PartialEq)]
pub struct Limit {
    pub line: u32,
    /// Which of the comparisons on this line, from 0.
    pub row: u32,
    pub words: Phrase,
    pub channels: Vec<ChannelId>,
    /// The number in it that can be changed, SI. Nothing if there is none.
    pub number: Option<f64>,
}

/// Every line of a text, in its order.
pub fn sentences(procedure: &Procedure, on: &dyn Channels) -> Vec<Row> {
    let _ = (procedure, on);
    unimplemented!("stand/procedures")
}

pub fn fields(procedure: &Procedure, on: &dyn Channels) -> Vec<Field> {
    let _ = (procedure, on);
    unimplemented!("stand/procedures")
}

pub fn limits(procedure: &Procedure, on: &dyn Channels) -> Vec<Limit> {
    let _ = (procedure, on);
    unimplemented!("stand/procedures")
}
