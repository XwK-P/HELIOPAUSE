//! The campaign's World: coasting craft among the planets (docs/tech/02, section 2). The test stand of the night engine
//! still has a World of its own, at the head of this crate.
//!
//! It holds committed state only: a coasting craft as it was at its anchor, the start of the step that spans the clock.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use helio_command::Command;
pub use helio_data::DataHash;
use helio_data::StaticData;
use helio_ephemeris::Ephemeris;
use helio_frames::{BodyId, FrameId, State};
use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::{ChannelId, Event, Mechanism, Names, ObjectId, Rules, Value};
use helio_time::SimTime;
use sim_orbit::{Bulk, Coast, Flight};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateHash(pub u64);

/// Objects of one kind by their ids. Each has a fingerprint of its own, so a difference can be traced to an object.
#[derive(Clone, Debug)]
pub struct Table<T>(pub BTreeMap<ObjectId, T>);

impl<T: Hashed> Hashed for Table<T> {
    fn walk(&self, d: &mut Digest) {
        d.word(self.0.len() as u64);
        for (id, object) in &self.0 {
            id.walk(d);
            d.word(object.digest());
        }
    }
}

helio_math::state! {
    /// A craft that coasts.
    #[derive(Clone, Debug)]
    pub struct Craft {
        label pub name: String,
        saved pub bulk: Bulk,
        /// Closest approaches are found to these bodies.
        saved pub targets: Vec<BodyId>,
        /// The body that its numbers are kept about by command.
        saved pub held: Option<BodyId>,
        /// Whether the clock has stopped ahead of its impact, which it does once. A command that changes the path has to clear
        /// it. `HoldOrigin` doesn't change it.
        saved pub warned: bool,
        saved pub coast: Coast,
    }
}

impl Craft {
    /// What its path depends on besides its own motion.
    pub fn flight<'a>(&'a self, sky: &'a Ephemeris) -> Flight<'a> {
        Flight { sky, bulk: self.bulk, targets: &self.targets, held: self.held }
    }

    /// Where it really is at the clock, measured from the barycenter or from a body. **Only tools may ask.** The game shows
    /// what the agency knows.
    pub fn truth(&self, sky: &Ephemeris, clock: SimTime, from: FrameId) -> State {
        let Coast { at, origin, state, .. } = self.coast;
        if clock > at
            && let Ok(leg) = self.flight(sky).leg(&self.coast, &mut 0)
        {
            return leg.seen_from(sky, from, clock);
        }
        // The scheduler lets the clock pass no time that it has no step for.
        debug_assert!(clock == at, "the craft's place isn't known at the clock");
        sky.shift(FrameId::Body(origin), from, at.into()).apply(state, FrameId::Body(origin))
    }
}

helio_math::state! {
    /// What is saved, copied and hashed.
    #[derive(Clone, Debug)]
    pub struct World {
        saved pub clock: SimTime,
        saved pub data: DataHash,
        saved pub allow_campaign: bool,
        saved pub crafts: Table<Craft>,
        /// Commands that have not taken hold, in the order they will: by time, source and number.
        saved pub waiting: BTreeMap<(SimTime, u32, u64), Command>,
        /// The number each source must use next.
        saved pub next_number: BTreeMap<u32, u64>,
        /// How many events there have been. The events themselves go to the campaign file.
        saved pub event_count: u64,
    }
}

impl World {
    pub fn new(clock: SimTime, data: DataHash) -> World {
        World { clock, data, allow_campaign: false, crafts: Table(BTreeMap::new()), waiting: BTreeMap::new(), next_number: BTreeMap::new(), event_count: 0 }
    }

    /// A campaign on its first day (docs/design/record/06-heritage.md, section 6.7). The seed decides everything that is drawn.
    pub fn first_day(data: &StaticData, seed: u64, rules: Rules) -> World {
        let _ = (data, seed, rules);
        unimplemented!("stand/runtime")
    }

    /// A World in which every field has a value of its own, for the tests of saving. Another seed gives another value to each.
    pub fn varied(data: &StaticData, seed: u64) -> World {
        let _ = (data, seed);
        unimplemented!("stand/runtime")
    }

    /// Makes something happen that nobody ordered. **Only a test may do this.** It is part of the state from then on, so a copy
    /// has it too.
    pub fn plant(&mut self, what: Planted) {
        let _ = what;
        unimplemented!("stand/runtime")
    }

    /// Everything that is true of an object, by the addresses of its channels and by the names of its hidden numbers in the
    /// simulation documents. **Only tests and the analysis of a failure may ask.**
    pub fn truth(&self, object: ObjectId) -> BTreeMap<String, Value> {
        let _ = object;
        unimplemented!("stand/runtime")
    }

    pub fn hash(&self) -> StateHash {
        StateHash(self.digest())
    }

    /// The fingerprint of each object, to find the one that differs.
    pub fn object_hashes(&self) -> impl Iterator<Item = (ObjectId, u64)> {
        self.crafts.0.iter().map(|(id, craft)| (*id, craft.digest()))
    }
}

