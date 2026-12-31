//! What the Runner of the whole game does besides moving its clock (docs/tech/01, section 4). `stand/runtime` builds it.

use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_content::Values;
use helio_record::{BandHash, EventId, ObjectId, RecordHash, Value};
use helio_seen::Seen;
use helio_terrain::TileId;
use helio_view::View;
use helio_view::bench::Prediction;

use crate::{Runner, StaticData};

/// Runs numbered tasks on whatever threads the caller has.
pub trait Executor {
    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync));
}

/// One after another, on this thread.
#[derive(Clone, Copy, Debug, Default)]
pub struct OneThread;

impl Executor for OneThread {
    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        (0..count).for_each(task);
    }
}

/// What leaves the core: what the control room knows, and what an eye at the stand would see.
#[derive(Clone, Debug)]
pub struct Published {
    pub view: Arc<View>,
    pub seen: Arc<Seen>,
}

/// What the clock waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Tile(TileId),
    /// A flight that a job flies ahead of the clock.
    Flight(RecordHash),
    /// The prediction that a Commit named. Never [`BandHash::NONE`].
    Band(BandHash),
}

/// What a rehearsal fires.
#[derive(Clone, Debug, PartialEq)]
pub struct Rehearsed {
    pub stand: ObjectId,
    /// It may be a draft that nobody has built.
    pub design: Values,
    /// The unit for each part. Nothing for the next one of its block.
    pub units: Vec<Option<ObjectId>>,
    pub text: Arc<str>,
    pub given: Vec<Value>,
    /// Every uncertain number at its mean, in place of one that is drawn.
    pub at_the_mean: bool,
    /// Parts that can't break, for a design that is past a limit.
    pub unbreakable: bool,
}

/// One cause, put back to its reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reset {
    pub cause: EventId,
}

impl Runner {
    /// What may be shown now. It shares what hasn't changed with the one before. No hash holds which flights are open.
    pub fn publish(&self, data: &StaticData, open: &[ObjectId], before: Option<&Published>) -> Published {
        let _ = (data, open, before);
        unimplemented!("stand/runtime")
    }

    /// The prediction that a Commit has named, once its runs are done.
    pub fn supply_band(&mut self, band: BandHash, result: Arc<Prediction>) {
        let _ = (band, result);
        unimplemented!("stand/runtime")
    }

    /// A new World for a rehearsal, made from what the agency believes. This one doesn't change.
    pub fn rehearsal(&self, data: &StaticData, what: &Rehearsed, seed: u64) -> Runner {
        let _ = (data, what, seed);
        unimplemented!("stand/runtime")
    }

    /// After a test: a copy from before it, with the truth and with these causes put back. What comes out may be shown only as a
    /// time, an action and causes that are known already.
    pub fn what_if(&self, data: &StaticData, resets: &[Reset]) -> Runner {
        let _ = (data, resets);
        unimplemented!("stand/runtime")
    }

    /// Forgets everything that can be worked out again, as a save and a load do. It changes no result.
    pub fn empty(&mut self) {
        *self = Runner { history: core::mem::take(&mut self.history), ..Runner::new(self.world.clone()) };
    }
}
