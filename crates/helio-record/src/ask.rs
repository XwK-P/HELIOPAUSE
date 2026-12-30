//! One way to put a question to any model of the simulation documents. A test asks for a figure by the names of the document and
//! needs no other type of the crate that answers, so it can be written before the crate is.
//!
//! Every crate that computes a model has a function `ask`. docs/tech/10, section 4, lists what each model takes and gives.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Value;

/// A model by its id, such as `PRP-M5`, and what goes into it by name. SI units, angles in radians.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Question {
    pub model: String,
    pub given: BTreeMap<String, Value>,
}

impl Question {
    pub fn of(model: &str) -> Question {
        Question { model: model.into(), given: BTreeMap::new() }
    }

    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Question {
        self.given.insert(name.into(), value.into());
        self
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        self.given.get(name)?.number()
    }

    pub fn name(&self, name: &str) -> Option<&str> {
        self.given.get(name)?.name()
    }
}

/// What a model gives, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Answer {
    pub values: BTreeMap<String, Value>,
    /// What changes with time: seconds from the start of the question, going up, and the value.
    pub traces: BTreeMap<String, Vec<(f64, f64)>>,
}

impl Answer {
    pub fn number(&self, name: &str) -> Option<f64> {
        self.values.get(name)?.number()
    }

    pub fn name(&self, name: &str) -> Option<&str> {
        self.values.get(name)?.name()
    }

    pub fn trace(&self, name: &str) -> Option<&[(f64, f64)]> {
        self.traces.get(name).map(Vec::as_slice)
    }
}

/// Why a question has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// This crate has no such model.
    UnknownModel,
    /// The model takes nothing of this name.
    UnknownName(String),
    /// It can't do without this.
    Missing(String),
    /// Past the range that the document gives for it.
    OutOfRange(String),
    /// No such thing can exist, by the id of the reason, such as `chamber-too-short`.
    Impossible(String),
}
