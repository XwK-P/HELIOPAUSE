//! What the engine gives the rest of the world: thrust and the PLUME packet.

use helio_math::{G0, PI, max, sqrt};
use helio_packets::{Plume, PropellantClass};

use crate::design::{ALCOHOL, Engine};
use crate::performance::DISCHARGE;
use crate::run::EngineState;

/// Soot by mass at rated conditions, and in the cold flame at start and shutdown (unconfirmed). Alcohol with
/// a quarter water makes almost none.
const SOOT: [f64; 2] = [5e-5, 1e-3];

impl Engine {
    /// Thrust of the main nozzle and the turbine exhaust, N.
    pub fn thrust(&self, s: &EngineState, outside: f64) -> f64 {
        self.main_thrust(s.pressure(), s.mixture, outside) + G0 * s.flows.exhaust * self.exhaust_impulse
    }

    fn main_thrust(&self, pressure: f64, mixture: f64, outside: f64) -> f64 {
        let jet = self.jets.jet(mixture, pressure, outside);
        let vacuum = pressure * DISCHARGE * self.throat_area * jet.gas.thrust_coefficient;
        max(0.0, vacuum - outside * self.throat_area * jet.area_ratio)
    }

    pub fn plume(&self, s: &EngineState, outside: f64) -> Plume {
        self.exhaust(s.pressure(), s.mixture, s.flows.nozzle, outside)
    }

    /// The exhaust in steady running at the rated chamber pressure and mixture ratio.
    pub fn rated_plume(&self, outside: f64) -> Plume {
        let (pressure, mixture) = (self.rated.chamber_pressure, self.design.mixture_ratio);
        let flow = pressure * DISCHARGE * self.throat_area / self.jets.cstar(mixture, pressure);
        self.exhaust(pressure, mixture, flow, outside)
    }

    fn exhaust(&self, pressure: f64, mixture: f64, flow: f64, outside: f64) -> Plume {
        let jet = self.jets.jet(mixture, pressure, outside);
        let share = self.share_of_rated(pressure, outside);
        Plume {
            propellant: PropellantClass::LoxAlcohol,
            exit_radius: self.exit_radius,
            separation_radius: self.exit_radius * sqrt(jet.area_ratio / self.design.area_ratio),
            exit_angle: self.design.exit_angle,
            exit_pressure: pressure * jet.gas.pressure_ratio,
            exit_temperature: jet.gas.temperature,
            exit_mach: jet.gas.mach,
            exit_velocity: jet.gas.velocity(),
            gamma: jet.gas.gamma,
            gas_constant: jet.gas.gas_constant,
            mass_flow: flow,
            thrust: self.main_thrust(pressure, mixture, outside),
            mixture_ratio: mixture,
            soot_fraction: helio_math::lerp(SOOT[1], SOOT[0], helio_math::min(1.0, 3.0 * share)),
            ambient_pressure: outside,
        }
    }

    /// Alcohol burning slowly in the open air below the nozzle, kg/s.
    pub fn lazy_flow(&self, s: &EngineState) -> f64 {
        s.flows.lost[ALCOHOL] * s.lazy_flame
    }

    pub fn exit_area(&self) -> f64 {
        PI * self.exit_radius * self.exit_radius
    }

    /// Steady heat flux at the throat, W/m².
    pub fn throat_flux(&self, s: &EngineState) -> f64 {
        self.walls.throat_flux(s.walls[0])
    }
}