/// What a test can put into a World.
#[derive(Clone, Debug, PartialEq)]
pub enum Planted {
    /// This goes wrong with this unit at this time, whatever its state.
    Failure {
        unit: ObjectId,
        mechanism: Mechanism,
        at: SimTime,
    },
    /// From this time on a sensor of a channel reads this, or nothing. So it has failed, and the log gets its row as for any other cause:
    /// `stuck`, or `silent`. Sensors count from 1, and 0 is all of them.
    Reading {
        channel: ChannelId,
        sensor: u8,
        from: SimTime,
        reads: Option<f64>,
    },
    /// The channel reads what is true again, with a row `works-again` for each sensor that had failed.
    TrueReading {
        channel: ChannelId,
        from: SimTime,
    },
    /// A hidden number of a unit or a block, by its name in the simulation documents.
    Truth {
        object: ObjectId,
        name: String,
        value: f64,
    },
    /// The numbers of this object stop being numbers, or the program that computes it breaks off.
    NotANumber {
        object: ObjectId,
        at: SimTime,
    },
    Crash {
        object: ObjectId,
        at: SimTime,
    },
    /// These rows are what has happened, by their ids, and these the names that they use. The causes that the World keeps are taken
    /// from them anew: what it names, and what led to that (docs/tech/04, section 2). Its open tests and Inquiries go on naming the
    /// same ids.
    Rows {
        events: Vec<Event>,
        /// The World's own, and what the rows need beside them.
        names: Names,
    },
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use helio_ephemeris::Body;
    use helio_math::DVec3;

    use super::*;

    fn world() -> World {
        let sky = Ephemeris::at_rest(vec![(Body::still("sun", 1.0, 1.0, None), DVec3::ZERO)]);
        let first = State { r: DVec3::new(1e6, 0.0, 0.0), v: DVec3::new(0.0, 1e3, 0.0) };
        let bulk = Bulk { mass: 1.0, sunlit_area: 0.0 };
        let targets = vec![BodyId(0)];
        let coast = Flight { sky: &sky, bulk, targets: &targets, held: None }.begin(SimTime(0), FrameId::Barycentric, first);
        let craft = Craft { name: "probe".into(), bulk, targets, held: None, warned: false, coast };
        let mut world = World::new(SimTime(0), DataHash(sky.digest()));
        world.crafts.0.insert(ObjectId(1), craft.clone());
        world.crafts.0.insert(ObjectId(2), craft);
        world.waiting.insert((SimTime(1), 1, 1), hold(1, Some(BodyId(1))));
        world
    }

    fn hold(craft: u64, origin: Option<BodyId>) -> Command {
        Command::HoldOrigin { craft: ObjectId(craft), origin }
    }

    /// Puts something else in the place of the command that waits.
    fn wait_for(world: &mut World, key: (i64, u32, u64), command: Command) {
        world.waiting = [((SimTime(key.0), key.1, key.2), command)].into();
    }

    /// The hash sees every part of the state, down to the last bit of a number.
    #[test]
    fn any_change_of_state_changes_the_hash() {
        let first = world().hash();
        assert_eq!(world().hash(), first);
        let changes: [fn(&mut World); 28] = [
            |w| w.clock.0 += 1,
            |w| w.data.0 += 1,
            |w| w.allow_campaign = true,
            |w| w.event_count += 1,
            |w| assert_eq!(w.next_number.insert(0, 0), None),
            |w| w.waiting.clear(),
            |w| wait_for(w, (2, 1, 1), hold(1, Some(BodyId(1)))),
            |w| wait_for(w, (1, 2, 1), hold(1, Some(BodyId(1)))),
            |w| wait_for(w, (1, 1, 2), hold(1, Some(BodyId(1)))),
            |w| wait_for(w, (1, 1, 1), hold(2, Some(BodyId(1)))),
            |w| wait_for(w, (1, 1, 1), hold(1, Some(BodyId(0)))),
            |w| wait_for(w, (1, 1, 1), hold(1, None)),
            |w| drop(w.crafts.0.remove(&ObjectId(2))),
            |w| {
                let second = w.crafts.0.remove(&ObjectId(2)).expect("it is there");
                w.crafts.0.insert(ObjectId(3), second);
            },
            |w| craft(w).bulk.mass += 1e-15,
            |w| craft(w).bulk.sunlit_area = -0.0,
            |w| craft(w).targets.push(BodyId(0)),
            |w| craft(w).held = Some(BodyId(0)),
            |w| craft(w).warned = true,
            |w| craft(w).coast.at.0 += 1,
            |w| craft(w).coast.origin.0 += 1,
            |w| craft(w).coast.state.v.z += 1e-300,
            |w| craft(w).coast.step.0 += 1,
            |w| craft(w).coast.sides.outbound ^= true,
            |w| craft(w).coast.sides.above ^= true,
            |w| craft(w).coast.sides.inside[0] ^= true,
            |w| craft(w).coast.sides.underground[0] ^= true,
            |w| craft(w).coast.sides.receding[0] ^= true,
        ];
        for (n, change) in changes.iter().enumerate() {
            let mut changed = world();
            change(&mut changed);
            assert_ne!(changed.hash(), first, "change {n}");
        }
        let allowing = [false, true].map(|allow| {
            let mut changed = world();
            wait_for(&mut changed, (1, 1, 1), Command::AllowCampaign(allow));
            changed.hash()
        });
        assert_ne!(allowing[0], allowing[1]);
    }

    fn craft(world: &mut World) -> &mut Craft {
        world.crafts.0.get_mut(&ObjectId(1)).expect("it is there")
    }

    #[test]
    fn a_difference_is_traced_to_an_object_and_names_are_no_state() {
        let mut changed = world();
        craft(&mut changed).name = "another".into();
        assert_eq!(changed.hash(), world().hash());
        craft(&mut changed).coast.state.r.x += 1e-9;
        let differ: Vec<bool> = world().object_hashes().zip(changed.object_hashes()).map(|(a, b)| a != b).collect();
        assert_eq!(differ, [true, false]);
    }
}
