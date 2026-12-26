//! An engine on its tanks, run in 10 ms steps.
#![allow(dead_code)]
use sim_propulsion::*;

pub const OUTSIDE: f64 = 101_325.0;
const DT: f64 = 0.01;

pub struct Bench {
    pub engine: Engine,
    pub state: EngineState,
    pub tanks: [TankState; 2],
    pub peroxide: f64,
    pub time: f64,
    pub igniter: bool,
}

/// One moment of a run.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub time: f64,
    pub phase: Phase,
    /// Chamber pressure over rated.
    pub share: f64,
    /// Main nozzle, N.
    pub thrust: f64,
    pub speed: f64,
    /// Through the main nozzle, kg/s.
    pub flow: f64,
    /// Where the flow leaves the wall, m, and 0 without flow.
    pub radius: f64,
}

impl Bench {
    pub fn new(built: Built) -> Bench {
        let mut tanks = [TankDesign::OXYGEN.full(), TankDesign::ALCOHOL.full()];
        for _ in 0..600 {
            TankDesign::OXYGEN.step(&mut tanks[0], true, 0.0, 0.0, DT);
            TankDesign::ALCOHOL.step(&mut tanks[1], true, 0.0, 0.0, DT);
        }
        Bench {
            engine: Engine::new(EngineDesign::alcohol_93_kn(), built, 11),
            state: EngineState::chilled(288.15),
            tanks,
            peroxide: 45.0,
            time: 0.0,
            igniter: true,
        }
    }

    pub fn step(&mut self, run: bool, purge: bool) -> Moment {
        let designs = [TankDesign::OXYGEN, TankDesign::ALCOHOL];
        let feed = Feed {
            inlet: [0, 1].map(|i| designs[i].inlet_pressure(&self.tanks[i], self.state.flows.drawn[i])),
            usable: self.tanks.map(|t| t.liquid - 60.0),
            peroxide: self.peroxide,
            outside: OUTSIDE,
            alcohol_temperature: 288.15,
        };
        let orders = Orders { igniter: self.igniter && self.time < 2.0, run, purge, chill: false };
        let drawn = self.engine.step(&mut self.state, &orders, &feed, DT);
        for (i, d) in designs.iter().enumerate() {
            d.step(&mut self.tanks[i], true, drawn.propellant[i], 0.0, DT);
        }
        self.peroxide -= drawn.peroxide;
        self.time += DT;
        let plume = self.engine.plume(&self.state, OUTSIDE);
        Moment {
            time: self.time,
            phase: self.state.phase,
            share: self.state.chamber_share(),
            thrust: plume.thrust,
            speed: self.state.speed(),
            flow: plume.mass_flow,
            radius: if plume.mass_flow > 0.0 { plume.separation_radius } else { 0.0 },
        }
    }

    /// Cuts off `seconds` after the start command, purges 6.5 s later, and goes on until `end`.
    pub fn fire(&mut self, seconds: f64, end: f64) -> Vec<Moment> {
        let steps = (end / DT).round() as usize;
        let cut = (seconds / DT).round() as usize;
        (0..steps).map(|k| self.step(k < cut, k >= cut + 650)).collect()
    }
}

pub fn mean(run: &[Moment], from: f64, to: f64, value: impl Fn(&Moment) -> f64) -> f64 {
    let picked: Vec<f64> = run.iter().filter(|m| m.time >= from && m.time < to).map(value).collect();
    picked.iter().sum::<f64>() / picked.len() as f64
}

pub fn close(name: &str, got: f64, wanted: f64, tolerance: f64) {
    assert!((got / wanted - 1.0).abs() <= tolerance, "{name}: {got}, wanted {wanted} within {tolerance}");
}
