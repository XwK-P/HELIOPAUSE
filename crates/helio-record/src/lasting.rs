//! What lasts, and which row begins and which ends it (docs/design/record/03-the-log.md, section 3.6).

use crate::{Kind, What};

/// A state that has a row at its beginning and one at its end. It is told from another by its object, the type of its event, its
/// component and its quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lasting {
    EngineRuns,
    LimitPassed,
    ChamberRings,
    /// A part doesn't work.
    Broken,
    NothingFlows,
    /// Something leaks or burns.
    Leaks,
    /// A control stands somewhere by an order.
    ControlStands,
    Phase,
    /// A go begins one only at the first gate that starts something.
    Test,
    /// Weather off the forecast, or a storm.
    Weather,
    /// On the ground or docked.
    AtRest,
    NoContact,
    OutsideBand,
    IllOrHurt,
}

impl What {
    pub fn begins(self) -> Option<Lasting> {
        use What::*;
        Some(match self {
            EngineStartedLit | EngineStartedSpiked => Lasting::EngineRuns,
            EngineLimitPassed | AirLoadPassed | HeatShieldPassed | CabinAirPassed | CrewLimitPassed => Lasting::LimitPassed,
            TankPressureAbove | TankPressureBelow | TemperatureLimitAbove | TemperatureLimitBelow => Lasting::LimitPassed,
            ControlLost | PositionFixDisagrees | PowerBusLost | PowerLowLow | CoolingLostLost | CabinPressureFell => Lasting::LimitPassed,
            InstabilityBegan => Lasting::ChamberRings,
            EnginePartFailedFailed | EnginePartFailedWorksWorse | CrackCriticalPassed | BreakupBrokeUp => Lasting::Broken,
            ValveFailedStuck | ValveFailedLeaks | ValveFailedSlow | ParachuteTore | ParachuteDidNotOpen => Lasting::Broken,
            LoadOverStrengthBroke | LoadOverStrengthBuckled | LoadOverStrengthGaveWay => Lasting::Broken,
            ActuatorFailedFailed | ActuatorFailedWorksWorse | PartFailedFailed | PartFailedWorksWorse => Lasting::Broken,
            SensorFailedStuck | SensorFailedDrifts | SensorFailedSilent | SensorFailedReversed => Lasting::Broken,
            ComputerStoppedStopped | ComputerStoppedLate => Lasting::Broken,
            RanOutDry | RanOutLineEmpty => Lasting::NothingFlows,
            LeakOrFireLeaks | LeakOrFireBurns => Lasting::Leaks,
            CommandByHand | CommandByProcedure | CommandByRule => Lasting::ControlStands,
            PhaseBegan => Lasting::Phase,
            GateGo | GateGoPastLimit => Lasting::Test,
            WeatherDiffers | SpaceWeatherBegan => Lasting::Weather,
            ContactTouchedDown | ContactRestedUnmodeled | ContactDocked => Lasting::AtRest,
            SignalLost => Lasting::NoContact,
            BandLeftLeft | BandLeftOverdue => Lasting::OutsideBand,
            HealthFellIll | HealthWasInjured => Lasting::IllOrHurt,
            _ => return None,
        })
    }

    /// Whether this row may end the state that the other one began.
    pub fn ends(self, began: What) -> bool {
        use What::*;
        let of_its_type = self.kind() == began.kind();
        match began.begins() {
            None => false,
            Some(Lasting::EngineRuns) => self.kind() == Kind::EngineStopped,
            Some(Lasting::LimitPassed) => of_its_type && matches!(self.word_id(), "back-within" | "regained" | "agrees-again" | "cut-short"),
            Some(Lasting::ChamberRings) => self == InstabilityEnded || matches!(self.kind(), Kind::EngineStopped | Kind::EnginePartFailed),
            Some(Lasting::Broken) => {
                of_its_type && matches!(self.word_id(), "works-again" | "runs-again") || matches!(self, GroundWorkRepaired | GroundWorkScrapped)
            }
            Some(Lasting::NothingFlows) => matches!(self, RanOutFlowsAgain | GroundWorkLoaded),
            Some(Lasting::Leaks) => self == LeakOrFireEnded,
            Some(Lasting::ControlStands) => of_its_type,
            Some(Lasting::Phase) => matches!(self, PhaseBegan | PhaseTestEnded),
            Some(Lasting::Test) => self == PhaseTestEnded,
            Some(Lasting::Weather) => of_its_type && matches!(self, WeatherAsForecast | SpaceWeatherEnded),
            Some(Lasting::AtRest) => matches!(self, ContactLeftTheGround | ContactParted),
            Some(Lasting::NoContact) => self == SignalRegained,
            Some(Lasting::OutsideBand) => matches!(self, BandLeftBackInside | BandLeftCutShort),
            Some(Lasting::IllOrHurt) => matches!(self, HealthRecovered | HealthDied),
        }
    }
}
