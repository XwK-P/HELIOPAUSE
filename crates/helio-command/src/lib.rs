//! What a player can ask for, and what the simulation reports back (docs/tech/01, section 4).
//! Drawing and sound may not depend on this crate.
#![no_std]
extern crate alloc;

mod channel;

pub use channel::{ChannelId, Throw};

use helio_time::SimTime;

/// Whoever sends commands. Each source numbers its own commands from zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub u32);

impl SourceId {
    pub const PLAYER: SourceId = SourceId(0);
}

/// A test stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StandId(pub u64);

/// The length of a test nobody has changed, s.
pub const USUAL_TEST: f64 = 14.0;
/// The longest test that may be planned, s. Full tanks last a little longer.
pub const LONGEST_TEST: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// The player takes this stand's control room.
    Attend(StandId),
    /// Clear the stand: beacon on, and a planned run in seconds from the ignition command.
    Arm { seconds: f64 },
    /// Start the automatic count at T-10 s.
    Fire,
    /// Cut off a running engine, stop a count, or stand down when armed.
    Shutdown,
    /// Brightness, 0 to 1.
    SetFloodlights(f64),
    /// Cooling water by hand. The count turns it on by itself.
    SetDeluge(bool),
}

/// A command and when it takes hold. Times round up to the next 10 ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamped {
    pub at: SimTime,
    pub source: SourceId,
    pub seq: u64,
    pub cmd: Command,
}

/// Why `apply` turned a command away at once. These are wrong whatever the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Malformed {
    BadValue,
    UnknownTarget,
    /// Not after the clock.
    TooLate,
    /// Not the source's next number.
    WrongNumber {
        expected: u64,
    },
}

/// Why a well-formed command could not be carried out when its time came.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    NotArmed,
    AlreadyArmed,
    CountRunning,
    EngineRunning,
    /// The last test is still being made safe.
    StandNotSafe,
    /// The pumps are still too warm for liquid oxygen.
    PumpNotChilled,
    NotEnoughPropellant,
    /// The deflector needs its water while the engine burns.
    DelugeNeeded,
    NothingToStop,
}

impl Refusal {
    /// A sentence for the interface.
    pub fn reason(self) -> &'static str {
        match self {
            Refusal::NotArmed => "Arm the stand first.",
            Refusal::AlreadyArmed => "The stand is already armed.",
            Refusal::CountRunning => "The count is already running.",
            Refusal::EngineRunning => "The engine is running.",
            Refusal::StandNotSafe => "The last test is still being made safe.",
            Refusal::PumpNotChilled => "The pump is too warm for liquid oxygen.",
            Refusal::NotEnoughPropellant => "There is not enough propellant for the planned run.",
            Refusal::DelugeNeeded => "The deflector needs its water while the engine burns.",
            Refusal::NothingToStop => "There is nothing to stop.",
        }
    }
}

/// Why the engine was shut down or a count stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CutoffCause {
    Commanded,
    PlannedDuration,
    /// The chamber did not light within a second.
    NoIgnition,
    /// Thrust did not reach 90% in time.
    SlowStart,
    ChamberPressureHigh,
    ChamberPressureLow,
    WallTooHot,
    PropellantLow,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EventKind {
    Refused {
        cmd: Command,
        why: Refusal,
    },
    Armed,
    CountStarted,
    /// The count was stopped or the stand stood down before the ignition command.
    StoodDown,
    DelugeOn,
    /// The oxygen vent has closed and nitrogen flows in.
    TanksPressurized,
    /// The ignition command, which is zero on the test clock.
    IgniterLit,
    MainValvesOpen,
    ChamberLit,
    Mainstage,
    Cutoff(CutoffCause),
    ValvesClosed,
    PurgeStarted,
    DelugeOff,
    StandSafe,
}

/// Something that happened, numbered in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    pub number: u64,
    pub at: SimTime,
    pub kind: EventKind,
}
