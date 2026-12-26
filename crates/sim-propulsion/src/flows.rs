//! The fast equations: shaft, chamber gas and the liquids on their way to it.

use helio_math::digest::Digest;
use helio_math::{clamp, max, min, sqrt};

use crate::design::{ALCOHOL, Engine, OXYGEN};
use crate::jet::{BURNABLE, flow_share};
use crate::performance::DISCHARGE;
use crate::shaft;

/// Droplets burn in this time at rated pressure, s, and more slowly at low pressure (Tuned).
const BURN_TIME: f64 = 0.002;
const LONGEST_BURN: f64 = 0.012;
/// What lay in the chamber when it lit is coarse and burns this slowly at first, s. The effect fades over
/// the second number (Tuned, for a pop of a few hundredths of a second).
const FIRST_BURN: [f64; 2] = [0.015, 0.15];
/// Unlit propellant falls out of the chamber in this time, s (unconfirmed).
const FALL_TIME: f64 = 0.12;
/// Half the time in which the liquid behind the injector runs out once the valve is shut, s: flashing
/// oxygen, then alcohol under its own weight (unconfirmed).
const DRAIN_TIME: [f64; 2] = [0.2, 1.4];
const PURGE_FACTOR: f64 = 4.0;
/// Power of the starting charge over rated (PRP-M7).
const CHARGE: f64 = 0.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Fluid {
    /// Shaft speed squared, over rated.
    pub energy: f64,
    /// Chamber pressure, Pa.
    pub pressure: f64,
    /// Liquid in the chamber that has not burned, kg.
    pub unburned: [f64; 2],
    /// Liquid between valve and injector, kg.
    pub behind: [f64; 2],
}

impl Fluid {
    fn plus(&self, r: &Fluid, h: f64, outside: f64) -> Fluid {
        let add = |a: [f64; 2], b: [f64; 2]| [0, 1].map(|i| max(0.0, a[i] + h * b[i]));
        Fluid {
            energy: max(0.0, self.energy + h * r.energy),
            pressure: max(outside, self.pressure + h * r.pressure),
            unburned: add(self.unburned, r.unburned),
            behind: add(self.behind, r.behind),
        }
    }
}

/// What the fluid equations need besides their state.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Env {
    pub inlet: [f64; 2],
    /// Share of pump head left by cavitation.
    pub suction: [f64; 2],
    pub outside: f64,
    pub valves: [f64; 2],
    pub turbine_valve: f64,
    pub charge: bool,
    pub purge: bool,
    pub lit: bool,
    /// Since the first flame, s.
    pub flame_time: f64,
    /// Factors near 1.
    pub rough: f64,
    pub feed_noise: [f64; 2],
}

/// kg/s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flows {
    /// Through the main valves.
    pub drawn: [f64; 2],
    /// Propellant turned to gas in the chamber, both together, and its oxygen part.
    pub burned: f64,
    pub burned_oxygen: f64,
    /// Leaving the chamber unburned.
    pub lost: [f64; 2],
    /// Burned gas through the nozzle.
    pub nozzle: f64,
    /// Through the turbine.
    pub exhaust: f64,
}

impl Flows {
    pub(crate) fn add(&mut self, f: &Flows, w: f64) {
        for i in [OXYGEN, ALCOHOL] {
            self.drawn[i] += w * f.drawn[i];
            self.lost[i] += w * f.lost[i];
        }
        self.burned += w * f.burned;
        self.burned_oxygen += w * f.burned_oxygen;
        self.nozzle += w * f.nozzle;
        self.exhaust += w * f.exhaust;
    }

    pub(crate) fn digest(&self, d: &mut Digest) {
        let Flows { drawn, burned, burned_oxygen, lost, nozzle, exhaust } = self;
        d.numbers(drawn);
        d.numbers(lost);
        d.numbers(&[*burned, *burned_oxygen, *nozzle, *exhaust]);
    }
}

impl Engine {
    /// One midpoint step of the fluid equations. Returns the flows that were used.
    pub(crate) fn move_fluid(&self, s: &mut crate::run::EngineState, env: &Env, h: f64) -> Flows {
        let (half, _) = self.rates(&s.fluid, s.mixture, env);
        let middle = s.fluid.plus(&half, 0.5 * h, env.outside);
        let (rate, flows) = self.rates(&middle, s.mixture, env);
        s.fluid = s.fluid.plus(&rate, h, env.outside);
        if flows.burned > 0.0 {
            let fresh = clamp(flows.burned_oxygen / max(flows.burned - flows.burned_oxygen, 1e-9), BURNABLE[0], BURNABLE[1]);
            s.mixture += (fresh - s.mixture) * min(1.0, h / self.stay_time());
        }
        flows
    }

