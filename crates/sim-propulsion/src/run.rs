//! PRP-M7: one engine from a cold pump through start, running and shutdown.
//!
//! Beyond the document, chamber filling, the liquid between valves and injector, and the propellant
//! waiting unburned in the chamber are states of their own. They give the ignition delay, the slightly
//! hard start, the tail-off and the alcohol that burns slowly at the nozzle after cutoff.

use helio_math::digest::Digest;
use helio_math::{chance, clamp, max, min, sqrt};

use crate::chill;
use crate::design::{ALCOHOL, Engine, OXYGEN};
use crate::flows::{Env, Flows, Fluid};

/// Steps of the fluid equations in one 10 ms step.
const SUBSTEPS: u32 = 40;
/// Main valve travel, s (PRP-M7).
const VALVE_TRAVEL: f64 = 0.4;
/// The oxygen valve follows the alcohol valve by this much, s (unconfirmed).
const OXYGEN_LAG: f64 = 0.10;
/// The turbine starts once the first flame has been seen for this long, s. An interlock, so that the
/// pumps never push propellant into a dark chamber (ours: period engines had such a check).
const FLAME_PROVEN: f64 = 0.20;
/// After the starting charge fires: when the turbine valve begins to open, and how long it takes, s (PRP-M7).
const TURBINE_VALVE: [f64; 2] = [0.3, 0.5];
/// Length of the starting charge, s (PRP-M7).
const CHARGE_TIME: f64 = 1.0;
const TURBINE_CLOSES: f64 = 0.25;
/// When the main valves begin to close after cutoff, s, and how long each takes (PRP-M7). Oxygen shuts
/// first, so the chamber is never left oxygen-rich.
const MAIN_CLOSE_DELAY: f64 = 0.3;
const MAIN_CLOSES: [f64; 2] = [0.25, 0.4];
/// The igniter lights a spray, not a drip: this much of each liquid, kg, for this long, s (unconfirmed).
/// What gathers meanwhile burns at once, so the start is slightly hard.
const SPRAY: f64 = 0.04;
const LIGHT_UP: f64 = 0.05;
const IGNITER_RISE: f64 = 0.08;

/// Shaft energy at which the pumps count as stopped: a tenth of rated speed.
const STOPPED: f64 = 0.01;
const LONGEST_DARK: f64 = 1.0;
const LONGEST_SPOOL: f64 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// No bleed and the pump warm.
    Off,
    Chilldown,
    #[default]
    Ready,
    Ignition,
    Spool,
    Mainstage,
    Shutdown,
}

/// Why the engine shut itself down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trip {
    NoIgnition,
    SlowStart,
    ChamberPressureHigh,
    ChamberPressureLow,
    WallTooHot,
    PropellantLow,
}

/// What the stand tells the engine, held over one step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orders {
    pub igniter: bool,
    /// Main valves open and pumps driven. Taking it away is a cutoff at any moment.
    pub run: bool,
    /// Nitrogen through the injector.
    pub purge: bool,
    /// Full oxygen bleed through the pump instead of the trickle that keeps it cold.
    pub chill: bool,
}

/// What the engine is connected to, held over one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feed {
    /// At the pump inlets, Pa.
    pub inlet: [f64; 2],
    /// Liquid the pumps can still reach, kg.
    pub usable: [f64; 2],
    pub peroxide: f64,
    pub outside: f64,
    pub alcohol_temperature: f64,
}

/// Taken from the tanks in one step, kg.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub propellant: [f64; 2],
    pub peroxide: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineState {
    pub phase: Phase,
    pub trip: Option<Trip>,
    pub starts: u32,
    /// Since the main valves were told to open, s.
    pub run_time: f64,
    /// Since they were told to close, s.
    pub stop_time: f64,
    /// Since the first flame, s.
    pub flame_time: f64,
    /// How far open, 0 to 1.
    pub valves: [f64; 2],
    pub turbine_valve: f64,
    pub bleed_flow: f64,
    pub igniter: f64,
    pub(crate) lit: bool,
    /// Share of the light-up time already passed.
    pub(crate) lighting: f64,
    pub(crate) fluid: Fluid,
    /// Mixture ratio of the gas in the chamber.
    pub mixture: f64,
    /// Slow flame at the nozzle, 0 to 1.
    pub(crate) lazy_flame: f64,
    /// Hot-side wall temperature at the throat and the lip, K.
    pub walls: [f64; 2],
    pub pump_temperature: f64,
    /// Highest chamber pressure in the last step, Pa.
    pub peak_pressure: f64,
    /// How long chamber pressure has been outside its limits, s.
    pub(crate) trouble: f64,
    /// Mean flows of the last step.
    pub flows: Flows,
    /// Everything that has left through the nozzle, kg.
    pub discharged: f64,
}

