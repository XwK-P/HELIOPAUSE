//! What a rocket exhaust looks like, worked out from the state of the gas at the nozzle.
//!
//! Runs once on the processor for a row of chamber pressures. The renderer keeps the result as a
//! table (distance, radius, chamber pressure) and marches rays through it.

pub mod glow;
pub mod inviscid;
pub mod table;
