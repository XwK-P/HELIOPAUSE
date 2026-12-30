//! What passes between the owners of the physics (docs/simulation/00-foundations.md, section 6): one packet for each name in the
//! table there, as far as The Stand needs it, in SI units.
//!
//! No physics crate may depend on another. So whatever one of them has to know from another goes through a packet or through one of
//! the traits of `models`, and the scheduler carries it across.
#![no_std]
extern crate alloc;

mod air;
mod body;
mod fluid;
mod health;
pub mod models;
mod plume;
mod power;

pub use air::Air;
pub use body::{Force, Load, Mass, Station};
pub use fluid::{Contents, Flow, HeatFlow};
pub use health::{Change, Fault, Health};
pub use plume::{Exhaust, Expanded, Plume, PropellantClass};
pub use power::{Bus, Draw};
