//! One test stand.

use helio_command::StandId;
use helio_time::SimTime;
use sim_propulsion::EngineState;

/// Where a test is. Times are when the stage began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Safe,
    Armed,
    Count { t_zero: SimTime },
    Firing { t_zero: SimTime, mainstage: bool },
    Stopping { since: SimTime },
    Cooldown { since: SimTime },
}

#[derive(Clone, Debug)]
pub struct Stand {
    pub id: StandId,
    pub stage: Stage,
    pub planned_seconds: f64,
    pub mainstage_seconds: f64,
    pub tests: u32,
    /// The test clock, frozen at cutoff, s.
    pub last_clock: Option<f64>,
    pub floodlights: f64,
    pub deluge_by_hand: bool,
    pub deluge_flow: f64,
    pub engine: EngineState,
}

impl Stand {
    pub fn new(id: StandId) -> Stand {
        Stand {
            id,
            stage: Stage::Safe,
            planned_seconds: helio_command::USUAL_TEST,
            mainstage_seconds: 0.0,
            tests: 0,
            last_clock: None,
            floodlights: 1.0,
            deluge_by_hand: false,
            deluge_flow: 0.0,
            engine: EngineState::default(),
        }
    }
}
