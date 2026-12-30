//! Engines, plumes and tanks (docs/simulation/02-propulsion.md).
#![no_std]

mod chill;
mod combustion;
mod design;
mod jet;
mod performance;
mod readout;
mod run;
mod shaft;
mod tank;
mod valves;
mod wall;

pub use chill::cold;
pub use combustion::{ChamberGas, IdealNozzle, chamber_gas, ideal_nozzle};
pub use design::{ALCOHOL, Built, DENSITY, Engine, EngineDesign, OXYGEN, Rated, turbine};
pub use performance::{Delivered, Losses, deliver, separation_area, separation_margin, separation_ratio, streams};
pub use run::{Drawn, EngineState, Feed, Flows, Orders, Phase, TAIL_RESERVE, Trip};
pub use tank::{TankDesign, TankState};
pub use wall::WALL_LIMIT;

use helio_record::{Answer, NoAnswer, Question};

/// Any model of the document, by its id, or a whole `firing`. docs/tech/10, section 4, lists what each takes and gives.
///
/// # Errors
/// The question names something that this crate doesn't know, or asks for what can't be.
pub fn ask(question: &Question) -> Result<Answer, NoAnswer> {
    let _ = question;
    unimplemented!("stand/engine")
}
