//! One test stand.

use helio_command::{CutoffCause, StandId, USUAL_TEST};
use helio_time::SimTime;
use sim_propulsion::{EngineState, TankDesign, TankState};

use crate::Site;

/// Liquid at the bottom of a tank that the pumps must not reach, kg: gas is drawn in below about 5 cm (PRP-M8).
pub const RESIDUAL: f64 = 60.0;

/// Where a test is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Safe,
    Armed,
    Count { t_zero: SimTime },
    Firing { t_zero: SimTime },
    /// Valves closing, tail-off and purge.
    Stopping { since: SimTime, cause: CutoffCause },
    /// The engine is out and purged. Water still cools the deflector.
    Cooldown { since: SimTime },
}

#[derive(Clone, Debug)]
pub struct Stand {
    pub id: StandId,
    pub stage: Stage,
    pub planned_seconds: f64,
    pub mainstage_seconds: f64,
    pub tests: u32,
    /// The test clock when it stopped, s.
    pub last_clock: Option<f64>,
    pub floodlights: f64,
    pub deluge_by_hand: bool,
    /// How far open the water valve is, 0 to 1.
    pub deluge_valve: f64,
    /// Which engine of its type stands here.
    pub serial: u64,
    pub engine: EngineState,
    /// Oxygen, then alcohol.
    pub tanks: [TankState; 2],
    /// kg.
    pub peroxide: f64,
}

impl Stand {
    /// 76% hydrogen peroxide for a little over a minute, kg.
    pub const PEROXIDE_CAPACITY: f64 = 48.0;
    pub const TANKS: [TankDesign; 2] = [TankDesign::OXYGEN, TankDesign::ALCOHOL];
    /// Water onto the deflector with the valve open, kg/s: between four and five times the engine's flow
    /// (unconfirmed).
    pub const DELUGE: f64 = 200.0;

    pub fn new(id: StandId, site: &Site) -> Stand {
        Stand {
            id,
            stage: Stage::Safe,
            planned_seconds: USUAL_TEST,
            mainstage_seconds: 0.0,
            tests: 0,
            last_clock: None,
            floodlights: 1.0,
            deluge_by_hand: false,
            deluge_valve: 0.0,
            serial: 1,
            engine: EngineState::chilled(site.pressure, site.temperature),
            tanks: Stand::TANKS.map(|t| t.full()),
            peroxide: Stand::PEROXIDE_CAPACITY,
        }
    }

    /// Liquid the pumps can still use, kg.
    pub fn usable(&self) -> [f64; 2] {
        self.tanks.map(|t| t.liquid - RESIDUAL)
    }
}
