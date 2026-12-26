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
    pub pressure: f64,
    pub thrust: f64,
    pub speed: f64,
    pub flow: f64,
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
            state: EngineState::chilled(OUTSIDE, 285.0),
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
            alcohol_temperature: 285.0,
        };
        let orders = Orders { igniter: self.igniter && self.time < 2.0, run, purge, chill: false };
        let drawn = self.engine.step(&mut self.state, &orders, &feed, DT);
        for (i, d) in designs.iter().enumerate() {
            d.step(&mut self.tanks[i], true, drawn.propellant[i], 0.0, DT);
        }
        self.peroxide -= drawn.peroxide;
        self.time += DT;
        Moment {
            time: self.time,
            phase: self.state.phase,
            pressure: self.state.pressure(),
            thrust: self.engine.thrust(&self.state, OUTSIDE),
            speed: self.state.speed(),
            flow: self.state.flows.nozzle,
        }
    }

    /// Runs for `seconds` of open valves, then until `end`.
    pub fn fire(&mut self, seconds: f64, end: f64) -> Vec<Moment> {
        let steps = (end / DT).round() as usize;
        let cut = (seconds / DT).round() as usize;
        (0..steps).map(|k| self.step(k < cut, k > cut + 300)).collect()
    }
}

pub fn mean(run: &[Moment], from: f64, to: f64, value: impl Fn(&Moment) -> f64) -> f64 {
    let picked: Vec<f64> = run.iter().filter(|m| m.time >= from && m.time < to).map(value).collect();
    picked.iter().sum::<f64>() / picked.len() as f64
}

pub fn close(name: &str, got: f64, wanted: f64, tolerance: f64) {
    assert!((got / wanted - 1.0).abs() <= tolerance, "{name}: {got}, wanted {wanted} within {tolerance}");
}
