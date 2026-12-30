//! PLUME: what leaves an engine (docs/simulation/02-propulsion.md, section 5).

use helio_math::{DVec3, max, pow, sqrt};

/// What the exhaust is made of, which sets its color and how much soot it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PropellantClass {
    /// Liquid oxygen and 75% ethyl alcohol, 25% water.
    #[default]
    LoxAlcohol,
    LoxKerosene,
}

/// Shares of the molecules at the nozzle exit. The rest, such as nitrogen, is what they lack to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Exhaust {
    pub water: f64,
    pub carbon_dioxide: f64,
    pub carbon_monoxide: f64,
    pub hydrogen: f64,
}

/// One engine's exhaust at the nozzle exit plane. SI units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plume {
    /// The middle of the exit and the way the gas goes, a unit vector, in the frame of the vehicle or the stand. Both are zero for
    /// an engine that the scene has a place for.
    pub exit: DVec3,
    pub direction: DVec3,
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
    /// Ratio of specific heats at the exit.
    pub gamma: f64,
    /// Specific gas constant, J/(kg K).
    pub gas_constant: f64,
    pub mass_flow: f64,
    /// Of the main nozzle, N.
    pub thrust: f64,
    /// Thrust still to come once the valves are told to close, in seconds of rated thrust. While the engine
    /// runs, what a cutoff now would leave.
    pub tail_off: f64,
    /// Oxidizer to fuel mass ratio.
    pub mixture_ratio: f64,
    /// All zero where nobody has worked it out.
    pub exhaust: Exhaust,
    /// Mass fraction of soot at the exit. It rises fifty times as the pressure falls at start and shutdown.
    pub soot_fraction: f64,
    /// Outside pressure the plume expands into, Pa.
    pub ambient_pressure: f64,
}

/// The jet once it has settled to outside pressure, before it mixes with air (PRP-M21).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Expanded {
    pub mach: f64,
    pub temperature: f64,
    pub speed: f64,
}

impl Plume {
    /// Zero when nothing flows.
    pub fn expanded(&self) -> Expanded {
        if self.exit_mach <= 0.0 || self.ambient_pressure <= 0.0 {
            return Expanded::default();
        }
        let g = self.gamma;
        let squeeze = pow(self.exit_pressure / self.ambient_pressure, (g - 1.0) / g);
        let total = 1.0 + 0.5 * (g - 1.0) * self.exit_mach * self.exit_mach;
        let mach = sqrt(max(0.0, 2.0 / (g - 1.0) * (total * squeeze - 1.0)));
        let temperature = self.exit_temperature / squeeze;
        Expanded { mach, temperature, speed: mach * sqrt(g * self.gas_constant * temperature) }
    }
}
