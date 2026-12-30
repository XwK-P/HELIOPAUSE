//! Moves the campaign clock (docs/tech/02, section 6). Starts no threads.
//!
//! A program makes a `Runner` from a `World`, sends it stamped commands with `apply`, moves its clock with `advance`, and takes
//! what has happened with `take_history`. These are the names of docs/tech/01, section 4. `helio-core` still offers the Runner
//! of the night engine and joins the two later.
#![no_std]
extern crate alloc;

mod ahead;
#[cfg(test)]
mod random;
#[cfg(test)]
mod tests;

mod whole;

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use ahead::Ahead;
pub use helio_command::{Command, Malformed, Refusal, SourceId, Stamped};
pub use helio_data::{DataHash, StaticData};
use helio_ephemeris::Ephemeris;
use helio_frames::BodyId;
pub use helio_record::ObjectId;
use helio_time::{GRID_TICKS, SimDuration, SimTime};
use helio_world::campaign::{Planted, StateHash, World};
pub use whole::{Executor, Need, OneThread, Published, Rehearsed, Reset};

/// How long before an event an object changes regime, and the longest such time of any kind. The search always goes this far
/// past the clock, because results depend on it (docs/tech/02, section 6).
pub const LEAD: SimDuration = SimDuration::from_seconds(60);

/// How much one call of `advance` may do. It changes how far the call gets, never the result of getting there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effort {
    pub passes: u32,
    /// How far past what is needed to compute, for calls to come. Each step ahead takes memory, and only the end of the
    /// known sky limits them.
    pub look_ahead: SimDuration,
}

/// Something that will happen to an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EventId {
    pub object: ObjectId,
    pub at: SimTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    /// The clock is at the last grid time that is not after the one asked for, nor after the end of the known sky.
    Reached(SimTime),
    /// The clock stands ahead of something dangerous. The next call goes on.
    Stopped(SimTime, EventId),
    RanOutOfEffort(SimTime),
    /// The numbers of this object aren't finite soon after the clock. The World stays as it is, and no call gets any further.
    Fault(SimTime, ObjectId),
    /// The clock waits for data that isn't in memory.
    NeedsData(SimTime, Vec<Need>),
    /// The World was made with other planets.
    WrongData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// The craft has passed a point of its path, or hit something.
    Flight(sim_orbit::EventKind, BodyId),
    /// A command had no effect. The object is what it named, or 0 if it named none.
    Refused(Refusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    /// Counted from the start of the campaign.
    pub number: u64,
    pub at: SimTime,
    pub object: ObjectId,
    pub what: What,
}

/// What has happened since the last one was taken, for the campaign file.
#[derive(Clone, Debug, Default)]
pub struct HistoryBatch {
    /// Of craft that coast.
    pub events: Vec<Event>,
    /// The rows of the Record (docs/design/record/03-the-log.md). `stand/runtime` writes the first.
    pub rows: helio_record::HistoryBatch,
}

/// A World, plus what can be worked out from it again.
#[derive(Clone, Debug)]
pub struct Runner {
    world: World,
    /// The steps of each craft from its anchor on.
    ahead: BTreeMap<ObjectId, Ahead>,
    history: HistoryBatch,
    evaluations: u64,
}

impl Runner {
    /// A new campaign, or one from a save.
    pub fn new(world: World) -> Runner {
        Runner { world, ahead: BTreeMap::new(), history: HistoryBatch::default(), evaluations: 0 }
    }

    /// Queues a command for the first grid time at or after its own, which must be later than the clock. Whether its craft is
    /// still there is asked when that time comes, so it doesn't matter how early a command was sent.
    pub fn apply(&mut self, c: Stamped) -> Result<(), Malformed> {
        let expected = self.world.next_number.get(&c.source.0).copied().unwrap_or(0);
        if c.at <= self.world.clock {
            return Err(Malformed::TooLate);
        }
        // No sky is known for longer, and such a time might not round up.
        if c.at.0 > i64::MAX / 2 {
            return Err(Malformed::BadValue);
        }
        if c.seq != expected {
            return Err(Malformed::WrongNumber { expected });
        }
        self.world.next_number.insert(c.source.0, expected + 1);
        self.world.waiting.insert((c.at.ceil_to_grid(), c.source.0, c.seq), c.cmd);
        Ok(())
    }

    /// Moves the clock toward `until`. How the time is split between calls changes nothing, and neither does the order in which
    /// the executor runs what it is given. Nothing is split up for it yet.
    pub fn advance(&mut self, until: SimTime, data: &Arc<StaticData>, effort: Effort, exec: &dyn Executor) -> Progress {
        let _ = exec;
        if data.hash() != self.world.data {
            return Progress::WrongData;
        }
        let sky = &data.ephemeris;
        let until = until.min(sky.known().1).floor_to_grid();
        for _ in 0..effort.passes {
            if self.world.clock >= until {
                break;
            }
            let is_due = self.world.waiting.first_key_value().is_some_and(|((at, _, _), _)| *at <= self.world.clock);
            let kept = is_due.then(|| self.clone());
            self.deliver(sky);
            self.extend(sky, effort.look_ahead);
            if let Some(object) = self.fault() {
                // The World stays at the last commit, and there these commands still waited.
                if let Some(kept) = kept {
                    *self = kept;
                }
                return Progress::Fault(self.world.clock, object);
            }
            let (next, stop) = self.next(until);
            self.commit(next);
            if let Some(event) = stop {
                return Progress::Stopped(next, event);
            }
        }
        let clock = self.world.clock;
        if clock >= until { Progress::Reached(clock) } else { Progress::RanOutOfEffort(clock) }
    }

