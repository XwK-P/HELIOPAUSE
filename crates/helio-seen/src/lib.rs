//! True positions and states that drawing and sound may read (docs/tech/03, section 2).
//! Instruments and Procedures must not depend on this crate.
#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use helio_packets::Plume;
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub time: SimTime,
    pub engines: Vec<EngineFx>,
    pub stand: StandFx,
    pub air: SiteAir,
}
