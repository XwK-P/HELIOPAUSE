//! The checker: a text against the vehicle or the stand that it is to run (docs/tech/05, sections 5, 6 and 8).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_units::{Address, Dimension, Step};

use crate::Procedure;

/// What an address leads to.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    /// A reading, made of this many sensors.
    Measured {
        kind: Kind,
        sensors: u8,
    },
    /// A measured contact with its states.
    Contact(Vec<String>),
    /// An act without a value.
    Verb,
    Switch(Vec<String>),
    /// In SI units, with the finest change.
    Setting {
        min: f64,
        max: f64,
        step: Step,
    },
    /// `engine.design.chamber_pressure`: it never changes during a run.
    Design {
        kind: Kind,
        value: f64,
    },
    /// `oxygen.loads.vent`: the priority of a load.
    Priority,
}

/// What a value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Quantity(Dimension),
    Date,
    Count,
    Bool,
    /// One of the states of a channel.
    State,
}

/// The vehicle or the stand as the checker knows it. Whoever holds the content implements it.
pub trait Channels {
    /// Nothing if there is no such channel on it.
    fn at(&self, address: &Address) -> Option<Of>;

    /// The id of what stands there, such as `vehicle/1`, for the ranges of those `given` lines that set no control.
    fn schema(&self) -> &str;

    /// The compiled module of another Procedure that a text starts.
    fn module(&self, id: &str) -> Option<Arc<Module>>;
}

/// Why a text can't run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The number of the declaration or the statement (section 11).
    pub line: u32,
    /// Of the closed list in the pack's texts, such as `no-such-channel`.
    pub id: String,
    /// What it is about, such as `engine.chamber_pc[2]`.
    pub about: String,
}

/// What the machine runs. It is kept with the version for good.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// Of the text as it is written (section 3).
    pub source: [u8; 32],
    /// The logic hash (section 11).
    pub logic: [u8; 32],
    /// The logic hash without the numbers of the limits.
    pub form: [u8; 32],
    pub code: Vec<u32>,
    pub numbers: Vec<u64>,
    pub words: Vec<String>,
}

impl Hashed for Module {
    /// The logic hash stands for it, because the module follows from the text.
    fn walk(&self, d: &mut Digest) {
        self.logic.walk(d);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub module: Arc<Module>,
    /// It runs, and somebody should look at this.
    pub remarks: Vec<Problem>,
}

/// Checks a text against what it is to run and compiles it.
///
/// # Errors
/// Everything that is wrong with it, in the order of the lines.
pub fn check(procedure: &Procedure, on: &dyn Channels) -> Result<Checked, Vec<Problem>> {
    let _ = (procedure, on);
    unimplemented!("stand/procedures")
}
