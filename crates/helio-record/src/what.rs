//! What can happen (docs/design/record/03-the-log.md, sections 3.3 and 3.4). Each number and name is frozen, and new ones come at
//! the end.

use helio_math::digest::Digest;
use helio_math::state::Hashed;

use crate::{Mechanism, Quantity};

macro_rules! kinds {
    ($($name:ident = ($number:literal, $id:literal),)*) => {
        /// The type of an event.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum Kind {
            $($name = $number,)*
        }

        impl Kind {
            pub const ALL: &[Kind] = &[$(Kind::$name,)*];

            pub fn id(self) -> &'static str {
                match self { $(Kind::$name => $id,)* }
            }
        }
    };
}

kinds! {
    EngineStarted = (1, "engine-started"),
    EngineStopped = (2, "engine-stopped"),
    EngineLimit = (3, "engine-limit"),
    EnginePartFailed = (4, "engine-part-failed"),
    Instability = (5, "instability"),
    TankPressure = (6, "tank-pressure"),
    ValveFailed = (7, "valve-failed"),
    RanOut = (8, "ran-out"),
    LeakOrFire = (9, "leak-or-fire"),
    LoadOverStrength = (10, "load-over-strength"),
    CrackCritical = (11, "crack-critical"),
    Separation = (12, "separation"),
    Breakup = (13, "breakup"),
    AirLoad = (14, "air-load"),
    HeatShield = (15, "heat-shield"),
    Parachute = (16, "parachute"),
    Control = (17, "control"),
    ActuatorFailed = (18, "actuator-failed"),
    SensorFailed = (19, "sensor-failed"),
    ComputerStopped = (20, "computer-stopped"),
    PositionFix = (21, "position-fix"),
    PowerBus = (22, "power-bus"),
    PowerLow = (23, "power-low"),
    TemperatureLimit = (24, "temperature-limit"),
    CoolingLost = (25, "cooling-lost"),
    CabinPressure = (26, "cabin-pressure"),
    CabinAir = (27, "cabin-air"),
    PartFailed = (28, "part-failed"),
    CrewLimit = (29, "crew-limit"),
    Health = (30, "health"),
    Slip = (31, "slip"),
    Command = (32, "command"),
    Gate = (33, "gate"),
    Abort = (34, "abort"),
    Phase = (35, "phase"),
    Weather = (36, "weather"),
    Lightning = (37, "lightning"),
    ParticleHit = (38, "particle-hit"),
    SpaceWeather = (39, "space-weather"),
    Contact = (40, "contact"),
    Signal = (41, "signal"),
    BandLeft = (42, "band-left"),
    GroundWork = (43, "ground-work"),
    Decision = (44, "decision"),
    Observation = (45, "observation"),
    Person = (46, "person"),
}

impl Kind {
    pub fn number(self) -> u8 {
        self as u8
    }

    pub fn from_number(number: u8) -> Option<Kind> {
        Kind::ALL.get(usize::from(number).checked_sub(1)?).copied()
    }

    /// The sentences that this type has, in the order of their numbers.
    pub fn whats(self) -> impl Iterator<Item = What> {
        What::ALL.iter().copied().filter(move |what| what.kind() == self)
    }
}

/// How bad an event is by itself. What follows from it is an event of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Severity {
    #[default]
    ForTheRecord = 0,
    /// A limit passed or an order not followed, nothing broken.
    LimitPassed = 1,
    /// A part failed or works worse, and its unit can be used or repaired.
    PartFailed = 2,
    UnitLost = 3,
    /// Several units, the vehicle or part of a Site.
    VehicleLost = 4,
    /// A person's life in danger, or a person hurt for more than 30 days after the flight.
    LifeInDanger = 5,
    PersonDied = 6,
}

impl Severity {
    pub const ALL: [Severity; 7] = [
        Severity::ForTheRecord,
        Severity::LimitPassed,
        Severity::PartFailed,
        Severity::UnitLost,
        Severity::VehicleLost,
        Severity::LifeInDanger,
        Severity::PersonDied,
    ];
}

macro_rules! whats {
    ($($name:ident = ($kind:ident, $word:literal, $id:literal, $severity:literal),)*) => {
        /// What happened: the type of an event and the word that says which of its sentences holds.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u16)]
        pub enum What {
            $($name = (Kind::$kind as u16) << 8 | $word,)*
        }

        impl What {
            pub const ALL: &[What] = &[$(What::$name,)*];

            pub fn kind(self) -> Kind {
                match self { $(What::$name => Kind::$kind,)* }
            }

            /// The id of the word, such as `lit`. That of the type stands before it in the documents: `engine-started/lit`.
            pub fn word_id(self) -> &'static str {
                match self { $(What::$name => $id,)* }
            }

            /// By the table. Six events have another one as things stand: a part that `failed` and can be replaced without scrapping
            /// its unit has 2, `signal/lost` and `contact/touched-down` have 1 when the first wasn't planned or the second was past
            /// its limit, and that of someone who fell ill or was injured depends on how badly.
            pub fn severity(self) -> Severity {
                Severity::ALL[match self { $(What::$name => $severity,)* }]
            }
        }
    };
}

