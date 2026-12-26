//! The interface between the simulation and the programs that show it (docs/tech/01, section 4).
#![no_std]
extern crate alloc;

mod publish;
mod sequence;

use alloc::sync::Arc;
pub use helio_command::{self as command, Command, Malformed, SourceId, StandId, Stamped};
pub use helio_seen::{self as seen, Seen};
pub use helio_time::SimTime;
use helio_time::GRID_TICKS;
pub use helio_view::{self as view, View};
pub use helio_world::World;

/// A World, plus what can be worked out from it again.
#[derive(Clone, Debug)]
pub struct Runner {
    world: World,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// The clock is at the last 10 ms step that is not after the requested time.
    Reached(SimTime),
}

/// What leaves the core: instruments for the interface, and true states for drawing and sound.
#[derive(Clone, Debug)]
pub struct Published {
    pub view: Arc<View>,
    pub seen: Arc<Seen>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateHash(pub u64);

impl Runner {
    pub fn new(world: World) -> Runner {
        Runner { world }
    }

    /// Queues a command for the first 10 ms step at or after its time. Whether it is allowed is
    /// decided when that step comes, and a refusal is an event in the `View`.
    pub fn apply(&mut self, c: Stamped) -> Result<(), Malformed> {
        let expected = self.world.next_number.get(&c.source).copied().unwrap_or(0);
        check(&c, &self.world, expected)?;
        self.world.next_number.insert(c.source, expected + 1);
        self.world.waiting.insert((c.at.ceil_to_grid(), c.source, c.seq), c.cmd);
        Ok(())
    }

    /// Moves the clock toward `until` in 10 ms steps. How the time is split between calls changes nothing.
    pub fn advance(&mut self, until: SimTime) -> Progress {
        while self.world.clock.plus_ticks(GRID_TICKS) <= until {
            self.world.clock = self.world.clock.plus_ticks(GRID_TICKS);
            sequence::deliver(&mut self.world);
            sequence::step(&mut self.world);
        }
        Progress::Reached(self.world.clock)
    }

    pub fn publish(&self) -> Published {
        Published { view: Arc::new(publish::view(&self.world)), seen: Arc::new(publish::seen(&self.world)) }
    }

    /// An exact copy.
    pub fn fork(&self) -> Runner {
        self.clone()
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn hash(&self) -> StateHash {
        StateHash(self.world.clock.0 as u64)
    }
}

fn check(c: &Stamped, world: &World, expected: u64) -> Result<(), Malformed> {
    if c.at <= world.clock {
        return Err(Malformed::TooLate);
    }
    if c.seq != expected {
        return Err(Malformed::WrongNumber { expected });
    }
    match c.cmd {
        Command::Attend(id) if id != world.stand.id => Err(Malformed::UnknownTarget),
        Command::Arm { seconds } if !(1.0..=command::LONGEST_TEST).contains(&seconds) => Err(Malformed::BadValue),
        Command::SetFloodlights(b) if !(0.0..=1.0).contains(&b) => Err(Malformed::BadValue),
        _ => Ok(()),
    }
}
