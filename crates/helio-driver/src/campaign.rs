//! A running campaign, as every program that plays holds one: the core with its clock, the drafts on the Bench, the copies at the
//! gates and the runs in the background (docs/tech/01, section 5, and docs/tech/02, sections 6 and 15). `stand/runtime` builds it.
//!
//! The game calls it once for each picture. A test drives it without any: it asks, moves the clock, and reads what a screen would
//! be given.

use std::sync::Arc;

use helio_command::{Request, Stamped};
use helio_core::campaign::{Planted, Progress, Runner, Seen, SimTime, StaticData, World};
use helio_record::{BandHash, CallRow, Event, EventId, InquiryRow, Names, Rules, SampleBlock, TestRow};
use helio_save::{File, Trouble};
use helio_view::Given;
use helio_view::bench::Prediction;

pub use crate::report::{Fault, Report};

pub struct Campaign {
    data: Arc<StaticData>,
    pub(crate) runner: Runner,
    pub(crate) log: Log,
    pub(crate) kept: Vec<Kept>,
    work: Work,
    /// Nothing for a campaign that nobody keeps.
    pub(crate) file: Option<File>,
    pub(crate) trouble: Option<Trouble>,
    report: Option<Report>,
}

/// Everything that has happened, as the campaign file holds it. A test, a Call or an Inquiry that is still open has its row too, as it
/// is now. **A test may read it.** The game shows of it what somebody has seen.
#[derive(Clone, Debug, Default)]
pub struct Log {
    /// By their ids.
    pub events: Vec<Event>,
    pub names: Names,
    pub tests: Vec<TestRow>,
    pub calls: Vec<CallRow>,
    pub inquiries: Vec<InquiryRow>,
    pub samples: Vec<SampleBlock>,
}

/// A campaign as its commands, from its first day on. Done again by the same version of the core it gives the same hash.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub version: String,
    pub seed: u64,
    pub rules: Rules,
    pub commands: Vec<Stamped>,
    pub reached: SimTime,
    pub hash: u64,
}

/// A copy of the World at a gate.
pub(crate) struct Kept {
    pub(crate) gate: EventId,
    pub(crate) world: World,
}

/// How much has been worked out since the campaign was opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub settles: u64,
    pub designs: u64,
    /// Firings that were run in the background, those that were stopped early included.
    pub runs: u64,
    pub stopped: u64,
}

impl Campaign {
    /// A new campaign on its first day that no file keeps, for tests and tools. The game uses [`Campaign::create`] and
    /// [`Campaign::open`].
    pub fn new(data: Arc<StaticData>, seed: u64, rules: Rules) -> Campaign {
        let world = World::first_day(&data, seed, rules);
        Campaign::begin(data, world, None)
    }

    pub(crate) fn begin(data: Arc<StaticData>, world: World, file: Option<File>) -> Campaign {
        Campaign { data, runner: Runner::new(world), log: Log::default(), kept: Vec::new(), work: Work::default(), file, trouble: None, report: None }
    }

    /// What a screen has asked for. A command goes to the core with the time of the next step, everything else happens here.
    pub fn request(&mut self, request: Request) {
        let _ = request;
        unimplemented!("stand/runtime")
    }

    /// So many real seconds go by, and the clock runs as fast as it was asked to and may. Once something has gone wrong in the
    /// core it stands, and `report` says what.
    pub fn advance(&mut self, dt: f64) {
        let _ = dt;
        unimplemented!("stand/runtime")
    }

    /// Moves the clock to a time without any real time, for tests and for takes. It stops where the core stops it, and answers no
    /// gate.
    pub fn run_to(&mut self, until: SimTime) -> Progress {
        let _ = until;
        unimplemented!("stand/runtime")
    }

    /// Does a recording again.
    pub fn replay(data: Arc<StaticData>, recording: &Recording) -> Campaign {
        let _ = (data, recording);
        unimplemented!("stand/runtime")
    }

    pub fn recording(&self) -> Recording {
        unimplemented!("stand/runtime")
    }

    /// Waits until no run is open in the background, so that every band has its last word.
    pub fn finish_runs(&mut self) {
        unimplemented!("stand/runtime")
    }

    /// What a page or a Console is given now.
    pub fn given(&mut self) -> Given {
        unimplemented!("stand/runtime")
    }

    /// What an eye at the stand would see.
    pub fn seen(&self) -> Arc<Seen> {
        unimplemented!("stand/runtime")
    }

    /// The prediction that a panel shows or that a Commit has named, as [`Runner::supply_band`] takes it. Nothing for one that is
    /// still being worked out, or that nothing here names any more.
    pub fn prediction(&self, band: BandHash) -> Option<Arc<Prediction>> {
        let _ = band;
        unimplemented!("stand/runtime")
    }

    /// Makes something happen that nobody ordered. Only a test may do this.
    pub fn plant(&mut self, what: Planted) {
        self.runner.plant(what);
    }

    /// A copy that goes on by itself, with its drafts and its gates. No file keeps it.
    pub fn copy(&self) -> Campaign {
        let kept = self.kept.iter().map(|kept| Kept { gate: kept.gate, world: kept.world.clone() }).collect();
        Campaign {
            data: self.data.clone(),
            runner: self.runner.fork(),
            log: self.log.clone(),
            kept,
            work: self.work,
            file: None,
            trouble: None,
            report: self.report.clone(),
        }
    }

    /// A copy in which this log is what has happened, for its World too. **Only a test may do this.** It has put another true cause in
    /// the place of one that nobody saw, and no page may read differently for it (REC-07).
    ///
    /// Every field stands here by name, so that whoever adds one decides what becomes of it: what was worked out from the other log
    /// stays behind.
    pub fn with_log(&self, log: Log) -> Campaign {
        let Campaign { data, mut runner, log: _, kept, work, file, trouble, report } = self.copy();
        runner.plant(Planted::Rows { events: log.events.clone(), names: log.names.clone() });
        Campaign { data, runner, log, kept, work, file, trouble, report }
    }

    /// What went wrong in the core. Nothing as long as nothing has.
    pub fn report(&self) -> Option<&Report> {
        self.report.as_ref()
    }

    pub fn data(&self) -> &Arc<StaticData> {
        &self.data
    }

    pub fn runner(&self) -> &Runner {
        &self.runner
    }

    pub fn log(&self) -> &Log {
        &self.log
    }

    /// The gates that can be gone back to, the last one first.
    pub fn gates(&self) -> Vec<EventId> {
        self.kept.iter().rev().map(|kept| kept.gate).collect()
    }

    pub fn work(&self) -> Work {
        self.work
    }
}