whats! {
    EngineStartedLit = (EngineStarted, 1, "lit", 0),
    EngineStartedDidNotLight = (EngineStarted, 2, "did-not-light", 1),
    EngineStartedSpiked = (EngineStarted, 3, "spiked", 1),
    EngineStoppedOrdered = (EngineStopped, 1, "ordered", 0),
    EngineStoppedByItself = (EngineStopped, 2, "by-itself", 1),
    EngineStoppedByRule = (EngineStopped, 3, "by-rule", 1),
    EngineLimitPassed = (EngineLimit, 1, "passed", 1),
    EngineLimitBackWithin = (EngineLimit, 2, "back-within", 0),
    EngineLimitCutShort = (EngineLimit, 3, "cut-short", 0),
    EnginePartFailedFailed = (EnginePartFailed, 1, "failed", 3),
    EnginePartFailedWorksWorse = (EnginePartFailed, 2, "works-worse", 2),
    InstabilityBegan = (Instability, 1, "began", 2),
    InstabilityEnded = (Instability, 2, "ended", 0),
    TankPressureAbove = (TankPressure, 1, "above", 1),
    TankPressureBelow = (TankPressure, 2, "below", 1),
    TankPressureBackWithin = (TankPressure, 3, "back-within", 0),
    TankPressureCutShort = (TankPressure, 4, "cut-short", 0),
    ValveFailedStuck = (ValveFailed, 1, "stuck", 2),
    ValveFailedLeaks = (ValveFailed, 2, "leaks", 2),
    ValveFailedSlow = (ValveFailed, 3, "slow", 2),
    ValveFailedWorksAgain = (ValveFailed, 4, "works-again", 0),
    RanOutDry = (RanOut, 1, "dry", 1),
    RanOutLineEmpty = (RanOut, 2, "line-empty", 1),
    RanOutFlowsAgain = (RanOut, 3, "flows-again", 0),
    LeakOrFireLeaks = (LeakOrFire, 1, "leaks", 1),
    LeakOrFireBurns = (LeakOrFire, 2, "burns", 2),
    LeakOrFireExploded = (LeakOrFire, 3, "exploded", 4),
    LeakOrFireEnded = (LeakOrFire, 4, "ended", 0),
    LoadOverStrengthBroke = (LoadOverStrength, 1, "broke", 3),
    LoadOverStrengthBuckled = (LoadOverStrength, 2, "buckled", 3),
    LoadOverStrengthGaveWay = (LoadOverStrength, 3, "gave-way", 3),
    CrackCriticalPassed = (CrackCritical, 1, "passed", 1),
    SeparationSeparated = (Separation, 1, "separated", 0),
    SeparationOpened = (Separation, 2, "opened", 0),
    SeparationDidNotMove = (Separation, 3, "did-not-move", 2),
    SeparationPartly = (Separation, 4, "partly", 2),
    BreakupBrokeUp = (Breakup, 1, "broke-up", 4),
    AirLoadPassed = (AirLoad, 1, "passed", 1),
    AirLoadBackWithin = (AirLoad, 2, "back-within", 0),
    AirLoadCutShort = (AirLoad, 3, "cut-short", 0),
    HeatShieldPassed = (HeatShield, 1, "passed", 1),
    HeatShieldBackWithin = (HeatShield, 2, "back-within", 0),
    HeatShieldBurnedThrough = (HeatShield, 3, "burned-through", 3),
    HeatShieldCutShort = (HeatShield, 4, "cut-short", 0),
    ParachuteOpened = (Parachute, 1, "opened", 0),
    ParachuteTore = (Parachute, 2, "tore", 2),
    ParachuteDidNotOpen = (Parachute, 3, "did-not-open", 2),
    ParachuteLetGo = (Parachute, 4, "let-go", 0),
    ControlLost = (Control, 1, "lost", 2),
    ControlRegained = (Control, 2, "regained", 0),
    ControlCutShort = (Control, 3, "cut-short", 0),
    ActuatorFailedFailed = (ActuatorFailed, 1, "failed", 3),
    ActuatorFailedWorksWorse = (ActuatorFailed, 2, "works-worse", 2),
    ActuatorFailedWorksAgain = (ActuatorFailed, 3, "works-again", 0),
    SensorFailedStuck = (SensorFailed, 1, "stuck", 2),
    SensorFailedDrifts = (SensorFailed, 2, "drifts", 2),
    SensorFailedSilent = (SensorFailed, 3, "silent", 2),
    SensorFailedReversed = (SensorFailed, 4, "reversed", 2),
    SensorFailedWorksAgain = (SensorFailed, 5, "works-again", 0),
    ComputerStoppedStopped = (ComputerStopped, 1, "stopped", 2),
    ComputerStoppedLate = (ComputerStopped, 2, "late", 1),
    ComputerStoppedRunsAgain = (ComputerStopped, 3, "runs-again", 0),
    PositionFixDisagrees = (PositionFix, 1, "disagrees", 1),
    PositionFixAgreesAgain = (PositionFix, 2, "agrees-again", 0),
    PositionFixCutShort = (PositionFix, 3, "cut-short", 0),
    PowerBusLost = (PowerBus, 1, "lost", 2),
    PowerBusRegained = (PowerBus, 2, "regained", 0),
    PowerBusCutShort = (PowerBus, 3, "cut-short", 0),
    PowerLowLow = (PowerLow, 1, "low", 1),
    PowerLowBackWithin = (PowerLow, 2, "back-within", 0),
    PowerLowCutShort = (PowerLow, 3, "cut-short", 0),
    TemperatureLimitAbove = (TemperatureLimit, 1, "above", 1),
    TemperatureLimitBelow = (TemperatureLimit, 2, "below", 1),
    TemperatureLimitBackWithin = (TemperatureLimit, 3, "back-within", 0),
    TemperatureLimitCutShort = (TemperatureLimit, 4, "cut-short", 0),
    CoolingLostLost = (CoolingLost, 1, "lost", 2),
    CoolingLostRegained = (CoolingLost, 2, "regained", 0),
    CoolingLostCutShort = (CoolingLost, 3, "cut-short", 0),
    CabinPressureFell = (CabinPressure, 1, "fell", 1),
    CabinPressureBackWithin = (CabinPressure, 2, "back-within", 0),
    CabinPressureCutShort = (CabinPressure, 3, "cut-short", 0),
    CabinAirPassed = (CabinAir, 1, "passed", 1),
    CabinAirBackWithin = (CabinAir, 2, "back-within", 0),
    CabinAirCutShort = (CabinAir, 3, "cut-short", 0),
    PartFailedFailed = (PartFailed, 1, "failed", 3),
    PartFailedWorksWorse = (PartFailed, 2, "works-worse", 2),
    PartFailedWorksAgain = (PartFailed, 3, "works-again", 0),
    CrewLimitPassed = (CrewLimit, 1, "passed", 1),
    CrewLimitBackWithin = (CrewLimit, 2, "back-within", 0),
    CrewLimitCutShort = (CrewLimit, 3, "cut-short", 0),
    HealthFellIll = (Health, 1, "fell-ill", 0),
    HealthWasInjured = (Health, 2, "was-injured", 0),
    HealthDied = (Health, 3, "died", 6),
    HealthRecovered = (Health, 4, "recovered", 0),
    SlipSkipped = (Slip, 1, "skipped", 0),
    SlipWrongSwitch = (Slip, 2, "wrong-switch", 0),
    SlipWrongValue = (Slip, 3, "wrong-value", 0),
    CommandByHand = (Command, 1, "by-hand", 0),
    CommandByProcedure = (Command, 2, "by-procedure", 0),
    CommandByRule = (Command, 3, "by-rule", 0),
    GateGo = (Gate, 1, "go", 0),
    GateNoGo = (Gate, 2, "no-go", 0),
    GateGoPastLimit = (Gate, 3, "go-past-limit", 0),
    GateTimeRanOut = (Gate, 4, "time-ran-out", 0),
    AbortByHand = (Abort, 1, "by-hand", 1),
    AbortByRule = (Abort, 2, "by-rule", 1),
    PhaseBegan = (Phase, 1, "began", 0),
    PhaseRegime = (Phase, 2, "regime", 0),
    PhaseTestEnded = (Phase, 3, "test-ended", 0),
    WeatherDiffers = (Weather, 1, "differs", 0),
    WeatherAsForecast = (Weather, 2, "as-forecast", 0),
    LightningStruck = (Lightning, 1, "struck", 1),
    ParticleHitStruck = (ParticleHit, 1, "struck", 1),
    SpaceWeatherBegan = (SpaceWeather, 1, "began", 0),
    SpaceWeatherEnded = (SpaceWeather, 2, "ended", 0),
    SpaceWeatherCrossed = (SpaceWeather, 3, "crossed", 0),
    ContactTouchedDown = (Contact, 1, "touched-down", 0),
    ContactStruck = (Contact, 2, "struck", 3),
    ContactDocked = (Contact, 3, "docked", 0),
    ContactParted = (Contact, 4, "parted", 0),
    ContactLeftTheGround = (Contact, 5, "left-the-ground", 0),
    ContactRestedUnmodeled = (Contact, 6, "rested-unmodeled", 0),
    ContactStruckUnmodeled = (Contact, 7, "struck-unmodeled", 0),
    SignalLost = (Signal, 1, "lost", 0),
    SignalRegained = (Signal, 2, "regained", 0),
    BandLeftLeft = (BandLeft, 1, "left", 0),
    BandLeftBackInside = (BandLeft, 2, "back-inside", 0),
    BandLeftOverdue = (BandLeft, 3, "overdue", 0),
    BandLeftPastRule = (BandLeft, 4, "past-rule", 0),
    BandLeftCutShort = (BandLeft, 5, "cut-short", 0),
    GroundWorkBuilt = (GroundWork, 1, "built", 0),
    GroundWorkInspected = (GroundWork, 2, "inspected", 0),
    GroundWorkTested = (GroundWork, 3, "tested", 0),
    GroundWorkRepaired = (GroundWork, 4, "repaired", 0),
    GroundWorkMoved = (GroundWork, 5, "moved", 0),
    GroundWorkLoaded = (GroundWork, 6, "loaded", 0),
    GroundWorkSensorFitted = (GroundWork, 7, "sensor-fitted", 0),
    GroundWorkSensorRemoved = (GroundWork, 8, "sensor-removed", 0),
    GroundWorkCalibrated = (GroundWork, 9, "calibrated", 0),
    GroundWorkScrapped = (GroundWork, 10, "scrapped", 0),
    GroundWorkReplicaTested = (GroundWork, 11, "replica-tested", 0),
    DecisionDesign = (Decision, 1, "design", 0),
    DecisionPlan = (Decision, 2, "plan", 0),
    DecisionProcedure = (Decision, 3, "procedure", 0),
    DecisionWaiver = (Decision, 4, "waiver", 0),
    DecisionInquiryClosed = (Decision, 5, "inquiry-closed", 0),
    DecisionReadingRefused = (Decision, 6, "reading-refused", 0),
    DecisionBlockFrozen = (Decision, 7, "block-frozen", 0),
    DecisionWaiverRefused = (Decision, 8, "waiver-refused", 0),
    ObservationReading = (Observation, 1, "reading", 0),
    ObservationSeen = (Observation, 2, "seen", 0),
    ObservationCrew = (Observation, 3, "crew", 0),
    ObservationGroundRecord = (Observation, 4, "ground-record", 0),
    ObservationPartItself = (Observation, 5, "part-itself", 0),
    ObservationReplica = (Observation, 6, "replica", 0),
    ObservationReport = (Observation, 7, "report", 0),
    PersonJoined = (Person, 1, "joined", 0),
    PersonTrained = (Person, 2, "trained", 0),
    PersonLastFlight = (Person, 3, "last-flight", 0),
    PersonTookPost = (Person, 4, "took-post", 0),
    PersonLeft = (Person, 5, "left", 0),
}

