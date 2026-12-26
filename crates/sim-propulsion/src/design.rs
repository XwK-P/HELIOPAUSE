//! PRP-M4, M5 and M18: from choices to one built engine, with the numbers live flight reads.

use helio_math::{G0, PI, chance, pow, sqrt};

use crate::jet::JetMap;
use crate::performance::{DISCHARGE, Delivered, Losses, deliver};
use crate::wall::Walls;

/// Order used for every pair of propellant values: oxidizer, then fuel.
pub const OXYGEN: usize = 0;
pub const ALCOHOL: usize = 1;

/// Liquid density, kg/m³ (PRP-M17).
pub const DENSITY: [f64; 2] = [1141.0, 856.0];
const PUMP_EFFICIENCY: [f64; 2] = [0.75, 0.73];
/// Pump discharge over chamber pressure for a peroxide turbine (PRP-M5).
const DISCHARGE_RATIO: [f64; 2] = [1.45, 1.65];
/// The part of that spent across the injector.
const INJECTOR_DROP: f64 = 0.20;

/// 76% hydrogen peroxide through a catalyst: heat capacity, exponent, temperature (PRP-M5).
const STEAM: (f64, f64, f64) = (1700.0, 1.297, 686.0);
const TURBINE_EFFICIENCY: f64 = 0.45;
const TURBINE_PRESSURE_RATIO: f64 = 18.0;

/// What a designer picks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineDesign {
    /// Main chamber alone, N.
    pub vacuum_thrust: f64,
    pub chamber_pressure: f64,
    pub mixture_ratio: f64,
    pub area_ratio: f64,
    /// Chamber volume over throat area, m.
    pub characteristic_length: f64,
    pub combustion_efficiency: f64,
    pub film: f64,
    /// Pressure at the pump inlets, Pa.
    pub inlet_pressure: [f64; 2],
    /// rad/s.
    pub pump_speed: f64,
    /// Spool time of PRP-M7, s.
    pub spool_time: f64,
    /// Nozzle wall angle at the exit, radians.
    pub exit_angle: f64,
    /// Liquid held between the main valves and the injector face, kg.
    pub dribble: [f64; 2],
}

impl EngineDesign {
    /// The engine of the first static firing, of the size and kind of Viking's XLR10 (1951).
    ///
    /// Thrust, propellants and the peroxide turbine are that engine's. No published chamber pressure or
    /// mixture ratio for it was found, so these are ours, close to the Redstone A-7 of PRP-V3 (21.9 bar,
    /// 1.32), and give 93 kN at sea level from the throat drawn in `helio-shape`.
    pub fn alcohol_93_kn() -> EngineDesign {
        EngineDesign {
            vacuum_thrust: 105_760.0,
            chamber_pressure: 19.0e5,
            mixture_ratio: 1.30,
            area_ratio: 3.6,
            characteristic_length: 1.0,
            // Two liquids injected (PRP-M2).
            combustion_efficiency: 0.975,
            film: 0.10,
            inlet_pressure: [2.7e5, 2.4e5],
            // 10,000 rpm (unconfirmed).
            pump_speed: 1047.2,
            // Gas generator or peroxide turbine (PRP-M7).
            spool_time: 0.35,
            // 14° for an 80% bell of area ratio 4 or less, from contour() in check_02_propulsion.py.
            exit_angle: 14.0 * PI / 180.0,
            // Half a liter of oxygen and a liter of alcohol behind the injector (unconfirmed).
            dribble: [0.6, 0.86],
        }
    }

    fn losses(&self, throat_radius: f64) -> Losses {
        Losses { combustion_efficiency: self.combustion_efficiency, film: self.film, throat_radius }
    }

    /// Step 2 of PRP-M4: the throat that gives the vacuum thrust.
    pub fn throat_radius(&self) -> f64 {
        let mut diameter = 0.1;
        for _ in 0..8 {
            let d = deliver(&self.losses(0.5 * diameter), self.mixture_ratio, self.chamber_pressure, self.area_ratio);
            diameter = sqrt(4.0 * self.vacuum_thrust / (PI * DISCHARGE * self.chamber_pressure * d.thrust_coefficient));
        }
        0.5 * diameter
    }
}

/// How one built engine differs from its drawings, as fractions (PRP-M18). Fixed when it is built.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Built {
    pub combustion: f64,
    pub throat_area: f64,
    pub injector_drop: [f64; 2],
    pub pump_efficiency: f64,
    pub mixture: f64,
    pub spool_time: f64,
}

impl Built {
    pub fn draw(seed: u64, serial: u64) -> Built {
        let d = |k| chance::normal(seed, 0x0200 + serial, k);
        Built {
            combustion: 0.005 * d(0),
            throat_area: 0.005 * d(1),
            injector_drop: [0.05 * d(2), 0.05 * d(3)],
            pump_efficiency: 0.01 * d(4),
            mixture: 0.015 * d(5),
            spool_time: 0.05 * d(6),
        }
    }
}