    /// Carries out the commands that are due.
    fn deliver(&mut self, sky: &Ephemeris) {
        while let Some(entry) = self.world.waiting.first_entry().filter(|entry| entry.key().0 <= self.world.clock) {
            match entry.remove() {
                Command::AllowCampaign(allow) => self.world.allow_campaign = allow,
                Command::HoldOrigin { craft: id, origin } => {
                    let is_there = origin.is_none_or(|body| sky.bodies().any(|(known, _)| known == body));
                    match self.world.crafts.0.get_mut(&id).filter(|_| is_there) {
                        Some(craft) => self.ahead.entry(id).or_default().hold(craft, origin, sky, self.world.clock, &mut self.evaluations),
                        None => self.log(self.world.clock, id, What::Refused(Refusal::NoSuchThing)),
                    }
                }
                // This World has crafts that coast and nothing else that could be asked.
                other => self.log(self.world.clock, other.object().unwrap_or_default(), What::Refused(Refusal::NoSuchThing)),
            }
        }
    }

    /// Computes whole steps past the search horizon.
    fn extend(&mut self, sky: &Ephemeris, look_ahead: SimDuration) {
        let clock = self.world.clock;
        let look_ahead = look_ahead.max(SimDuration(0)).min(sky.known().1.since(clock));
        // One grid time more, so that the clock can move by at least that.
        let horizon = clock.plus(look_ahead).plus(LEAD).plus_ticks(GRID_TICKS);
        for (id, craft) in &self.world.crafts.0 {
            self.ahead.entry(*id).or_default().extend(craft, sky, horizon, &mut self.evaluations);
        }
    }

    /// The object that keeps the clock from moving, because nothing can be known of it after the lead time.
    fn fault(&self) -> Option<ObjectId> {
        let is_near = |at: SimTime| at.plus_ticks(-LEAD.0).floor_to_grid() <= self.world.clock;
        self.ahead.iter().find(|(_, ahead)| ahead.fault().is_some_and(is_near)).map(|(id, _)| *id)
    }

    /// The time to move the clock to, and the danger that it stops for.
    fn next(&mut self, until: SimTime) -> (SimTime, Option<EventId>) {
        let clock = self.world.clock;
        let command = self.world.waiting.first_key_value().map(|((at, _, _), _)| *at);
        let searched = self.ahead.values().filter_map(Ahead::searched).min().map(|at| at.plus_ticks(-LEAD.0).floor_to_grid());
        let next = [command, searched].into_iter().flatten().fold(until, SimTime::min);
        let danger = |(id, ahead): (&ObjectId, &Ahead)| {
            let at = ahead.impact().filter(|_| self.world.crafts.0.get(id).is_some_and(|craft| !craft.warned))?;
            let stop = at.plus_ticks(-LEAD.0).ceil_to_grid().max(clock.plus_ticks(1).ceil_to_grid());
            (stop <= next).then_some((stop, EventId { object: *id, at }))
        };
        let Some((stop, event)) = self.ahead.iter().filter_map(danger).min_by_key(|(stop, _)| *stop) else {
            return (next, None);
        };
        if let Some(craft) = self.world.crafts.0.get_mut(&event.object) {
            craft.warned = true;
        }
        (stop, Some(event))
    }

    /// Writes everything up to a time into the World and moves the clock there.
    fn commit(&mut self, next: SimTime) {
        let mut told = Vec::new();
        self.world.crafts.0.retain(|id, craft| {
            let Some(ahead) = self.ahead.get_mut(id) else { return true };
            let is_there = ahead.commit(craft, self.world.clock, next, |event| told.push((event, *id)));
            if !is_there {
                self.ahead.remove(id);
            }
            is_there
        });
        // Those of one time stay in the order of the objects.
        told.sort_by_key(|(event, _)| event.at);
        for (event, id) in told {
            self.log(event.at, id, What::Flight(event.kind, event.body));
        }
        self.world.clock = next;
    }

    fn log(&mut self, at: SimTime, object: ObjectId, what: What) {
        self.history.events.push(Event { number: self.world.event_count, at, object, what });
        self.world.event_count += 1;
    }

    /// What has happened since this was last called.
    pub fn take_history(&mut self) -> HistoryBatch {
        core::mem::take(&mut self.history)
    }

    /// Makes something happen that nobody ordered. **Only a test may do this.** What has happened so far stays.
    pub fn plant(&mut self, what: Planted) {
        self.world.plant(what);
        self.ahead.clear();
    }

    /// A copy with an empty batch. What has happened so far is told by this Runner alone (docs/tech/04, section 2).
    pub fn fork(&self) -> Runner {
        Runner { history: HistoryBatch::default(), ..self.clone() }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    /// Equal for equal states, on any machine and however the clock got here.
    pub fn hash(&self) -> StateHash {
        self.world.hash()
    }

    /// How often the forces on a craft have been worked out since this Runner was made.
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }
}
