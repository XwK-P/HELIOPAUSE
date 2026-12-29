//! What the tests of the project's own rules (`conformance/rules`) are made with. Each plants copies of a tiny repository,
//! some with one fault and some honest, and counts how often `cargo xtask` is wrong about them.

mod cases;
mod folder;
pub mod lab;
mod odd;
#[cfg(test)]
mod tried;

pub use cases::{Cases, Outcome, Tally, Wrong, ready, xtask};
pub use folder::{Folder, Planted};
pub use odd::Among;
