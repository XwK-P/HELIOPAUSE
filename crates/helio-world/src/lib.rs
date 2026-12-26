//! The committed state of the world: what is saved, copied and hashed (docs/tech/02, section 2).
#![no_std]
extern crate alloc;

mod stand;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use helio_command::{Command, Event, EventKind, SourceId, StandId};
use helio_time::SimTime;
pub use stand::{Stand, Stage};

/// How many of the latest events the World keeps for the interface.
const KEPT_EVENTS: usize = 64;

#[derive(Clone, Debug)]
pub struct World {
    pub clock: SimTime,
    /// Fixes everything hidden, such as how this engine differs from its drawings.
    pub seed: u64,
    pub stand: Stand,
    pub attended: Option<StandId>,
    /// Commands that have not taken hold, in the order they will.
    pub waiting: BTreeMap<(SimTime, SourceId, u64), Command>,
    /// The number each source must use next.
    pub next_number: BTreeMap<SourceId, u64>,
    pub events: Vec<Event>,
    pub event_count: u64,
}

impl World {
    /// The night test stand, tanks full and the pump already cold.
    pub fn night_stand(seed: u64) -> World {
        World {
            clock: SimTime::ZERO,
            seed,
            stand: Stand::new(StandId(1)),
            attended: None,
            waiting: BTreeMap::new(),
            next_number: BTreeMap::new(),
            events: Vec::new(),
            event_count: 0,
        }
    }

    pub fn log(&mut self, kind: EventKind) {
        if self.events.len() == KEPT_EVENTS {
            self.events.remove(0);
        }
        self.events.push(Event { number: self.event_count, at: self.clock, kind });
        self.event_count += 1;
    }
}
