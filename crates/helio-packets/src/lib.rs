//! Quantities that pass between physics owners (docs/simulation/00-foundations.md, section 6).
#![no_std]

/// What the exhaust is made of, which sets its color and how much soot it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PropellantClass {
    /// Liquid oxygen and 75% ethyl alcohol, 25% water.
    #[default]
    LoxAlcohol,
    LoxKerosene,
}

/// PLUME: one engine's exhaust at the nozzle exit plane. SI units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plume {
    pub propellant: PropellantClass,
    /// Nozzle exit radius, m.
    pub exit_radius: f64,
    /// Radius at which the flow leaves the wall, m. Equal to `exit_radius` when the nozzle flows full.
    pub separation_radius: f64,
    /// Angle between the nozzle wall and its axis at the exit, radians.
    pub exit_angle: f64,
    pub exit_pressure: f64,
    pub exit_temperature: f64,
    pub exit_mach: f64,
    pub exit_velocity: f64,
    /// Angle of the flow at the nozzle's lip from the axis, radians. It feeds the shock pattern.
    pub exit_angle: f64,
    /// Ratio of specific heats at the exit.
    pub gamma: f64,
    /// Specific gas constant, J/(kg K).
    pub gas_constant: f64,
    pub mass_flow: f64,
    pub thrust: f64,
    /// Oxidizer to fuel mass ratio.
    pub mixture_ratio: f64,
    /// Mass fraction of soot at the exit.
    pub soot_fraction: f64,
    /// Outside pressure the plume expands into, Pa.
    pub ambient_pressure: f64,
}
