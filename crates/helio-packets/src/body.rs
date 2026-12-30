//! MASS, FORCE and LOAD.

use alloc::string::String;
use alloc::vec::Vec;

use helio_math::DVec3;

/// MASS: of a vehicle, or of whatever hangs on a stand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mass {
    pub mass: f64,
    /// In the frame of the vehicle, m.
    pub center: DVec3,
    /// About the center: xx, yy, zz, xy, yz, zx, in kg m².
    pub inertia: [f64; 6],
    /// kg/s. It is below zero while the engines run.
    pub rate: f64,
}

/// FORCE: of one source, such as an engine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Force {
    /// N, in the frame of the vehicle.
    pub force: DVec3,
    /// N m, about the point where it acts.
    pub moment: DVec3,
    pub at: DVec3,
}

/// LOAD: at one named place of the structure, such as `skin` of a tank.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Station {
    pub name: String,
    /// Positive in compression, N.
    pub axial: f64,
    /// N m.
    pub bending: f64,
    /// Inside less outside, Pa.
    pub pressure: f64,
    pub temperature: f64,
    /// The highest stress and what the metal bears at this temperature, Pa.
    pub stress: f64,
    pub strength: f64,
}

impl Station {
    /// How much of what it bears is used. The limit is 1.
    pub fn used(&self) -> f64 {
        if self.strength > 0.0 { self.stress / self.strength } else { 0.0 }
    }
}

/// LOAD: of one part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Load {
    /// m/s², what an accelerometer reads there.
    pub acceleration: DVec3,
    pub stations: Vec<Station>,
}
