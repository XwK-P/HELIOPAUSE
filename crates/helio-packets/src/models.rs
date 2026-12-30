//! What one owner has to ask of another while it computes. The owner of the answer implements the trait, and the scheduler hands it
//! over.

use crate::{Air, HeatFlow, Load};

/// The shape of a tank, from `sim-structure`, for whoever fills and empties it.
pub trait TankShape {
    /// How high this volume of liquid stands over the outlet, m (docs/simulation/03, STR-M2).
    fn depth(&self, volume: f64) -> f64;
    fn capacity(&self) -> f64;
}

/// The air at a place, from `sim-atmosphere`.
pub trait AirAt {
    /// Height over the sea in meters, and the campaign's time in seconds since J2000.
    fn air(&self, height: f64, seconds: f64) -> Air;
}

/// Heat from the outside into a tank, from the owner of heat. At The Stand a table does it.
pub trait HeatIntoTank {
    /// At this temperature of the wall.
    fn heat(&self, wall_temperature: f64, air: &Air) -> HeatFlow;
}

/// How much a part bears, from `sim-structure`, for `sim-failure`.
pub trait Strength {
    fn load(&self, inside: f64, outside: f64, temperature: f64) -> Load;
}
