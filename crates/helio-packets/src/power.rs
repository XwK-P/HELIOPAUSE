//! POWER.

use alloc::string::String;
use alloc::vec::Vec;

/// What one load of a part wants, such as `valves`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draw {
    pub load: String,
    pub power: f64,
    /// From 0 to 6. The highest number is switched off first.
    pub priority: u8,
}

/// An electric line and what hangs on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bus {
    /// W, the most that the supply gives.
    pub supply: f64,
    /// V. 0 when the line is dead.
    pub voltage: f64,
    pub draws: Vec<Draw>,
}
