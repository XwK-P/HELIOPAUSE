//! What the control room of the one engine sees that burns at night. The whole game's view stands at the head of this crate, and
//! this goes when the test stand of the Stand's World replaces that engine's.

use alloc::string::String;
use alloc::vec::Vec;
use helio_record::night::{Event, Refusal, StandId};
use helio_time::SimTime;

/// One instrument on the stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Channel {
    ChamberPressure,
    Thrust,
    PumpSpeed,
    OxygenTankPressure,
    AlcoholTankPressure,
    OxygenLevel,
    AlcoholLevel,
    PeroxideLevel,
    ThroatWallTemperature,
    NozzleWallTemperature,
    PumpTemperature,
    OxygenFlow,
    AlcoholFlow,
    DelugeFlow,
}

/// SI, except levels, which are a fraction of a full tank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Pascal,
    Newton,
    RadianPerSecond,
    Kelvin,
    KilogramPerSecond,
    Fraction,
}

impl Channel {
    pub fn unit(self) -> Unit {
        match self {
            Channel::ChamberPressure | Channel::OxygenTankPressure | Channel::AlcoholTankPressure => Unit::Pascal,
            Channel::Thrust => Unit::Newton,
            Channel::PumpSpeed => Unit::RadianPerSecond,
            Channel::OxygenLevel | Channel::AlcoholLevel | Channel::PeroxideLevel => Unit::Fraction,
            Channel::ThroatWallTemperature | Channel::NozzleWallTemperature | Channel::PumpTemperature => Unit::Kelvin,
            Channel::OxygenFlow | Channel::AlcoholFlow | Channel::DelugeFlow => Unit::KilogramPerSecond,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Channel::ChamberPressure => "Chamber pressure",
            Channel::Thrust => "Thrust",
            Channel::PumpSpeed => "Pump speed",
            Channel::OxygenTankPressure => "Oxygen tank pressure",
            Channel::AlcoholTankPressure => "Alcohol tank pressure",
            Channel::OxygenLevel => "Oxygen level",
            Channel::AlcoholLevel => "Alcohol level",
            Channel::PeroxideLevel => "Peroxide level",
            Channel::ThroatWallTemperature => "Throat wall",
            Channel::NozzleWallTemperature => "Nozzle wall",
            Channel::PumpTemperature => "Oxygen pump",
            Channel::OxygenFlow => "Oxygen flow",
            Channel::AlcoholFlow => "Alcohol flow",
            Channel::DelugeFlow => "Deluge water",
        }
    }
}

impl Unit {
    /// A value in the unit a person reads on a dial, and that unit's symbol.
    pub fn shown(self, value: f64) -> (f64, &'static str) {
        match self {
            Unit::Pascal => (value / 1e5, "bar"),
            Unit::Newton => (value / 1e3, "kN"),
            Unit::RadianPerSecond => (value * 60.0 / core::f64::consts::TAU, "rpm"),
            Unit::Kelvin => (value - 273.15, "°C"),
            Unit::KilogramPerSecond => (value, "kg/s"),
            Unit::Fraction => (value * 100.0, "%"),
        }
    }
}

/// One reading with the marks on its dial, all in `channel.unit()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub channel: Channel,
    pub value: f64,
    /// Where the dial ends.
    pub full_scale: f64,
    /// The value in steady running, if there is one.
    pub rated: Option<f64>,
    /// Trouble below and above these while the engine runs.
    pub low: Option<f64>,
    pub high: Option<f64>,
}

impl Reading {
    pub fn outside_limits(&self) -> bool {
        self.low.is_some_and(|l| self.value < l) || self.high.is_some_and(|h| self.value > h)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValveId {
    MainOxygen,
    MainAlcohol,
    Peroxide,
    OxygenBleed,
    OxygenVent,
    Purge,
    Deluge,
}

/// How far open a valve is, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Valve {
    pub id: ValveId,
    pub open: f64,
}

/// Where the stand is in a test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Step {
    /// People may approach. Ready to be armed.
    #[default]
    Safe,
    Armed,
    /// T-10 s to T-0.
    Count,
    /// Main valves open, chamber not yet at 90%.
    Start,
    Mainstage,
    /// Valves closing, tail-off, purge.
    Shutdown,
    /// Purged. The water still runs.
    Cooldown,
}

/// What a button would do now: `Ok`, or the reason it would be refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buttons {
    pub arm: Result<(), Refusal>,
    pub fire: Result<(), Refusal>,
    pub shutdown: Result<(), Refusal>,
}

/// Who is speaking on the control room's loop, named by position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Speaker {
    TestConductor,
}

impl Speaker {
    pub fn title(self) -> &'static str {
        match self {
            Speaker::TestConductor => "TEST CONDUCTOR",
        }
    }
}

/// A line spoken on the loop. `at` is the moment it begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Callout {
    pub number: u64,
    pub at: SimTime,
    pub speaker: Speaker,
    pub line: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub time: SimTime,
    pub stand: StandId,
    pub step: Step,
    /// Seconds since the ignition command, negative during the count.
    /// Stops at cutoff and stays until the next count.
    pub clock: Option<f64>,
    /// Planned run, s.
    pub planned_seconds: f64,
    /// Seconds of thrust above 90% in this test or the last one.
    pub mainstage_seconds: f64,
    /// Tests that got as far as the ignition command.
    pub tests: u32,
    pub buttons: Buttons,
    pub readings: Vec<Reading>,
    pub valves: Vec<Valve>,
    /// The latest events, oldest first.
    pub events: Vec<Event>,
    /// The latest lines spoken, oldest first.
    pub callouts: Vec<Callout>,
}

impl View {
    pub fn reading(&self, channel: Channel) -> Option<&Reading> {
        self.readings.iter().find(|r| r.channel == channel)
    }

    pub fn last_event(&self) -> Option<&Event> {
        self.events.last()
    }
}