/// Design-point values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rated {
    pub chamber_pressure: f64,
    /// Oxygen and alcohol, kg/s.
    pub flow: [f64; 2],
    pub peroxide_flow: f64,
    pub pump_speed: f64,
    /// Sea level thrust with the turbine exhaust, N.
    pub thrust: f64,
    /// Sea level specific impulse of the whole engine, s.
    pub impulse: f64,
    pub vacuum_impulse: f64,
    /// Exit state of the main nozzle.
    pub exit: Delivered,
}

/// Everything about a built engine that does not change while it runs.
#[derive(Clone, Debug)]
pub struct Engine {
    pub design: EngineDesign,
    pub built: Built,
    pub rated: Rated,
    pub throat_radius: f64,
    pub exit_radius: f64,
    pub throat_area: f64,
    pub chamber_volume: f64,
    /// Specific impulse of the turbine exhaust, s.
    pub exhaust_impulse: f64,
    /// Pressure rise of each pump over rated chamber pressure.
    pub(crate) rise: [f64; 2],
    /// Pressure spent in lines, valve and injector, over rated chamber pressure.
    pub(crate) resistance: [f64; 2],
    /// Each pump's share of the shaft power.
    pub(crate) power_share: [f64; 2],
    pub(crate) jets: JetMap,
    pub(crate) walls: Walls,
    /// Fixes this engine's roughness.
    pub(crate) seed: u64,
}

impl Engine {
    pub fn new(design: EngineDesign, built: Built, seed: u64) -> Engine {
        let throat_radius = design.throat_radius();
        let drawn = design.losses(throat_radius);
        let throat_area = PI * throat_radius * throat_radius;
        let exit = deliver(&drawn, design.mixture_ratio, design.chamber_pressure, design.area_ratio);
        let main = design.chamber_pressure * DISCHARGE * throat_area / exit.cstar;
        let fuel = main / (1.0 + design.mixture_ratio);
        let flow = [main - fuel, fuel];
        let rise = [0, 1].map(|i| DISCHARGE_RATIO[i] - design.inlet_pressure[i] / design.chamber_pressure);
        let power = [0, 1].map(|i| flow[i] * rise[i] * design.chamber_pressure / (DENSITY[i] * PUMP_EFFICIENCY[i]));
        let (work, exhaust_impulse) = turbine();
        let peroxide_flow = (power[0] + power[1]) / work;
        let vacuum = G0 * (main * exit.vacuum_impulse() + peroxide_flow * exhaust_impulse);
        let thrust = vacuum - helio_math::ATM * throat_area * design.area_ratio;
        let weight_flow = G0 * (main + peroxide_flow);
        let as_built = Losses { combustion_efficiency: drawn.combustion_efficiency * (1.0 + built.combustion), ..drawn };
        Engine {
            design,
            built,
            rated: Rated {
                chamber_pressure: design.chamber_pressure,
                flow,
                peroxide_flow,
                pump_speed: design.pump_speed,
                thrust,
                impulse: thrust / weight_flow,
                vacuum_impulse: vacuum / weight_flow,
                exit,
            },
            throat_radius,
            exit_radius: throat_radius * sqrt(design.area_ratio),
            throat_area: throat_area * (1.0 + built.throat_area),
            chamber_volume: design.characteristic_length * throat_area,
            exhaust_impulse,
            rise,
            resistance: resistance(&built),
            power_share: power.map(|p| p / (power[0] + power[1])),
            jets: JetMap::new(&design, &as_built),
            walls: Walls::new(&design, throat_radius, exit.cstar),
            seed,
        }
    }
}

/// What lines, valve and injector take at rated flow. A trim toward oxygen opens one side and closes the other.
fn resistance(built: &Built) -> [f64; 2] {
    let trim = [-built.mixture, built.mixture];
    [0, 1].map(|i| (DISCHARGE_RATIO[i] - 1.0 + INJECTOR_DROP * built.injector_drop[i]) * (1.0 + trim[i]))
}

/// Turbine work per kilogram of decomposed peroxide, J/kg, and the specific impulse of its exhaust, s (PRP-M5).
pub fn turbine() -> (f64, f64) {
    let (cp, gamma, inlet) = STEAM;
    let work = TURBINE_EFFICIENCY * cp * inlet * (1.0 - pow(TURBINE_PRESSURE_RATIO, -(gamma - 1.0) / gamma));
    let outlet = inlet - work / cp;
    let gas = cp * (gamma - 1.0) / gamma;
    let speed = sqrt(gamma * gas * outlet / (1.0 + 2.0 * (gamma - 1.0)));
    (work, speed * (2.0 + 1.0 / (2.0 * gamma)) / G0)
}
