//! What the agency's people do and by when: the jobs of a Site, one after another, and what its stores hold
//! (docs/design/articles/05-a-firing.md, section 5.7). A part of the World.
#![no_std]
extern crate alloc;

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use helio_content::Site;
use helio_record::{JobId, Mechanism, ObjectId, TestId};
use helio_time::SimTime;

helio_math::state! {
    /// A job that waits or is done now.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Job {
        saved pub id: JobId,
        /// By the name of the Site file, such as `check_out`.
        saved pub job: String,
        /// The one that booked it.
        saved pub test: Option<TestId>,
        saved pub unit: Option<ObjectId>,
        /// Seconds of one person's work, with those that the Site itself adds.
        saved pub hours: f64,
        saved pub begins: SimTime,
        saved pub ends: SimTime,
    }
}

/// What somebody orders.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub job: String,
    /// Seconds of one person's work that the design or the sensors need. What the Site itself adds stands in its file, and for `repair`
    /// that is all.
    pub hours: f64,
    pub test: Option<TestId>,
    pub unit: Option<ObjectId>,
}

/// What went wrong in a test, as the log has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Broken {
    /// Every unit that stood there, by the name of its part, such as `engine`.
    pub units: Vec<(String, ObjectId)>,
    /// Each failure, and the unit in which it happened.
    pub failures: Vec<(Mechanism, ObjectId)>,
    /// Something exploded (event 9).
    pub exploded: bool,
}

/// What that costs besides the bill.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Toll {
    pub lost: Vec<ObjectId>,
    /// `repair` or `rebuild`, which comes after `inspect`. Nothing if nothing is lost.
    pub job: Option<String>,
    /// The engine is lost, and nobody refits it.
    pub no_refit: bool,
}

/// How the end of a test decides what is lost and what the stand needs. The worst that happened counts.
pub fn toll(broken: &Broken) -> Toll {
    let _ = broken;
    unimplemented!("stand/calendar")
}

helio_math::state! {
    /// The work of one Site.
    #[derive(Clone, Debug)]
    pub struct Calendar {
        /// The object that the Site is in the World.
        saved pub site: ObjectId,
        /// The id of its file.
        saved pub id: String,
        /// The file itself, which the content has under that id.
        cache pub file: Arc<Site>,
        /// In the order in which they are done.
        saved jobs: Vec<Job>,
        /// What each store holds, kg, and since when it fills up again.
        saved stores: Vec<(f64, SimTime)>,
        saved next: u64,
    }
}

impl Calendar {
    /// Nobody works, and the stores are full.
    pub fn new(site: ObjectId, file: Arc<Site>, at: SimTime) -> Calendar {
        let stores = file.stores.iter().map(|store| (store.holds, at)).collect();
        Calendar { site, id: file.id.clone(), file, jobs: Vec::new(), stores, next: 0 }
    }

    /// Books jobs, each behind the one that the Site file names.
    pub fn book(&mut self, orders: &[Order], at: SimTime) -> Vec<JobId> {
        let _ = (orders, at, &mut self.next);
        unimplemented!("stand/calendar")
    }

    /// A test has cost more than its bill. Books the job of the toll behind the `inspect` of that test, and takes its `refit` away if
    /// there is nothing left to refit.
    pub fn broke(&mut self, test: TestId, toll: &Toll, at: SimTime) {
        let _ = (test, toll, at);
        unimplemented!("stand/calendar")
    }

    /// Takes away what a test had booked and nobody has begun by this time. A job that begins at this very moment has begun, and what has
    /// begun is done to its end.
    pub fn cancel(&mut self, test: TestId, at: SimTime) {
        let _ = (test, at);
        unimplemented!("stand/calendar")
    }

    /// Takes the jobs out that are done by this time, in the order in which they ended.
    pub fn done(&mut self, by: SimTime) -> Vec<Job> {
        let _ = by;
        unimplemented!("stand/calendar")
    }

    /// Takes this much out of a store, and gives what there was if that is less.
    pub fn take(&mut self, store: &str, amount: f64, at: SimTime) -> f64 {
        let _ = (store, amount, at);
        unimplemented!("stand/calendar")
    }

    /// kg.
    pub fn left(&self, store: &str, at: SimTime) -> Option<f64> {
        let _ = (store, at, &self.stores);
        unimplemented!("stand/calendar")
    }

    pub fn jobs(&self) -> &[Job] {
        &self.jobs
    }

    /// The next moment at which a job begins or ends.
    pub fn next_change(&self, after: SimTime) -> Option<SimTime> {
        self.jobs.iter().flat_map(|job| [job.begins, job.ends]).filter(|at| *at > after).min()
    }

    /// When a stand is free again. Nothing if it is.
    pub fn busy_until(&self, work: &str, at: SimTime) -> Option<SimTime> {
        let _ = (work, at);
        unimplemented!("stand/calendar")
    }
}
