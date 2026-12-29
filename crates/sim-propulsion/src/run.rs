//! PRP-M7: one engine from a cold pump through start, running and shutdown.
//!
//! The chamber fills at once, so its pressure follows the flow. Propellant that enters a dark chamber gathers there.
//! Beyond the document, the alcohol left below its valve after cutoff burns slowly at the nozzle lip.

use helio_math::digest::Digest;
use helio_math::{R_U, chance, clamp, exp, max, min, sqrt};

use crate::chill;
use crate::combustion::chamber_gas;
use crate::design::{ALCOHOL, Engine, OXYGEN};
use crate::jet::BURNABLE;
use crate::performance::DISCHARGE;
use crate::shaft;
use crate::valves::{Valves, charge_burns};

/// Power of the starting charge over rated (PRP-M7).
const CHARGE_POWER: f64 = 0.25;
const IGNITER_RISE: f64 = 0.08;
/// The jacket fills in this time once the alcohol valve is open, s.
const JACKET_FILL: f64 = 0.1;
/// Unlit propellant falls out of the chamber with this time constant, s (PRP-M7).
const FALL_TIME: f64 = 0.12;
/// The leftover alcohol runs out and burns with this time constant, s (first-static-firing, 9,700 cd at first and
/// 1,300 cd after 3 s).
const LEFTOVER_TIME: f64 = 1.5;
/// Nitrogen drives it out this many times faster, and blows out its flame in the second number, s.
const PURGE: (f64, f64) = (4.0, 0.3);
/// Below this the leftover is a drip that no longer burns, kg/s.
const DRIP: f64 = 0.002;
/// The engine stops itself with this much rated flow left in a tank, s, because its valves close slowly.
pub const TAIL_RESERVE: f64 = 1.1;

/// Shaft energy at which the engine may be started again: a fifth of rated speed. The pumps then coast on for
/// half a minute, as nothing but friction slows them.
const COASTING: f64 = 0.04;
/// Power that full pumps take behind shut valves, over their rated power. It stops them in about 5 s (Tuned by
/// judgment).
const CHURNING: f64 = 0.2;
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
    /// The start command, held. Taking it away is a cutoff at any moment.
    pub run: bool,
    /// Nitrogen through the alcohol side of the injector.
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

/// Mean flows of one step, kg/s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    /// Through the main valves.
    pub drawn: [f64; 2],
    /// Burned gas through the nozzle.
    pub nozzle: f64,
    /// Through the turbine.
    pub exhaust: f64,
    /// Alcohol burning slowly at the nozzle lip after cutoff.
    pub leftover: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineState {
    pub phase: Phase,
    pub trip: Option<Trip>,
    pub starts: u32,
    /// Since the start command, s.
    pub run_time: f64,
    /// Since the cutoff command, s.
    pub stop_time: f64,
    pub(crate) valves: Valves,
    pub bleed_flow: f64,
    pub igniter: f64,
    pub(crate) lit: bool,
    /// Shaft speed squared, over rated.
    pub(crate) energy: f64,
    /// Chamber pressure over rated.
    pub(crate) share: f64,
    /// Mixture ratio of the gas in the chamber.
    pub mixture: f64,
    /// Unlit propellant in the chamber, kg.
    pub(crate) gathered: f64,
    /// Alcohol below its main valve, kg.
    pub(crate) jacket: f64,
    /// The flame it feeds at the nozzle lip, 0 to 1.
    pub(crate) lip_flame: f64,
    /// Thrust still to come after the cutoff command, in seconds of rated thrust.
    pub(crate) tail_off: f64,
    /// Hot-side wall temperature at the throat and the lip, K.
    pub walls: [f64; 2],
    pub pump_temperature: f64,
    /// How long chamber pressure has been outside its limits, s.
    pub(crate) trouble: f64,
    pub flows: Flows,
    /// Everything that has left through the nozzle, kg.
    pub discharged: f64,
}

