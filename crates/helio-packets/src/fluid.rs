//! FLUID and HEAT.

/// FLUID: what a tank or a bottle holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contents {
    pub liquid: f64,
    /// The gas that presses on it, kg. In a bottle it is all there is.
    pub gas: f64,
    /// Of the liquid, as vapor among the gas, kg.
    pub vapor: f64,
    /// Of the gas, Pa.
    pub pressure: f64,
    pub liquid_temperature: f64,
    pub gas_temperature: f64,
    /// How high the liquid stands over the outlet, m.
    pub depth: f64,
}

/// FLUID: what runs through a line or a hole.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    /// kg/s, out of where it comes from.
    pub mass: f64,
    pub temperature: f64,
    pub pressure: f64,
    /// m/s.
    pub speed: f64,
}

/// HEAT: into one part.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeatFlow {
    /// W.
    pub power: f64,
    /// m², over which it goes in.
    pub area: f64,
}