impl What {
    /// The number of the word within its type, from 1 on.
    pub fn word(self) -> u8 {
        (self as u16 & 0xff) as u8
    }

    pub fn from_numbers(kind: u8, word: u8) -> Option<What> {
        What::ALL.iter().copied().find(|what| what.kind().number() == kind && what.word() == word)
    }

    /// The failure that a heading or an Inquiry names it by, if its type names no mechanism itself.
    pub fn stands_for(self, quantity: Option<Quantity>) -> Option<Mechanism> {
        let number = match self {
            What::EngineStartedDidNotLight => 8,
            What::EngineLimitPassed if quantity == Some(Quantity::CHUG) => 4,
            What::InstabilityBegan => 5,
            What::TankPressureAbove => 12,
            What::ValveFailedStuck | What::ValveFailedLeaks | What::ValveFailedSlow => 14,
            _ if self.kind() == Kind::LoadOverStrength => match quantity {
                Some(Quantity::WALL_STRENGTH) => 6,
                Some(Quantity::SKIN) => 19,
                Some(Quantity::OUTSIDE_PRESSURE) => 20,
                _ => return None,
            },
            What::SensorFailedStuck | What::SensorFailedDrifts | What::SensorFailedSilent | What::SensorFailedReversed => 35,
            What::ComputerStoppedStopped => 36,
            What::ComputerStoppedLate => 38,
            What::LightningStruck => 31,
            What::ParticleHitStruck => 28,
            _ => return None,
        };
        Mechanism::from_number(number)
    }
}

impl Hashed for What {
    fn walk(&self, d: &mut Digest) {
        d.word(*self as u64);
    }
}

impl Hashed for Severity {
    fn walk(&self, d: &mut Digest) {
        d.word(*self as u64);
    }
}
