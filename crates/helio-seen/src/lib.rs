//! True positions and states that drawing and sound may read (docs/tech/03, section 2).
//! Instruments and Procedures must not depend on this crate.
#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use helio_math::DVec3;
use helio_packets::Plume;
pub use helio_record::{DefinitionHash, ObjectId};
use helio_time::SimTime;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnginePhase {
    #[default]
    Off,
    Chilldown,
    Ready,
    Ignition,
    Spool,
    Mainstage,
    Shutdown,
}

/// Everything about one engine that can be seen or heard.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EngineFx {
    pub phase: EnginePhase,
    /// Chamber pressure as a fraction of rated.
    pub chamber: f64,
    pub chamber_pressure: f64,
    /// Turbopump speed as a fraction of rated.
    pub shaft_speed: f64,
    /// 0 to 1, how strongly the igniter burns.
    pub igniter: f64,
    /// Liquid oxygen bleeding through the engine, kg/s.
    pub chill_flow: f64,
    /// Leftover alcohol that burns slowly at the nozzle lip once the main valves have closed, kg/s. It falls
    /// by half every second.
    pub lazy_flow: f64,
    /// Steam and oxygen from the peroxide turbine, leaving by its own duct, kg/s.
    pub turbine_exhaust: f64,
    /// Hot-side wall temperature at the throat and nozzle lip, K.
    pub wall_temperature: [f64; 2],
    pub plume: Plume,
}

/// The test stand's own machinery.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StandFx {
    /// Water onto the deflector, kg/s.
    pub deluge_flow: f64,
    /// Oxygen vapor from the tank vent, kg/s.
    pub tank_vent: f64,
    /// 0 to 1.
    pub floodlights: f64,
    /// Rotating warning beacon.
    pub beacon: bool,
}

/// Air at the site.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SiteAir {
    pub pressure: f64,
    pub temperature: f64,
    /// 0 to 1.
    pub relative_humidity: f64,
    /// Horizontal wind, m/s, east and south in the scene's x and z.
    pub wind: [f64; 2],
}

impl SiteAir {
    /// m/s, in dry air (PRP-M23).
    pub fn sound_speed(&self) -> f64 {
        20.05 * helio_math::sqrt(self.temperature)
    }
}

/// Where something is and how it is turned, in meters of the scene around the stand. A vehicle that leaves it gets a frame with
/// the Seat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub at: DVec3,
    /// A unit quaternion: x, y, z, w.
    pub turn: [f64; 4],
}

impl Default for Pose {
    fn default() -> Pose {
        Pose { at: DVec3::ZERO, turn: [0.0, 0.0, 0.0, 1.0] }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wholeness {
    #[default]
    Whole,
    /// It still stands where it stood, and doesn't work any more.
    Broken,
    /// Only pieces are left of it.
    Gone,
}

/// A unit that stands somewhere: an engine, a tank. Its shape follows from its block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnitFx {
    pub unit: ObjectId,
    pub block: DefinitionHash,
    /// The number that is painted on it.
    pub serial: u32,
    pub wholeness: Wholeness,
    /// Of the origin of its shape, which for an engine is the middle of the throat.
    pub pose: Pose,
    /// How thick the frost on its skin is, m.
    pub frost: f64,
    /// Of its skin, K.
    pub skin: f64,
    /// Firings it has had, for the marks of heat on it.
    pub firings: u32,
    /// Its place in `engines`, if it is one that runs.
    pub engine: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum VisualKind {
    /// Gas under pressure tears its vessel open.
    #[default]
    Burst,
    /// Spilled propellants burn at once.
    Fireball,
    /// The flame comes through the side of a wall.
    BurnThrough,
    /// Something comes off, such as blades or a line.
    Shed,
}

/// Something that is seen and heard at a moment, and isn't a state of a unit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VisualEvent {
    /// Counted up in the campaign, so that nobody draws or plays one twice.
    pub number: u64,
    pub at: SimTime,
    pub kind: VisualKind,
    pub unit: ObjectId,
    /// In the scene.
    pub place: DVec3,
    /// What it sets free, J.
    pub energy: f64,
    /// Of the propellants that burn or fly off, kg.
    pub propellant: f64,
    /// Of the pieces, kg.
    pub pieces: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub time: SimTime,
    pub engines: Vec<EngineFx>,
    pub stand: StandFx,
    pub air: SiteAir,
    /// What stands on the stand.
    pub units: Vec<UnitFx>,
    /// Those of the last ten seconds, the oldest first.
    pub events: Vec<VisualEvent>,
}