impl EngineState {
    /// At rest, its pump already cold.
    pub fn chilled(temperature: f64) -> EngineState {
        EngineState {
            phase: Phase::Ready,
            trip: None,
            starts: 0,
            run_time: 0.0,
            stop_time: 0.0,
            valves: Valves::default(),
            bleed_flow: chill::TRICKLE,
            igniter: 0.0,
            lit: false,
            energy: 0.0,
            share: 0.0,
            mixture: BURNABLE[0],
            gathered: 0.0,
            jacket: 0.0,
            lip_flame: 0.0,
            tail_off: 0.0,
            walls: [temperature; 2],
            pump_temperature: 100.0,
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

    /// Chamber pressure over rated: PRP-M7's m, which is 0 at rest.
    pub fn chamber_share(&self) -> f64 {
        self.share
    }

    /// How far open the main valves are, 0 to 1.
    pub fn main_valves(&self) -> [f64; 2] {
        self.valves.main
    }

    pub fn turbine_valve(&self) -> f64 {
        self.valves.turbine
    }

    /// Pump speed over rated.
    pub fn speed(&self) -> f64 {
        sqrt(self.energy)
    }

    /// Propellant inside the engine below the main valves, unburned, kg.
    pub fn held(&self) -> f64 {
        self.gathered + self.jacket
    }

    pub fn digest(&self, d: &mut Digest) {
        // Without `..`, so that a new field can't be forgotten.
        #[rustfmt::skip]
        let EngineState {
            phase, trip, starts, run_time, stop_time, valves, bleed_flow, igniter, lit, energy, share, mixture, gathered,
            jacket, lip_flame, tail_off, walls, pump_temperature, trouble, flows, discharged,
        } = self;
        for w in [*phase as u64, trip.map_or(0, |t| t as u64 + 1), *starts as u64, *lit as u64] {
            d.word(w);
        }
        valves.digest(d);
        d.numbers(&[*run_time, *stop_time, *bleed_flow, *igniter, *energy, *share, *mixture, *gathered, *jacket]);
        d.numbers(&[*lip_flame, *tail_off, *pump_temperature, *trouble, *discharged]);
        d.numbers(walls);
        let Flows { drawn, nozzle, exhaust, leftover } = flows;
        d.numbers(&[drawn[0], drawn[1], *nozzle, *exhaust, *leftover]);
    }
}

/// What the tanks give the pumps during one step.
#[derive(Clone, Copy, Debug)]
struct Supply {
    /// Pressure at the inlets over rated chamber pressure.
    inlet: f64,
    /// What the pumps can draw from, Pa. None when a tank is dry.
    suction: Option<[f64; 2]>,
    /// Factor on the mixture ratio when one side is pressed harder than the other.
    balance: f64,
    peroxide: bool,
}

impl Engine {
    /// One 10 ms step.
    pub fn step(&self, s: &mut EngineState, orders: &Orders, feed: &Feed, dt: f64) -> Drawn {
        self.change_phase(s, orders, feed);
        let supply = self.supply(feed);
        let charge = self.turn(s, &supply, dt);
        let t = if s.running() { &mut s.run_time } else { &mut s.stop_time };
        *t += dt;
        s.igniter = clamp(s.igniter + if orders.igniter { dt } else { -dt } / IGNITER_RISE, 0.0, 1.0);
        let (hunt, drift, rough) = self.unrest(s);
        let flow = (1.0 + hunt) * self.flow(s.energy, s.mixture, s.valves.open(), &supply);
        if flow > 0.0 {
            s.mixture = clamp(self.mixture * s.valves.balance() * supply.balance * (1.0 + drift), BURNABLE[0], BURNABLE[1]);
        }
        self.burn(s, flow, 1.0 + rough, dt);
        self.fill_or_drain(s, orders, dt);
        s.flows.exhaust = self.rated.peroxide_flow * (shaft::turbine_power(s.valves.turbine, flow) + charge) / shaft::turbine_power(1.0, 1.0);
        self.after(s, orders, feed, dt);
        Drawn { propellant: [(s.flows.drawn[OXYGEN] + s.bleed_flow) * dt, s.flows.drawn[ALCOHOL] * dt], peroxide: s.flows.exhaust * dt }
    }

    fn change_phase(&self, s: &mut EngineState, orders: &Orders, feed: &Feed) {
        if s.running() {
            s.trip = self.find_trip(s, feed);
            if !orders.run || s.trip.is_some() {
                s.phase = Phase::Shutdown;
                s.stop_time = 0.0;
                s.tail_off = self.tail_from(s, feed);
                return;
            }
        }
        s.phase = match s.phase {
            Phase::Ignition if s.lit => Phase::Spool,
            Phase::Spool if s.share > 0.9 => Phase::Mainstage,
            Phase::Shutdown => {
                let still = s.valves.main == [0.0; 2] && s.energy < COASTING && s.lip_flame == 0.0;
                if still && !orders.run { Phase::Ready } else { Phase::Shutdown }
            }
            Phase::Off | Phase::Chilldown | Phase::Ready if orders.run => {
                s.starts += 1;
                (s.run_time, s.trouble, s.trip) = (0.0, 0.0, None);
                Phase::Ignition
            }
            Phase::Off | Phase::Chilldown | Phase::Ready if chill::cold(s.pump_temperature) => Phase::Ready,
            Phase::Off | Phase::Chilldown | Phase::Ready if orders.chill => Phase::Chilldown,
            Phase::Chilldown | Phase::Ready => Phase::Off,
            same => same,
        };
    }

    fn find_trip(&self, s: &EngineState, feed: &Feed) -> Option<Trip> {
        let low = |i: usize| feed.usable[i] <= TAIL_RESERVE * self.rated.flow[i];
        if s.phase == Phase::Ignition && s.run_time >= LONGEST_DARK {
            Some(Trip::NoIgnition)
        } else if s.phase == Phase::Spool && s.run_time >= LONGEST_SPOOL {
            Some(Trip::SlowStart)
        } else if s.share > 1.5 || (s.trouble > 0.05 && s.share > 1.0) {
            Some(Trip::ChamberPressureHigh)
        } else if low(OXYGEN) || low(ALCOHOL) || feed.peroxide <= TAIL_RESERVE * self.rated.peroxide_flow {
            Some(Trip::PropellantLow)
        } else if s.trouble > 0.15 {
            Some(Trip::ChamberPressureLow)
        } else if s.walls[0] > crate::wall::WALL_LIMIT {
            Some(Trip::WallTooHot)
        } else {
            None
        }
    }

    fn supply(&self, feed: &Feed) -> Supply {
        let extra = |i: usize| (feed.inlet[i] - self.design.inlet_pressure[i]) / self.rated.chamber_pressure;
        let (oxygen, alcohol) = (extra(OXYGEN), extra(ALCOHOL));
        let wet = feed.usable[0] > 0.0 && feed.usable[1] > 0.0;
        Supply {
            inlet: if wet { shaft::INLET + 0.5 * (oxygen + alcohol) } else { 0.0 },
            suction: wet.then_some(feed.inlet),
            balance: sqrt((shaft::RESISTANCE + oxygen) / (shaft::RESISTANCE + alcohol)),
            peroxide: feed.peroxide > 0.0,
        }
    }

    /// Flow over rated, with the head that the suction leaves at this speed and at the flow itself. The shorter of the two
    /// pumps counts (PRP-M8).
    fn flow(&self, energy: f64, mixture: f64, open: f64, supply: &Supply) -> f64 {
        let speed = sqrt(energy) * self.rated.pump_speed;
        let rated = (self.rated.flow[0] + self.rated.flow[1]) / (1.0 + mixture);
        let share = |i: usize, inlet: f64, drawn: f64| shaft::suction_share(i, inlet, speed, drawn);
        let shorter = |inlet: [f64; 2], m: f64| min(share(OXYGEN, inlet[OXYGEN], m * rated * mixture), share(ALCOHOL, inlet[ALCOHOL], m * rated));
        let left = |m: f64| supply.suction.map_or(0.0, |inlet| shorter(inlet, m));
        shaft::settled_flow(energy, supply.inlet, self.resistance, open, left)
    }

    /// Moves valves and shaft on by one midpoint step, and returns the power of the starting charge.
    fn turn(&self, s: &mut EngineState, supply: &Supply, dt: f64) -> f64 {
        let clock = if s.running() { s.run_time } else { s.stop_time };
        let later = |h: f64| if s.running() { s.valves.opening(clock, h) } else { s.valves.closing(clock, h) };
        // The charge needs a burning igniter or chamber, so the pumps never fill a dark chamber.
        let ready = s.running() && supply.peroxide && (s.lit || s.igniter >= 1.0);
        let charge = |t: f64| if ready && charge_burns(t) { CHARGE_POWER } else { 0.0 };
        let spool = self.design.spool_time * (1.0 + self.built.spool_time);
        let rate = |v: &Valves, energy: f64, t: f64| {
            let flow = self.flow(energy, s.mixture, v.open(), supply);
            let turbine = if supply.peroxide { v.turbine } else { 0.0 };
            let churned = if v.open() == 0.0 { CHURNING * energy } else { 0.0 };
            let load = shaft::load(energy, flow) / (1.0 + self.built.pump_efficiency) + churned;
            shaft::energy_rate(energy, shaft::turbine_power(turbine, flow) + charge(t), load, spool)
        };
        let half = max(0.0, s.energy + 0.5 * dt * rate(&s.valves, s.energy, clock));
        let energy = max(0.0, s.energy + dt * rate(&later(0.5 * dt), half, clock + 0.5 * dt));
        (s.energy, s.valves) = (energy, later(dt));
        charge(clock)
    }

    /// Slow hunting of regulators and valves, 0.3% in flow over a second or two and 0.6% in mixture ratio over
    /// several, and combustion roughness of 0.8% of chamber pressure (all Tuned by judgment).
    fn unrest(&self, s: &EngineState) -> (f64, f64, f64) {
        let seed = self.seed ^ s.starts as u64;
        let t = s.run_time + s.stop_time;
        let wander = |k, spacing| chance::wander(seed, k, t, spacing);
        (0.003 * wander(3, 0.7), 0.006 * wander(4, 5.0), 0.006 * wander(1, 0.0031) + 0.005 * wander(2, 0.0123))
    }

    /// Lights the chamber or lets it go out, and sets its pressure and the flows that go with it.
    fn burn(&self, s: &mut EngineState, flow: f64, rough: f64, dt: f64) {
        let was_lit = s.lit;
        s.lit = flow > 0.0 && (s.lit || s.igniter > 0.5);
        let total = if s.lit {
            s.share = flow * rough;
            let gas = self.jets.cstar(s.mixture, s.share * self.rated.chamber_pressure);
            s.share * self.rated.chamber_pressure * DISCHARGE * self.throat_area / gas
        } else {
            s.share = 0.0;
            flow * (self.rated.flow[0] + self.rated.flow[1])
        };
        s.flows.nozzle = if s.lit { total } else { 0.0 };
        s.flows.drawn = [total * s.mixture / (1.0 + s.mixture), total / (1.0 + s.mixture)];
        if s.lit && !was_lit {
            // What had gathered burns at once (PRP-M7).
            s.share += s.gathered * self.spike() / self.rated.chamber_pressure;
            s.discharged += s.gathered;
            s.gathered = 0.0;
        }
        let fallen = s.gathered * min(1.0, dt / FALL_TIME);
        s.gathered += if s.lit { 0.0 } else { total * dt } - fallen;
        s.discharged += s.flows.nozzle * dt + fallen;
    }

    /// The alcohol below its valve: filled at the start, burned at the lip after the end.
    fn fill_or_drain(&self, s: &mut EngineState, orders: &Orders, dt: f64) {
        if s.valves.main[ALCOHOL] > 0.0 {
            let filled = (self.design.jacket - s.jacket) * min(1.0, dt / JACKET_FILL);
            s.jacket += filled;
            s.flows.drawn[ALCOHOL] += filled / dt;
            s.flows.leftover = 0.0;
            // The chamber may go out while the last alcohol still runs in. The flame at the lip stays.
            s.lip_flame = if s.lit || s.phase == Phase::Shutdown && s.lip_flame > 0.0 { 1.0 } else { 0.0 };
            return;
        }
        let faster = if orders.purge { PURGE.0 } else { 1.0 };
        let drained = s.jacket * (1.0 - exp(-dt * faster / LEFTOVER_TIME));
        s.jacket -= drained;
        s.discharged += drained;
        let blown = if orders.purge { dt / PURGE.1 } else { 0.0 };
        s.lip_flame = if drained > DRIP * dt { max(0.0, s.lip_flame - blown) } else { 0.0 };
        s.flows.leftover = s.lip_flame * drained / dt;
    }

    /// The slow parts.
    fn after(&self, s: &mut EngineState, orders: &Orders, feed: &Feed, dt: f64) {
        let outside_limits = s.phase == Phase::Mainstage && !(0.8..=1.2).contains(&s.share);
        s.trouble = if outside_limits { s.trouble + dt } else { 0.0 };
        if s.phase == Phase::Shutdown {
            let rest = s.tail_off - self.nozzle_thrust(s, feed.outside) * dt / self.rated.thrust;
            s.tail_off = if s.lit { max(0.0, rest) } else { 0.0 };
        }
        let cooling = min(1.3, s.flows.drawn[ALCOHOL] / self.rated.flow[ALCOHOL]);
        self.walls.step(&mut s.walls, s.share, cooling, feed.alcohol_temperature, dt);
        s.bleed_flow = chill::bleed(s.running() || s.phase == Phase::Shutdown, orders.chill);
        chill::step(&mut s.pump_temperature, s.bleed_flow + s.flows.drawn[OXYGEN], dt);
    }

    /// Pressure that one kilogram makes when it burns at once in the chamber, Pa.
    fn spike(&self) -> f64 {
        let gas = chamber_gas(self.design.mixture_ratio, self.rated.chamber_pressure);
        R_U / gas.molar_mass * gas.temperature / self.chamber_volume
    }

    /// Runs a copy of an engine that has just been cut off to its end, and adds up its thrust.
    fn tail_from(&self, s: &EngineState, feed: &Feed) -> f64 {
        const DT: f64 = 0.01;
        let mut copy = EngineState { tail_off: 0.0, ..s.clone() };
        let mut impulse = 0.0;
        while copy.lit {
            self.step(&mut copy, &Orders::default(), feed, DT);
            impulse += self.nozzle_thrust(&copy, feed.outside) * DT;
        }
        impulse / self.rated.thrust
    }

    pub(crate) fn tail_at_full_thrust(&self, quick: bool) -> f64 {
        let feed = Feed { inlet: self.design.inlet_pressure, usable: [f64::MAX; 2], peroxide: f64::MAX, outside: helio_math::ATM, alcohol_temperature: 288.15 };
        let mut s = EngineState { phase: Phase::Shutdown, lit: true, energy: 1.0, share: 1.0, ..EngineState::chilled(288.15) };
        s.valves = Valves { main: [1.0; 2], turbine: 1.0, primed: true, quick };
        s.flows.drawn = self.rated.flow;
        self.tail_from(&s, &feed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::{Built, EngineDesign};

    /// Each pump needs suction for the flow that it passes itself (PRP-M8), so a leaner mixture relieves the alcohol pump.
    #[test]
    fn prp_m8_the_mixture_shares_the_flow_between_the_pumps() {
        let e = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 2);
        let flows = |inlet: [f64; 2]| {
            let supply = Supply { inlet: shaft::INLET, suction: Some(inlet), balance: 1.0, peroxide: true };
            [1.0, 1.3, 1.6].map(|mixture| e.flow(1.0, mixture, 1.0, &supply))
        };
        let [rich, middle, lean] = flows([1.3e5, 5e5]);
        assert!(rich > middle + 0.005 && middle > lean + 0.005, "short of oxygen: {rich} {middle} {lean}");
        let [rich, middle, lean] = flows([5e5, 0.8e5]);
        assert!(rich < middle - 0.005 && middle < lean - 0.005, "short of alcohol: {rich} {middle} {lean}");
        assert_eq!(flows([5e5; 2]), [1.0; 3]);
    }

    /// Total impulse and final speed of a start, two seconds of running and a shutdown.
    fn run(step: f64) -> (f64, f64) {
        let e = Engine::new(EngineDesign::alcohol_93_kn(), Built::default(), 2);
        let mut s = EngineState::chilled(288.15);
        let feed = Feed { inlet: e.design.inlet_pressure, usable: [1e3; 2], peroxide: 10.0, outside: 101_325.0, alcohol_temperature: 288.15 };
        let mut impulse = 0.0;
        for k in 0..(7.0 / step) as u32 {
            let orders = Orders { igniter: true, run: (k as f64) < 3.0 / step, ..Orders::default() };
            e.step(&mut s, &orders, &feed, step);
            impulse += e.nozzle_thrust(&s, 101_325.0) * step;
        }
        (impulse, s.speed())
    }

    #[test]
    fn fir_v2_finer_steps_change_nothing_that_matters() {
        let (usual, fine) = (run(0.01), run(0.001));
        assert!((usual.0 / fine.0 - 1.0).abs() < 0.005, "{usual:?} {fine:?}");
        assert!((usual.1 - fine.1).abs() < 0.005, "{usual:?} {fine:?}");
    }
}
