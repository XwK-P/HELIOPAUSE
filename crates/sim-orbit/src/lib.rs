//! Orbits and coasting flight (docs/simulation/01-orbital-mechanics.md).
#![no_std]
extern crate alloc;

mod coast;
mod dop853;
mod events;
mod field;
mod step;
#[cfg(test)]
mod tests;

pub use coast::{Coast, Flight, Leg, NoLeg, Sides};
pub use events::{Event, EventKind};
pub use field::Bulk;
