//! Engines, plumes and tanks (docs/simulation/02-propulsion.md).
#![no_std]

/// Placeholder until the real model lands: chamber pressure follows the valves with a lag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EngineState {
    pub chamber: f64,
}

impl EngineState {
    pub fn step(&mut self, firing: bool, dt: f64) {
        let target = if firing { 1.0 } else { 0.0 };
        self.chamber += (target - self.chamber) * helio_math::min(1.0, dt / 0.25);
    }
}