impl EngineState {
    /// At rest, its pump already cold.
    pub fn chilled(outside: f64, temperature: f64) -> EngineState {
        EngineState {
            phase: Phase::Ready,
            trip: None,
            starts: 0,
            run_time: 0.0,
            stop_time: 0.0,
            flame_time: 0.0,
            valves: [0.0; 2],
            turbine_valve: 0.0,
            bleed_flow: chill::TRICKLE,
            igniter: 0.0,
            lit: false,
            lighting: 0.0,
            fluid: Fluid { energy: 0.0, pressure: outside, unburned: [0.0; 2], behind: [0.0; 2] },
            mixture: 1.0,
            lazy_flame: 0.0,
            walls: [temperature; 2],
            pump_temperature: 100.0,
            peak_pressure: outside,
            trouble: 0.0,
            flows: Flows::default(),
            discharged: 0.0,
        }
    }

    pub fn running(&self) -> bool {
        matches!(self.phase, Phase::Ignition | Phase::Spool | Phase::Mainstage)
    }

    /// Whether the chamber burns.
    pub fn lit(&self) -> bool {
        self.lit
    }

    /// Chamber pressure, Pa.
    pub fn pressure(&self) -> f64 {
        self.fluid.pressure
    }

    /// Pump speed over rated.
    pub fn speed(&self) -> f64 {
        sqrt(self.fluid.energy)
    }

    /// Propellant inside the engine below the main valves, unburned, kg.
    pub fn held(&self) -> f64 {
        self.fluid.unburned.iter().chain(&self.fluid.behind).sum()
    }

    pub fn digest(&self, d: &mut Digest) {
        let EngineState { phase, trip, starts, lit, .. } = *self;
        for w in [phase as u64, trip.map_or(0, |t| t as u64 + 1), starts as u64, lit as u64] {
            d.word(w);
        }
        let EngineState { run_time, stop_time, flame_time, valves, turbine_valve, bleed_flow, igniter, lighting, .. } = *self;
        d.numbers(&[run_time, stop_time, flame_time, turbine_valve, bleed_flow, igniter, lighting]);
        d.numbers(&valves);
        let EngineState { fluid, mixture, lazy_flame, walls, pump_temperature, peak_pressure, trouble, flows, discharged, .. } = self;
        d.numbers(&[fluid.energy, fluid.pressure, *mixture, *lazy_flame, *pump_temperature, *peak_pressure, *trouble, *discharged]);
        d.numbers(&fluid.unburned);
        d.numbers(&fluid.behind);
        d.numbers(walls);
        flows.digest(d);
    }
}

impl Engine {
    /// Chamber pressure over rated, measured from outside pressure, so an engine at rest shows 0.
    pub fn chamber_share(&self, s: &EngineState, outside: f64) -> f64 {
        self.share_of_rated(s.fluid.pressure, outside)
    }

    pub(crate) fn share_of_rated(&self, pressure: f64, outside: f64) -> f64 {
        max(0.0, (pressure - outside) / (self.rated.chamber_pressure - outside))
    }

    /// One 10 ms step.
    pub fn step(&self, s: &mut EngineState, orders: &Orders, feed: &Feed, dt: f64) -> Drawn {
        self.step_with(s, orders, feed, dt, SUBSTEPS)
    }

    pub(crate) fn step_with(&self, s: &mut EngineState, orders: &Orders, feed: &Feed, dt: f64, substeps: u32) -> Drawn {
        self.change_phase(s, orders, feed);
        let share = self.suction(s, feed);
        let h = dt / substeps as f64;
        let mut total = Flows::default();
        s.peak_pressure = s.fluid.pressure;
        for _ in 0..substeps {
            self.move_valves(s, orders, h);
            let env = self.env(s, orders, feed, share);
            let flows = self.move_fluid(s, &env, h);
            s.peak_pressure = max(s.peak_pressure, s.fluid.pressure);
            self.light(s, &flows, h);
            total.add(&flows, h / dt);
        }
        self.after(s, orders, feed, &total, dt);
        Drawn {
            propellant: [total.drawn[OXYGEN] * dt + s.bleed_flow * dt, total.drawn[ALCOHOL] * dt],
            peroxide: total.exhaust * dt,
        }
    }

