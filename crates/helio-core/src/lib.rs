//! The interface between the simulation and the programs that show it (docs/tech/01, section 4).
//!
//! A program makes a `Runner` from a `World`, sends it stamped commands with `apply`, moves its clock with
//! `advance` and reads the result with `publish`.
#![no_std]
extern crate alloc;

mod callouts;
pub mod campaign;
mod instruments;
mod physics;
mod publish;
mod sequence;

use alloc::sync::Arc;
/// The names of the night engine. Those of the whole game are in `campaign`.
pub use helio_command::night::{self as command, Command, Stamped, StandId};
pub use helio_command::{Malformed, SourceId};
use helio_packets::Plume;
pub use helio_seen::{self as seen, Seen};
use helio_time::GRID_TICKS;
pub use helio_time::SimTime;
pub use helio_view::night::{self as view, View};
pub use helio_world::World;
use sim_propulsion::{Engine, EngineDesign};

/// A fingerprint of the core's source, of the locked libraries and of the compiler, but not of any content. Only in the same
/// version do the same commands give the same bits (docs/tech/07, section 3).
pub const VERSION: &str = env!("HELIO_CORE_VERSION");

/// A World, plus what can be worked out from it again.
#[derive(Clone, Debug)]
pub struct Runner {
    world: World,
    engine: Arc<Engine>,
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
        let engine = Engine::new(EngineDesign::alcohol_93_kn(), world.stand.built, world.seed);
        Runner { world, engine: Arc::new(engine) }
    }

    /// Queues a command for the first 10 ms step at or after its time, which must be later than the clock.
    /// Whether it is allowed is decided when that step comes, and a refusal is an event in the `View`.
    pub fn apply(&mut self, c: Stamped) -> Result<(), Malformed> {
        let expected = self.world.next_number.get(&c.source).copied().unwrap_or(0);
        check(&c, &self.world, expected)?;
        self.world.next_number.insert(c.source, expected + 1);
        self.world.waiting.insert((c.at.ceil_to_grid(), c.source, c.seq), c.cmd);
        Ok(())
    }

    /// Moves the clock toward `until` in 10 ms steps. How the time is split between calls changes nothing, so
    /// keep `until` as a running total and not as the clock plus a frame.
    pub fn advance(&mut self, until: SimTime) -> Progress {
        while self.world.clock.plus_ticks(GRID_TICKS) <= until {
            let orders = sequence::orders(&self.world);
            let before = self.world.stand.engine.clone();
            physics::step(&mut self.world, &self.engine, &orders);
            self.world.clock = self.world.clock.plus_ticks(GRID_TICKS);
            sequence::deliver(&mut self.world, &self.engine);
            sequence::follow(&mut self.world, &before, orders.deluge);
        }
        Progress::Reached(self.world.clock)
    }

    pub fn publish(&self) -> Published {
        Published { view: Arc::new(publish::view(&self.world, &self.engine)), seen: Arc::new(publish::seen(&self.world, &self.engine)) }
    }

    /// The exhaust of this stand's engine in steady running at rated chamber pressure, in the site's air.
    /// It never changes while the Runner lives, so a program can prepare from it once.
    pub fn rated_exhaust(&self) -> Plume {
        self.engine.rated_plume(self.world.site.pressure)
    }

    /// An exact copy.
    pub fn fork(&self) -> Runner {
        self.clone()
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Equal for equal states, on any machine and however the clock got here.
    pub fn hash(&self) -> StateHash {
        StateHash(self.world.digest())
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
