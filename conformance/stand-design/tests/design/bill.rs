//! BEN-17: the bill.

use conformance_register::{largest, report};
use conformance_stand_design::article::{self, Change, Set, Worked, content, firing, site, supplied, work_out};
use conformance_stand_design::result::off;
use conformance_stand_design::{BAR, MM};
use helio_content::Block;
use helio_design::{Firing, bill, drawings};
use helio_record::Work;
use helio_time::SimTime;
use helio_view::bench::{Bill, BillLine};

const DAY: f64 = 86_400.0;
/// Some moment of 1951.
const BEGINS: SimTime = SimTime(-15_430_000_000_000_000);

fn hours_of(work: &Work) -> f64 {
    work.hours
}

fn fired(firing: &Firing, waiting: &[BillLine]) -> Bill {
    let worked = work_out(&supplied(), Some(firing)).expect("the supplied article closes");
    bill(&site("base.stand"), &worked.design, 0.0, BEGINS, waiting)
}

/// The rows of docs/design/articles/05, section 5.7, in their order: hours as the parts and the Site add up, and days.
const JOBS: [(&str, f64, f64); 7] = [
    ("check_out", 60.0 + 84.0 + 32.0, 1.1),
    ("load", 20.0 + 27.6, 0.5),
    ("count", 160.0, 1.0),
    ("make_safe", 20.0 + 27.6, 0.5),
    ("read_data", 20.0 + 42.0 + 16.0, 0.5),
    ("inspect", 60.0 + 27.8 + 70.0, 1.0),
    ("refit", 60.0, 0.5),
];

#[test]
fn a_firing_costs_what_the_table_says() {
    let same = fired(&firing(&[]), &[]);
    report("BEN-17", "hours of a firing", same.before.hours + same.after.hours);
    report("BEN-17", "days of a firing", same.before.days + same.after.days);
    let names: Vec<&str> = same.jobs.iter().map(|line| line.job.as_str()).collect();
    println!("{:?}", same.jobs);
    report("BEN-17", "1 if the jobs of a firing aren't those of the table in its order", f64::from(u8::from(names != JOBS.map(|(name, ..)| name))));
    let work = |job: &str| same.jobs.iter().find(|line| line.job == job).map(|line| line.work);
    let hours = JOBS.map(|(job, hours, _)| off(work(job).map_or(f64::NAN, |work| hours_of(&work)), hours));
    let days = JOBS.map(|(job, _, days)| off(work(job).map_or(f64::NAN, |work| work.days), days));
    report("BEN-17", "largest difference of a job of a firing in hours", largest(hours));
    report("BEN-17", "largest difference of a job of a firing in days", largest(days));

    let mut changed = firing(&[]);
    changed.units.get_mut("engine").expect("the firing has an engine").mounted = false;
    let other = fired(&changed, &[]);
    report("BEN-17", "hours of a firing with another engine", other.before.hours + other.after.hours);
    report("BEN-17", "days of a firing with another engine", other.before.days + other.after.days);
}

/// The dates count from the moment the crew is free.
#[test]
fn the_fire_and_the_free_stand_have_their_dates() {
    let days = |at: Option<SimTime>, from: SimTime| at.map_or(f64::NAN, |at| at.since(from).seconds() / DAY);
    let alone = fired(&firing(&[]), &[]);
    report("BEN-17", "days until the fire", days(alone.fire, BEGINS));
    report("BEN-17", "days from the fire until the stand is free", alone.fire.map_or(f64::NAN, |fire| days(alone.free, fire)));
    let line = |job: &str, days: f64| BillLine { job: job.into(), work: Work { hours: 160.0 * days, days } };
    let behind = fired(&firing(&[]), &[line("inspect", 1.5), line("refit", 0.5)]);
    report("BEN-17", "days by which two days of waiting jobs move the fire", days(behind.fire, BEGINS) - days(alone.fire, BEGINS));
    report("BEN-17", "days by which two days of waiting jobs move the free stand", days(behind.free, BEGINS) - days(alone.free, BEGINS));
    let same = [behind.before.hours - alone.before.hours, behind.after.hours - alone.after.hours, behind.jobs.len() as f64 - alone.jobs.len() as f64];
    report("BEN-17", "hours and jobs that waiting jobs add to the bill", largest(same.map(f64::abs)));
}