    fn change_phase(&self, s: &mut EngineState, orders: &Orders, feed: &Feed) {
        if s.running() {
            s.trip = self.find_trip(s, feed);
            if !orders.run || s.trip.is_some() {
                s.phase = Phase::Shutdown;
                s.stop_time = 0.0;
                return;
            }
        }
        s.phase = match s.phase {
            Phase::Ignition if s.lit => Phase::Spool,
            Phase::Spool if self.chamber_share(s, feed.outside) > 0.9 => Phase::Mainstage,
            Phase::Shutdown => {
                let shut = s.valves == [0.0; 2] && s.fluid.energy < STOPPED && !s.lit && s.lazy_flame < 0.01;
                if shut && !orders.run { Phase::Ready } else { Phase::Shutdown }
            }
            Phase::Off | Phase::Chilldown | Phase::Ready if orders.run => {
                s.starts += 1;
                (s.run_time, s.flame_time, s.trouble, s.trip) = (0.0, 0.0, 0.0, None);
                Phase::Ignition
            }
            Phase::Off | Phase::Chilldown | Phase::Ready if chill::cold(s.pump_temperature) => Phase::Ready,
            Phase::Off | Phase::Chilldown | Phase::Ready if orders.chill => Phase::Chilldown,
            Phase::Chilldown | Phase::Ready => Phase::Off,
            same => same,
        };
    }

    fn find_trip(&self, s: &EngineState, feed: &Feed) -> Option<Trip> {
        let over = s.fluid.pressure / self.rated.chamber_pressure;
        if s.phase == Phase::Ignition && s.run_time >= LONGEST_DARK {
            Some(Trip::NoIgnition)
        } else if s.phase == Phase::Spool && s.run_time >= LONGEST_SPOOL {
            Some(Trip::SlowStart)
        } else if s.peak_pressure > 1.5 * self.rated.chamber_pressure || (s.trouble > 0.05 && over > 1.0) {
            Some(Trip::ChamberPressureHigh)
        } else if feed.usable[0] <= 0.0 || feed.usable[1] <= 0.0 || feed.peroxide <= 0.0 {
            Some(Trip::PropellantLow)
        } else if s.trouble > 0.15 {
            Some(Trip::ChamberPressureLow)
        } else if s.walls[0] > crate::wall::WALL_LIMIT {
            Some(Trip::WallTooHot)
        } else {
            None
        }
    }

    fn suction(&self, s: &EngineState, feed: &Feed) -> [f64; 2] {
        let speed = s.speed() * self.rated.pump_speed;
        [0, 1].map(|i| crate::shaft::suction_share(i, feed.inlet[i], speed, s.flows.drawn[i]))
    }

    fn move_valves(&self, s: &mut EngineState, orders: &Orders, h: f64) {
        let toward = |x: f64, step: f64| clamp(x + step, 0.0, 1.0);
        s.igniter = toward(s.igniter, if orders.igniter { h } else { -h } / IGNITER_RISE);
        if s.running() {
            s.run_time += h;
            let open = h / VALVE_TRAVEL;
            s.valves[ALCOHOL] = toward(s.valves[ALCOHOL], open);
            if s.run_time > OXYGEN_LAG {
                s.valves[OXYGEN] = toward(s.valves[OXYGEN], open);
            }
            if s.flame_time > FLAME_PROVEN + TURBINE_VALVE[0] {
                s.turbine_valve = toward(s.turbine_valve, h / TURBINE_VALVE[1]);
            }
        } else {
            s.stop_time += h;
            s.turbine_valve = toward(s.turbine_valve, -h / TURBINE_CLOSES);
            if s.stop_time > MAIN_CLOSE_DELAY {
                for i in [OXYGEN, ALCOHOL] {
                    s.valves[i] = toward(s.valves[i], -h / MAIN_CLOSES[i]);
                }
            }
        }
    }

