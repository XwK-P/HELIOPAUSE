//! What the engine gives the rest of the world: thrust and the PLUME packet.

use helio_math::{DVec3, G0, PI, clamp, exp, log, max, sqrt};
use helio_packets::{Exhaust, Plume, PropellantClass};

use crate::design::Engine;
use crate::jet::open_chamber;
use crate::performance::DISCHARGE;
use crate::run::EngineState;

/// Soot by mass at half pressure and above, and at a tenth and below (PRP-M22).
const SOOT: [f64; 2] = [2e-6, 1e-4];

impl Engine {
    /// What the load cell carries: the main nozzle and the turbine exhaust, N.
    pub fn thrust(&self, s: &EngineState, outside: f64) -> f64 {
        self.nozzle_thrust(s, outside) + G0 * s.flows.exhaust * self.exhaust_impulse
    }

    /// Thrust of the main nozzle, N.
    pub fn nozzle_thrust(&self, s: &EngineState, outside: f64) -> f64 {
        if s.flows.nozzle > 0.0 { self.main_thrust(self.pressure(s, outside), s.mixture, outside) } else { 0.0 }
    }

    /// Absolute chamber pressure, Pa. Never below `outside`, unlike the document's.
    pub fn pressure(&self, s: &EngineState, outside: f64) -> f64 {
        open_chamber(s.chamber_share() * self.rated.chamber_pressure, outside)
    }

    fn main_thrust(&self, pressure: f64, mixture: f64, outside: f64) -> f64 {
        let jet = self.jets.jet(mixture, pressure, outside);
        let vacuum = pressure * DISCHARGE * self.throat_area * jet.gas.thrust_coefficient;
        max(0.0, vacuum - outside * self.throat_area * jet.area_ratio)
    }

    /// The exhaust now. With no flow, everything that gives light, sound or force is exactly 0.
    pub fn plume(&self, s: &EngineState, outside: f64) -> Plume {
        let plume = self.exhaust(s.chamber_share(), s.mixture, s.flows.nozzle, outside);
        let tail_off = if s.running() { self.tail_off[s.valves.quick as usize] * clamp(s.chamber_share(), 0.0, 1.0) } else { s.tail_off };
        if s.flows.nozzle > 0.0 {
            return Plume { tail_off, ..plume };
        }
        Plume { tail_off, exit_mach: 0.0, exit_velocity: 0.0, thrust: 0.0, soot_fraction: 0.0, ..plume }
    }

    /// The exhaust in steady running at the rated chamber pressure and mixture ratio.
    pub fn rated_plume(&self, outside: f64) -> Plume {
        let (pressure, mixture) = (self.rated.chamber_pressure, self.design.mixture_ratio);
        let flow = pressure * DISCHARGE * self.throat_area / self.jets.cstar(mixture, pressure);
        Plume { tail_off: self.tail_off[0], ..self.exhaust(1.0, mixture, flow, outside) }
    }

    fn exhaust(&self, share: f64, mixture: f64, flow: f64, outside: f64) -> Plume {
        let pressure = open_chamber(share * self.rated.chamber_pressure, outside);
        let jet = self.jets.jet(mixture, pressure, outside);
        Plume {
            exit: DVec3::ZERO,
            direction: DVec3::ZERO,
            exhaust: Exhaust::default(),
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
            tail_off: 0.0,
            mixture_ratio: mixture,
            soot_fraction: soot(share),
            ambient_pressure: outside,
        }
    }

    /// Alcohol left in the engine that burns slowly at the nozzle lip after cutoff, kg/s.
    pub fn lazy_flow(&self, s: &EngineState) -> f64 {
        s.flows.leftover
    }

    pub fn exit_area(&self) -> f64 {
        PI * self.exit_radius * self.exit_radius
    }

    /// Heat flux at the throat at full pressure, W/m².
    pub fn throat_flux(&self, s: &EngineState) -> f64 {
        self.walls.throat_flux(s.walls[0])
    }
}

/// Fuel leads or lags and the film no longer mixes at low pressure, so soot rises (PRP-M22).
fn soot(share: f64) -> f64 {
    let low = clamp((0.5 - share) / 0.4, 0.0, 1.0);
    SOOT[0] * exp(low * log(SOOT[1] / SOOT[0]))
}
