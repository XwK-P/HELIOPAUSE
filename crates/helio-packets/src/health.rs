//! HEALTH: the true copy, which only the models get. What the agency has found out goes to the views as events and readings.

use alloc::string::String;
use alloc::vec::Vec;

/// What a fault or wear does to a part. The model that owns the part knows what to make of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// Times what it should be, such as `efficiency` of a pump.
    Times { what: String, factor: f64 },
    /// More than it should be, in SI units, such as a sensor that reads too high.
    Plus { what: String, by: f64 },
    /// A valve or a pointer stays where it is, from 0 to 1.
    Stuck(f64),
    /// A valve takes so many times as long.
    Slow(f64),
    /// A hole or a valve that doesn't close, m².
    Hole(f64),
    /// It does nothing any more.
    Dead,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    /// The row of the failure table, 1 for F01. `helio-record` has the names.
    pub mechanism: u8,
    /// What of the part it sits in, such as `oxygen-valve`.
    pub component: String,
    pub change: Change,
}

/// Of one unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Health {
    /// 1 for sound and 0 for lost.
    pub condition: f64,
    pub faults: Vec<Fault>,
}

impl Default for Health {
    fn default() -> Health {
        Health { condition: 1.0, faults: Vec::new() }
    }
}

impl Health {
    /// All that is wrong with one component.
    pub fn of(&self, component: &str) -> impl Iterator<Item = &Fault> {
        self.faults.iter().filter(move |fault| fault.component == component)
    }
}