    fn env(&self, s: &EngineState, orders: &Orders, feed: &Feed, suction: [f64; 2]) -> Env {
        let since_charge = s.flame_time - FLAME_PROVEN;
        let t = s.run_time;
        let seed = self.seed ^ s.starts as u64;
        // Combustion roughness of about 1% of chamber pressure (Tuned), and the slow hunting of regulators and
        // valves: 0.3% in flow over a second or two, 0.7% in mixture ratio over several (Tuned).
        let rough = 0.05 * chance::wander(seed, 1, t, 0.0031) + 0.04 * chance::wander(seed, 2, t, 0.0123);
        let hunt = 0.004 * chance::wander(seed, 3, t, 0.7);
        let drift = 0.006 * chance::wander(seed, 4, t, 5.0);
        Env {
            inlet: [0, 1].map(|i| if feed.usable[i] > 0.0 { feed.inlet[i] } else { 0.0 }),
            suction: [0, 1].map(|i| if feed.usable[i] > 0.0 { suction[i] } else { 0.0 }),
            outside: feed.outside,
            valves: s.valves,
            turbine_valve: if feed.peroxide > 0.0 { s.turbine_valve } else { 0.0 },
            charge: s.running() && feed.peroxide > 0.0 && (0.0..CHARGE_TIME).contains(&since_charge) && s.lit,
            purge: orders.purge,
            lit: s.lit,
            flame_time: s.flame_time,
            rough: 1.0 + rough,
            feed_noise: [1.0 + hunt + drift, 1.0 + hunt - drift],
        }
    }

    /// Lights the chamber, or lets it go out.
    fn light(&self, s: &mut EngineState, flows: &Flows, h: f64) {
        let rated = self.rated.flow[0] + self.rated.flow[1];
        if s.lit {
            s.flame_time += h;
            s.lit = flows.burned > 0.002 * rated || (s.running() && s.flame_time < 0.05);
        } else {
            let both = s.fluid.unburned.iter().all(|&u| u > SPRAY);
            s.lighting = if both { s.lighting + s.igniter * h / LIGHT_UP } else { 0.0 };
            s.lit = s.lighting >= 1.0;
        }
        if s.lit {
            s.lighting = 0.0;
        }
        // The slow flame needs alcohol and something to light it. A purge blows it out.
        let source = max(s.igniter, max(s.lazy_flame, if s.lit { 1.0 } else { 0.0 }));
        let fed = flows.lost[ALCOHOL] > 0.02 && source > 0.01;
        s.lazy_flame = clamp(s.lazy_flame + if fed { h / 0.1 } else { -h / 0.3 }, 0.0, 1.0);
    }

    /// The slow parts, once a step.
    fn after(&self, s: &mut EngineState, orders: &Orders, feed: &Feed, total: &Flows, dt: f64) {
        s.flows = *total;
        s.discharged += (total.nozzle + total.lost[0] + total.lost[1]) * dt;
        let over = s.fluid.pressure / self.rated.chamber_pressure;
        let outside_limits = s.phase == Phase::Mainstage && !(0.8..=1.2).contains(&over);
        s.trouble = if outside_limits { s.trouble + dt } else { 0.0 };
        let burning = if s.lit { over } else { 0.0 };
        let cooling = min(1.3, total.drawn[ALCOHOL] / self.rated.flow[ALCOHOL]);
        self.walls.step(&mut s.walls, burning, cooling, feed.alcohol_temperature, dt);
        s.bleed_flow = chill::bleed(s.running() || s.phase == Phase::Shutdown, orders.chill);
        chill::step(&mut s.pump_temperature, s.bleed_flow + total.drawn[OXYGEN], dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Built, EngineDesign};

    /// Total impulse and final pressure of a start and three seconds of running.
    fn run(substeps: u32) -> (f64, f64) {
        let e = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 2);
        let mut s = EngineState::chilled(101_325.0, 285.0);
        let feed = Feed { inlet: [2.7e5, 2.4e5], usable: [1e3; 2], peroxide: 10.0, outside: 101_325.0, alcohol_temperature: 285.0 };
        let mut impulse = 0.0;
        for k in 0..400 {
            let orders = Orders { igniter: true, run: k < 300, ..Orders::default() };
            e.step_with(&mut s, &orders, &feed, 0.01, substeps);
            impulse += e.thrust(&s, 101_325.0) * 0.01;
        }
        (impulse, s.speed())
    }

    #[test]
    fn prp_v8_finer_steps_change_nothing_that_matters() {
        let (fine, coarse, usual) = (run(8 * SUBSTEPS), run(SUBSTEPS / 2), run(SUBSTEPS));
        let error = |r: (f64, f64)| (r.0 / fine.0 - 1.0).abs();
        assert!(error(usual) < 0.005, "{} {}", error(usual), error(coarse));
        assert!((usual.1 - fine.1).abs() < 0.005);
    }
}