    /// How long gas stays in the chamber, s.
    pub fn stay_time(&self) -> f64 {
        self.chamber_volume * self.rated.exit.cstar / (self.chamber_energy() * DISCHARGE * self.throat_area)
    }

    /// Gas constant times temperature in the chamber at rated conditions, J/kg.
    fn chamber_energy(&self) -> f64 {
        let e = &self.rated.exit;
        let total = e.temperature * (1.0 + 0.5 * (e.gamma - 1.0) * e.mach * e.mach);
        e.gas_constant * total
    }

    fn rates(&self, x: &Fluid, mixture: f64, env: &Env) -> (Fluid, Flows) {
        let rated = self.rated.chamber_pressure;
        let mut flows = Flows::default();
        let mut r = Fluid::default();
        let (mut load, mut total) = (0.0, 0.0);
        for i in [OXYGEN, ALCOHOL] {
            let flow = env.feed_noise[i]
                * shaft::flow(x.energy, env.inlet[i] / rated, x.pressure / rated, self.rise[i], self.resistance[i], env.valves[i], env.suction[i]);
            load += self.power_share[i] * shaft::load(x.energy, flow);
            flows.drawn[i] = flow * self.rated.flow[i];
            total += flows.drawn[i];
            let injected = self.injected(i, x.behind[i], flows.drawn[i], env);
            r.behind[i] = flows.drawn[i] - injected;
            r.unburned[i] = injected;
        }
        self.burn(x, env, &mut flows);
        r.unburned[OXYGEN] -= flows.burned_oxygen + flows.lost[OXYGEN];
        r.unburned[ALCOHOL] -= flows.burned - flows.burned_oxygen + flows.lost[ALCOHOL];

        let share = total / (self.rated.flow[0] + self.rated.flow[1]);
        let charge = if env.charge { CHARGE } else { 0.0 };
        let power = shaft::turbine_power(env.turbine_valve, share) + charge;
        flows.exhaust = self.rated.peroxide_flow * power / shaft::turbine_power(1.0, 1.0);
        let load = load / (1.0 + self.built.pump_efficiency) + shaft::churning(x.energy, share);
        r.energy = shaft::energy_rate(x.energy, power, load, self.design.spool_time * (1.0 + self.built.spool_time));

        let share = flow_share(x.pressure / env.outside);
        flows.nozzle = share * x.pressure * DISCHARGE * self.throat_area / self.jets.cstar(mixture, x.pressure);
        r.pressure = (flows.burned - flows.nozzle) * self.chamber_energy() / self.chamber_volume;
        (r, flows)
    }

    /// Liquid entering the chamber: what the valve passes once the space behind the injector is full,
    /// or what runs out of it by itself.
    fn injected(&self, i: usize, behind: f64, drawn: f64, env: &Env) -> f64 {
        let fill = behind / self.design.dribble[i];
        let faster = if env.purge { PURGE_FACTOR } else { 1.0 };
        let drain = self.design.dribble[i] / DRAIN_TIME[i] * sqrt(fill) * faster;
        max(drawn * clamp((fill - 0.6) / 0.4, 0.0, 1.0), min(drain, behind / 0.005))
    }

    fn burn(&self, x: &Fluid, env: &Env, flows: &mut Flows) {
        if !env.lit {
            flows.lost = x.unburned.map(|u| u / FALL_TIME);
            return;
        }
        let fine = min(LONGEST_BURN, BURN_TIME * sqrt(self.rated.chamber_pressure / x.pressure));
        let time = max(fine, FIRST_BURN[0] * (1.0 - env.flame_time / FIRST_BURN[1]));
        let ready = x.unburned.map(|u| u / time);
        let oxygen = min(ready[OXYGEN], BURNABLE[1] * ready[ALCOHOL]);
        let alcohol = min(ready[ALCOHOL], ready[OXYGEN] / BURNABLE[0]);
        flows.lost = [ready[OXYGEN] - oxygen, ready[ALCOHOL] - alcohol];
        flows.burned = env.rough * (oxygen + alcohol);
        flows.burned_oxygen = env.rough * oxygen;
    }
}
