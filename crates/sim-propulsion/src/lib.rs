//! Engines, plumes and tanks (docs/simulation/02-propulsion.md).
#![no_std]

mod chill;
mod combustion;
mod design;
mod flows;
mod jet;
mod performance;
mod readout;
mod run;
mod shaft;
mod tank;
mod wall;

pub use chill::cold;
pub use combustion::{ChamberGas, IdealNozzle, chamber_gas, ideal_nozzle};
pub use design::{ALCOHOL, Built, DENSITY, Engine, EngineDesign, OXYGEN, Rated, turbine};
pub use flows::Flows;
pub use performance::{Delivered, Losses, deliver, separation_area, separation_margin, separation_ratio, streams};
pub use run::{Drawn, EngineState, Feed, Orders, Phase, Trip};
pub use tank::{TankDesign, TankState};
pub use wall::WALL_LIMIT;
