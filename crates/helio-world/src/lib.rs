//! The committed state of the world: what is saved, copied and hashed (docs/tech/02, section 2).
#![no_std]
extern crate alloc;

pub mod campaign;
mod digest;
mod stand;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use helio_command::SourceId;
use helio_command::night::{Command, CutoffCause, Event, EventKind, StandId};
use helio_time::SimTime;
use sim_propulsion::Built;
pub use stand::{RESIDUAL, Stage, Stand};

/// How many of the latest events, and of the latest spoken lines, the World keeps for the interface.
const KEPT: usize = 64;

/// Air at the site.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub pressure: f64,
    pub temperature: f64,
    /// 0 to 1.
    pub relative_humidity: f64,
    /// Mean wind along the scene's x and z, m/s.
    pub wind: [f64; 2],
}

/// Something said on the control room's loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    StandClear,
    RecordersOn,
    Number(u8),
    Ignition,
    Mainstage,
    Shutdown,
    Result { seconds: u32, cause: CutoffCause, good: bool },
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub number: u64,
    pub at: SimTime,
    pub line: Line,
}

#[derive(Clone, Debug)]
pub struct World {
    pub clock: SimTime,
    /// Fixes everything left to chance, such as the bias of the sensors and the roughness of combustion.
    pub seed: u64,
    pub site: Site,
    pub stand: Stand,
    pub attended: Option<StandId>,
    /// Commands that have not taken hold, in the order they will.
    pub waiting: BTreeMap<(SimTime, SourceId, u64), Command>,
    /// The number each source must use next.
    pub next_number: BTreeMap<SourceId, u64>,
    pub events: Vec<Event>,
    pub event_count: u64,
    pub said: Vec<Said>,
    pub said_count: u64,
}

impl World {
    /// The night test stand of the first static firing: tanks full and the pump already cold. Its air is that of
    /// missions/first-static-firing.md, section 2, and its wind the 3 m/s of the scene's direction sheet.
    pub fn night_stand(seed: u64) -> World {
        let site = Site { pressure: helio_math::ATM, temperature: 288.15, relative_humidity: 0.60, wind: [1.7, -2.5] };
        World {
            clock: SimTime::ZERO,
            seed,
            stand: Stand::new(StandId(1), &site),
            site,
            attended: None,
            waiting: BTreeMap::new(),
            next_number: BTreeMap::new(),
            events: Vec::new(),
            event_count: 0,
            said: Vec::new(),
            said_count: 0,
        }
    }

    /// The same stand with another engine on it, built from the same drawings (PRP-M18).
    pub fn with_engine(mut self, serial: u64) -> World {
        self.stand.built = Built::draw(self.seed, serial);
        self
    }

    pub fn log(&mut self, kind: EventKind) {
        let event = Event { number: self.event_count, at: self.clock, kind };
        keep(&mut self.events, event);
        self.event_count += 1;
    }

    pub fn say(&mut self, line: Line) {
        let said = Said { number: self.said_count, at: self.clock, line };
        keep(&mut self.said, said);
        self.said_count += 1;
    }
}

fn keep<T>(list: &mut Vec<T>, item: T) {
    if list.len() == KEPT {
        list.remove(0);
    }
    list.push(item);
}