#[test]
fn what_breaks_is_named_under_the_bill() {
    let repairs = fired(&firing(&[]), &[]).if_it_breaks;
    let of = |at: usize, read: fn(&Work) -> f64| repairs.as_ref().map_or(f64::NAN, |both| read(&both[at]));
    report("BEN-17", "hours of repair if the engine breaks", of(0, hours_of));
    report("BEN-17", "days of repair if the engine breaks", of(0, |work| work.days));
    report("BEN-17", "hours of repair after an explosion", of(1, hours_of));
    report("BEN-17", "days of repair after an explosion", of(1, |work| work.days));
}

fn engine(changes: &[Change]) -> Worked {
    work_out(&article::engine(changes), None).unwrap_or_else(|reasons| panic!("{changes:?} doesn't close: {reasons:?}"))
}

fn block(worked: &Worked) -> Block {
    worked.values.part("").expect("a part alone has the empty name").clone()
}

const DESIGN_B: [Change; 2] = [("chamber_pressure", Set::To(20.0 * BAR)), ("wall_thickness", Set::Auto)];

/// Building is a job of the assembly building, which has a crew of its own.
fn built(worked: &Worked, among: &[Block]) -> Bill {
    let drawings = drawings(content(), &block(worked), among);
    bill(&site("base.assembly-building"), &worked.design, drawings, BEGINS, &[])
}

#[test]
fn a_unit_costs_by_the_care_it_gets() {
    let first = engine(&[]);
    let again = built(&first, &[block(&first)]);
    let at = |level: usize| again.build.as_ref().map_or(f64::NAN, |levels| levels[level].hours);
    report("BEN-17", "hours of an engine of block 1 at level A", at(0));
    report("BEN-17", "hours of an engine of block 1 at level B", at(1));
    report("BEN-17", "hours of an engine of block 1 at level C", at(2));
    report("BEN-17", "hours of an engine of block 1 at level D", at(3));
    report(
        "BEN-17",
        "hours for drawings that a finished block costs",
        // A bill without drawings has no entry for them.
        drawings(content(), &block(&first), &[block(&first)]) + again.drawings.map_or(0.0, |work| work.hours), // not a limit: none is 0 hours
    );
}

/// With the drawings and tools, which no level changes.
#[test]
fn the_first_unit_of_a_new_block_pays_for_its_drawings() {
    let bill = built(&engine(&DESIGN_B), &[block(&engine(&[]))]);
    let all = |level: usize, read: fn(&Work) -> f64| {
        let work = bill.build.as_ref().map_or(f64::NAN, |levels| read(&levels[level]));
        work + bill.drawings.as_ref().map_or(f64::NAN, read)
    };
    report("BEN-17", "hours of the first engine of design B at level C", all(2, hours_of));
    report("BEN-17", "days of the first engine of design B at level C", all(2, |work| work.days));
    report("BEN-17", "hours of the first engine of design B at level A", all(0, hours_of));
    report("BEN-17", "days of the first engine of design B at level A", all(0, |work| work.days));
}

/// The nearest block is the one that leaves the fewest hours to pay (docs/design/articles/01, section 1.9).
#[test]
fn drawings_start_from_the_nearest_block() {
    let (first, fine, b) = (engine(&[]), engine(&[("orifice_diameter", Set::To(2.5 * MM))]), engine(&DESIGN_B));
    let hours_for = |worked: &Worked, among: &[&Worked]| drawings(content(), &block(worked), &among.iter().map(|worked| block(worked)).collect::<Vec<_>>());
    report("BEN-17", "hours of drawings for holes of 2.5 mm", hours_for(&fine, &[&first]));
    report(
        "BEN-17",
        "hours of drawings for holes of 2.5 mm, with design B built before and after the first engine",
        largest([hours_for(&fine, &[&b, &first]), hours_for(&fine, &[&first, &b])]),
    );
}
