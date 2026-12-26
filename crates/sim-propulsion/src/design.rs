//! PRP-M4, M5 and M18: from choices to one built engine, with the numbers live flight reads.

use helio_math::{ATM, G0, PI, chance, digest::Digest, pow, sqrt};

use crate::jet::{JetMap, station};
use crate::performance::{DISCHARGE, Delivered, Losses, deliver};
use crate::shaft;
use crate::wall::Walls;

/// Order used for every pair of propellant values: oxidizer, then fuel.
pub const OXYGEN: usize = 0;
pub const ALCOHOL: usize = 1;

/// Liquid density, kg/m³ (PRP-M17).
pub const DENSITY: [f64; 2] = [1141.0, 856.0];
/// Pumps of the 1950s: efficiency, and discharge pressure over chamber pressure (PRP-M5).
const PUMP_EFFICIENCY: [f64; 2] = [0.72, 0.70];
const PUMP_DISCHARGE: [f64; 2] = [1.12, 1.46];
/// Rated pressure drop across the injector over chamber pressure (first-static-firing, section 6).
const INJECTOR_DROP: f64 = 0.25;

/// 76% hydrogen peroxide through a catalyst: heat capacity, exponent, temperature (PRP-M5).
const STEAM: (f64, f64, f64) = (1690.0, 1.300, 666.0);
/// As measured on the Redstone's engine.
const TURBINE_EFFICIENCY: f64 = 0.37;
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
    /// Alcohol below its main valve, in the cooling jacket and behind the injector, kg.
    pub jacket: f64,
}

impl EngineDesign {
    /// The engine of the first static firing (missions/first-static-firing.md, section 2): of the size of the
    /// Viking's XLR10, burning the V-2's 75% alcohol at about the V-2's pressure.
    pub fn alcohol_93_kn() -> EngineDesign {
        EngineDesign {
            // 93.0 kN at sea level through an exit 0.480 m across.
            vacuum_thrust: 111_335.0,
            chamber_pressure: 16.0e5,
            mixture_ratio: 1.30,
            area_ratio: 4.0,
            // 0.045 m³ over the throat's 0.0452 m².
            characteristic_length: 0.995,
            // Two liquids injected (PRP-M2).
            combustion_efficiency: 0.975,
            film: 0.10,
            inlet_pressure: [2.7e5, 2.4e5],
            // 10,000 rpm.
            pump_speed: 1047.2,
            // Gas generator or peroxide turbine (PRP-M7).
            spool_time: 0.35,
            // 14° for an 80% bell of area ratio 4 or less, from contour() in check_02_propulsion.py.
            exit_angle: 14.0 * PI / 180.0,
            // 0.3 kg/s leaves it when the valves shut, falling with a time constant of 1.5 s.
            jacket: 0.45,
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

/// How one built engine differs from its drawings, as fractions (PRP-M18). Fixed when it is built, and all zero
/// for an engine whose hidden offsets are switched off.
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

    pub fn digest(&self, d: &mut Digest) {
        let Built { combustion, throat_area, injector_drop, pump_efficiency, mixture, spool_time } = self;
        d.numbers(&[*combustion, *throat_area, *pump_efficiency, *mixture, *spool_time]);
        d.numbers(injector_drop);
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
    /// Sea level thrust of the main nozzle, N.
    pub thrust: f64,
    /// What the turbine exhaust adds, N.
    pub exhaust_thrust: f64,
    /// Sea level specific impulse of the whole engine with its turbine exhaust, s.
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
    /// Impulse that leaves the nozzle after a cutoff at full thrust, in seconds of rated thrust: by the slow
    /// schedule of the valves, and by the quick one of the first two seconds.
    pub tail_off: [f64; 2],
    /// Pressure spent in lines, valve and injector, over rated chamber pressure.
    pub(crate) resistance: f64,
    /// Oxygen over alcohol with both valves fully open.
    pub(crate) mixture: f64,
    pub(crate) jets: JetMap,
    pub(crate) walls: Walls,
    /// Fixes this engine's roughness.
    pub(crate) seed: u64,
}

impl Engine {
    pub fn new(design: EngineDesign, built: Built, seed: u64) -> Engine {
        let throat_radius = design.throat_radius();
        let drawn = design.losses(throat_radius);
        let as_built = Losses { combustion_efficiency: drawn.combustion_efficiency * (1.0 + built.combustion), ..drawn };
        let throat_area = PI * throat_radius * throat_radius;
        let exit = station(&drawn, design.mixture_ratio, design.chamber_pressure, design.area_ratio);
        let drop = built.injector_drop;
        let mut engine = Engine {
            design,
            built,
            rated: rate(&design, throat_area, exit),
            throat_radius,
            exit_radius: throat_radius * sqrt(design.area_ratio),
            throat_area: throat_area * (1.0 + built.throat_area),
            chamber_volume: design.characteristic_length * throat_area,
            exhaust_impulse: turbine().1,
            tail_off: [0.0; 2],
            resistance: shaft::RESISTANCE + INJECTOR_DROP * 0.5 * (drop[0] + drop[1]),
            // Flow goes with the square root of the drop it is given, and lines and injector share that drop.
            mixture: design.mixture_ratio * (1.0 + built.mixture + 0.5 * INJECTOR_DROP / shaft::RESISTANCE * (drop[1] - drop[0])),
            jets: JetMap::new(&design, &as_built),
            walls: Walls::new(&design, throat_radius, exit.cstar),
            seed,
        };
        engine.tail_off = [false, true].map(|quick| engine.tail_at_full_thrust(quick));
        engine
    }
}

fn rate(design: &EngineDesign, throat_area: f64, exit: Delivered) -> Rated {
    let main = design.chamber_pressure * DISCHARGE * throat_area / exit.cstar;
    let fuel = main / (1.0 + design.mixture_ratio);
    let flow = [main - fuel, fuel];
    let power = |i: usize| flow[i] * PUMP_DISCHARGE[i] * design.chamber_pressure / (DENSITY[i] * PUMP_EFFICIENCY[i]);
    let (work, exhaust_impulse) = turbine();
    let peroxide_flow = (power(OXYGEN) + power(ALCOHOL)) / work;
    let main_vacuum = G0 * main * exit.vacuum_impulse();
    let exhaust_thrust = G0 * peroxide_flow * exhaust_impulse;
    let vacuum = main_vacuum + exhaust_thrust;
    let back_pressure = ATM * throat_area * design.area_ratio;
    let weight_flow = G0 * (main + peroxide_flow);
    Rated {
        chamber_pressure: design.chamber_pressure,
        flow,
        peroxide_flow,
        pump_speed: design.pump_speed,
        thrust: main_vacuum - back_pressure,
        exhaust_thrust,
        impulse: (vacuum - back_pressure) / weight_flow,
        vacuum_impulse: vacuum / weight_flow,
        exit,
    }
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
