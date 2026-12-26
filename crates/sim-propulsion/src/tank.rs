//! PRP-M17 reduced to one gas zone: a ground tank fed by the site's own nitrogen for a minute at most.

use helio_math::{ATM, G0, clamp, digest::Digest, max, min, sqrt};

/// Feed line of 100 mm bore, m².
const LINE_AREA: f64 = 0.00785;
/// J/(kg K).
const NITROGEN: f64 = 296.8;
/// The regulator closes the gap to its setting in this time, s (PRP-M17).
const REGULATOR_TIME: f64 = 0.1;
/// Most nitrogen the regulator passes, kg/s.
const REGULATOR_LIMIT: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankDesign {
    pub volume: f64,
    pub area: f64,
    /// Liquid when full, kg.
    pub capacity: f64,
    pub density: f64,
    /// Kept from shortly before the ignition command until the valves have shut, Pa. At other times the vent is
    /// open.
    pub flight_pressure: f64,
    /// Relief while pressurized, Pa.
    pub relief: f64,
    pub vent_area: f64,
    /// Liquid that boils off at rest, kg/s.
    pub boil_off: f64,
    pub vapor_constant: f64,
    pub gas_temperature: f64,
    /// Outlet above the pump, m.
    pub height: f64,
}

impl TankDesign {
    /// Sized with its neighbor for 60 s of the 93 kN engine. Diameter 1.1 m, frosted bare metal.
    pub const OXYGEN: TankDesign = TankDesign {
        volume: 1.56,
        area: 0.95,
        capacity: 1560.0,
        density: 1141.0,
        flight_pressure: 2.4e5,
        relief: 2.9e5,
        vent_area: 9e-4,
        // 10 g/s from each of the 6 m² of bare metal in still air (first-static-firing, section 2).
        boil_off: 0.06,
        vapor_constant: 251.5,
        gas_temperature: 120.0,
        height: 3.0,
    };
    pub const ALCOHOL: TankDesign = TankDesign {
        volume: 1.60,
        area: 0.95,
        capacity: 1200.0,
        density: 856.0,
        flight_pressure: 2.2e5,
        relief: 2.7e5,
        vent_area: 9e-4,
        boil_off: 0.0,
        vapor_constant: 217.0,
        gas_temperature: 285.0,
        height: 3.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TankState {
    pub liquid: f64,
    pub nitrogen: f64,
    pub vapor: f64,
    pub vent_open: bool,
    /// Gas leaving through the vent, kg/s.
    pub vent_flow: f64,
}

impl TankDesign {
    /// Full of liquid, with its own vapor or nitrogen above it under an open vent.
    pub fn full(&self) -> TankState {
        let gas = |r: f64| ATM * (self.volume - self.capacity / self.density) / (r * self.gas_temperature);
        let boils = self.boil_off > 0.0;
        TankState {
            liquid: self.capacity,
            nitrogen: if boils { 0.0 } else { gas(NITROGEN) },
            vapor: if boils { gas(self.vapor_constant) } else { 0.0 },
            vent_open: true,
            vent_flow: 0.0,
        }
    }

    fn gas_volume(&self, s: &TankState) -> f64 {
        self.volume - s.liquid / self.density
    }

    pub fn pressure(&self, s: &TankState) -> f64 {
        (s.nitrogen * NITROGEN + s.vapor * self.vapor_constant) * self.gas_temperature / self.gas_volume(s)
    }

    /// At the pump while `flow` runs (PRP-M8).
    pub fn inlet_pressure(&self, s: &TankState, flow: f64) -> f64 {
        let lost = 5.0 * flow * flow / (2.0 * self.density * LINE_AREA * LINE_AREA);
        self.pressure(s) + self.density * G0 * (self.height + s.liquid / (self.density * self.area)) - lost
    }

    pub fn level(&self, s: &TankState) -> f64 {
        s.liquid / self.capacity
    }

    /// `drawn` is the liquid that left in this step, kg, and `filled` what came in.
    pub fn step(&self, s: &mut TankState, pressurize: bool, drawn: f64, filled: f64, dt: f64) {
        let pressure = self.pressure(s);
        let limit = if s.vent_open { self.flight_pressure + 1e4 } else { self.relief };
        s.vent_open = !pressurize || pressure > limit;
        s.vent_flow = if s.vent_open { self.vent_rate(pressure, s) } else { 0.0 };
        let gas = s.nitrogen + s.vapor;
        let vapor_share = s.vapor / gas;
        let short = max(0.0, self.flight_pressure - pressure);
        let wanted = short * self.gas_volume(s) / (NITROGEN * self.gas_temperature * REGULATOR_TIME);
        let fed = if pressurize { min(wanted, REGULATOR_LIMIT) } else { 0.0 };
        // Pressure above the liquid's own vapor pressure stops the boiling.
        let boiled = self.boil_off * clamp((1.6e5 - pressure) / 0.2e5, 0.0, 1.0);
        s.nitrogen += dt * (fed - s.vent_flow * (1.0 - vapor_share));
        s.vapor += dt * (boiled - s.vent_flow * vapor_share);
        s.liquid = max(0.0, s.liquid + filled - drawn - boiled * dt);
    }

    fn vent_rate(&self, pressure: f64, s: &TankState) -> f64 {
        let density = (s.nitrogen + s.vapor) / self.gas_volume(s);
        let slow = sqrt(2.0 * density * max(0.0, pressure - ATM));
        let choked = 0.685 * sqrt(pressure * density);
        0.8 * self.vent_area * min(slow, choked)
    }
}

impl TankState {
    pub fn digest(&self, d: &mut Digest) {
        let TankState { liquid, nitrogen, vapor, vent_open, vent_flow } = *self;
        d.numbers(&[liquid, nitrogen, vapor, vent_flow]);
        d.word(vent_open as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prp_m17_the_regulator_holds_flight_pressure_while_liquid_leaves() {
        let t = TankDesign::OXYGEN;
        let mut s = t.full();
        for _ in 0..600 {
            t.step(&mut s, true, 0.0, 0.0, 0.01);
        }
        for _ in 0..3000 {
            t.step(&mut s, true, 0.244, 0.0, 0.01);
        }
        assert!((t.pressure(&s) / t.flight_pressure - 1.0).abs() < 0.03, "{}", t.pressure(&s));
        assert!((t.capacity - s.liquid - 732.0).abs() < 1.0);
    }

    #[test]
    fn prp_m22_an_open_vent_passes_what_boils_off_and_shuts_for_pressurization() {
        let t = TankDesign::OXYGEN;
        let mut s = t.full();
        for _ in 0..2000 {
            t.step(&mut s, false, 0.0, 0.0, 0.01);
            assert!((1.0e5..1.05e5).contains(&t.pressure(&s)));
        }
        assert!((s.vent_flow / t.boil_off - 1.0).abs() < 0.02, "{}", s.vent_flow);
        for _ in 0..300 {
            t.step(&mut s, true, 0.0, 0.0, 0.01);
            assert_eq!(s.vent_flow, 0.0);
        }
        assert!((t.pressure(&s) / t.flight_pressure - 1.0).abs() < 0.01, "{}", t.pressure(&s));
    }
}
