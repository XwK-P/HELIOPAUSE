//! BEN-17: the bill.

use std::collections::BTreeMap;
use std::sync::Arc;

use conformance_register::{largest, report};
use conformance_stand_design::article::{self, ALCOHOL, Change, ENGINE, OXYGEN, Set, TANK, Worked, content, firing, joined, part, site, supplied, work_out};
use conformance_stand_design::result::{hours, off};
use conformance_stand_design::{BAR, MM};
use helio_content::{Block, Crew, OpenPart, Site};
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

fn names(bill: &Bill) -> Vec<&str> {
    bill.jobs.iter().map(|line| line.job.as_str()).collect()
}

/// What a job costs, and nothing that is a number if the bill hasn't got it.
fn job(bill: &Bill, name: &str) -> Work {
    bill.jobs.iter().find(|line| line.job == name).map_or(Work { hours: f64::NAN, days: f64::NAN }, |line| line.work)
}

/// The largest differences from these jobs, in hours and in days.
fn off_jobs(bill: &Bill, jobs: &[(&str, f64, f64)]) -> [f64; 2] {
    println!("{:?}", bill.jobs);
    let hours = jobs.iter().map(|(name, hours, _)| off(job(bill, name).hours, *hours));
    let days = jobs.iter().map(|(name, _, days)| off(job(bill, name).days, *days));
    [largest(hours), largest(days)]
}

fn days_from(from: SimTime, at: Option<SimTime>) -> f64 {
    at.map_or(f64::NAN, |at| at.since(from).seconds() / DAY)
}

#[test]
fn a_firing_costs_what_the_table_says() {
    let same = fired(&firing(&[]), &[]);
    report("BEN-17", "hours of a firing", same.before.hours + same.after.hours);
    report("BEN-17", "days of a firing", same.before.days + same.after.days);
    report("BEN-17", "days of the jobs before the fire", same.before.days);
    report("BEN-17", "days of the jobs after the fire", same.after.days);
    report("BEN-17", "1 if the jobs of a firing aren't those of the table in its order", f64::from(u8::from(names(&same) != JOBS.map(|(name, ..)| name))));
    let [hours, days] = off_jobs(&same, &JOBS);
    report("BEN-17", "largest difference of a job of a firing in hours", hours);
    report("BEN-17", "largest difference of a job of a firing in days", days);
}

#[test]
fn a_part_that_is_new_on_the_stand_is_mounted_first() {
    let mut changed = firing(&[]);
    changed.units.get_mut("engine").expect("the firing has an engine").mounted = false;
    let other = fired(&changed, &[]);
    report("BEN-17", "hours of a firing with another engine", other.before.hours + other.after.hours);
    report("BEN-17", "days of a firing with another engine", other.before.days + other.after.days);
    report("BEN-17", "days until the fire with another engine", days_from(BEGINS, other.fire));
    let wanted: Vec<&str> = ["mount"].into_iter().chain(JOBS.map(|(name, ..)| name)).collect();
    report("BEN-17", "1 if the jobs with another engine aren't mount and then those of the table", f64::from(u8::from(names(&other) != wanted)));

    // Smaller loads, and no unit for any part, which counts as new.
    let small = fired(&Firing { units: BTreeMap::new(), ..firing(&[("oxygen_load", 400.0), ("alcohol_load", 300.0)]) }, &[]);
    report("BEN-17", "hours of mount for three new units", job(&small, "mount").hours);
    report("BEN-17", "hours of load for 400 and 300 kg", job(&small, "load").hours);
    report("BEN-17", "hours of make_safe for 400 and 300 kg", job(&small, "make_safe").hours);
    report("BEN-17", "days until the fire with three new units and 400 and 300 kg", days_from(BEGINS, small.fire));
}

/// Ten people for 10 h a day, `count` with 200 h, `make_safe` for a day at least, and a small crew in front that has nothing to do here.
#[test]
fn another_stand_has_its_own_crew_and_hours() {
    let mut other = Site::clone(&site("base.stand"));
    other.crews.iter_mut().filter(|crew| crew.name == "stand").for_each(|crew| (crew.people, crew.each) = (10.0, 36_000.0));
    other.crews.insert(0, Crew { name: "painters".into(), people: 5.0, each: 28_800.0 });
    other.jobs.iter_mut().filter(|job| job.name == "count").for_each(|job| job.hours = 200.0 * 3600.0);
    other.jobs.iter_mut().filter(|job| job.name == "make_safe").for_each(|job| job.shortest = DAY);
    let firing = Firing { site: Arc::new(other), ..firing(&[]) };
    let worked = work_out(&supplied(), Some(&firing)).expect("the supplied article closes");
    let jobs = JOBS.map(|(name, hours, _)| match name {
        "count" => (name, 200.0, 2.0),
        "load" => (name, hours, 0.5),
        "make_safe" => (name, hours, 1.0),
        _ => (name, hours, hours / 100.0),
    });
    let [hours, days] = off_jobs(&bill(&firing.site, &worked.design, 0.0, BEGINS, &[]), &jobs);
    report("BEN-17", "a stand with another crew and other hours: largest difference of a job in hours", hours);
    report("BEN-17", "a stand with another crew and other hours: largest difference of a job in days", days);
}

/// Two more on the engine, and one on a tank that had none of its kind.
#[test]
fn a_sensor_costs_its_hours() {
    let [mut engine, mut oxygen, alcohol] = [part(ENGINE, &[]), part(TANK, &OXYGEN), part(TANK, &ALCOHOL)];
    engine.sensors.insert("vibration".into(), 3);
    oxygen.sensors.insert("shell_strain".into(), 1);
    let more = work_out(&joined([engine.clone(), oxygen, alcohol]), Some(&firing(&[]))).expect("the supplied article closes with more sensors");
    let (more, same) = (bill(&site("base.stand"), &more.design, 0.0, BEGINS, &[]), fired(&firing(&[]), &[]));
    report("BEN-17", "hours that three more sensors add to check_out", job(&more, "check_out").hours - job(&same, "check_out").hours);
    report("BEN-17", "hours that three more sensors add to read_data", job(&more, "read_data").hours - job(&same, "read_data").hours);
    let build = |part: OpenPart| hours(&work_out(&article::alone(part), None).expect("the supplied engine closes").design, "", "build");
    report("BEN-17", "hours that two more sensors add to building an engine", build(engine) - build(part(ENGINE, &[])));
}

/// The dates count from the moment the crew is free.
#[test]
fn the_fire_and_the_free_stand_have_their_dates() {
    let alone = fired(&firing(&[]), &[]);
    report("BEN-17", "days until the fire", days_from(BEGINS, alone.fire));
    report("BEN-17", "days from the fire until the stand is free", alone.fire.map_or(f64::NAN, |fire| days_from(fire, alone.free)));
    // Jobs that take their shortest time, which is longer than their hours.
    let line = |job: &str, hours: f64, days: f64| BillLine { job: job.into(), work: Work { hours, days } };
    let behind = fired(&firing(&[]), &[line("inspect", 157.8, 1.5), line("refit", 60.0, 0.5)]);
    report("BEN-17", "days by which two days of waiting jobs move the fire", days_from(BEGINS, behind.fire) - days_from(BEGINS, alone.fire));
    report("BEN-17", "days by which two days of waiting jobs move the free stand", days_from(BEGINS, behind.free) - days_from(BEGINS, alone.free));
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
    // One block has other pumps, which is a single value, a single subsystem and more hours. The other has another nozzle, which takes its
    // cooling along.
    let (pumps, nozzle) = (engine(&[("pump_inlet_pressure", Set::To(1.6 * BAR))]), engine(&[("area_ratio", Set::To(5.0)), ("bell_length", Set::To(0.75))]));
    report(
        "BEN-17",
        "hours of drawings for the supplied engine, with one with other pumps and one with another nozzle built",
        hours_for(&first, &[&nozzle, &pumps]),
    );
    report("BEN-17", "hours of drawings for the supplied engine, with nothing built", hours_for(&first, &[]));
    let tank = |supplied: &[Change], changes: &[Change]| work_out(&article::tank(supplied, changes), None).expect("the tank closes");
    let foam = tank(&OXYGEN, &[("insulation", Set::Name("foam"))]);
    report(
        "BEN-17",
        "hours of drawings for a tank with foam, with both supplied tanks and an engine built",
        hours_for(&foam, &[&tank(&OXYGEN, &[]), &tank(&ALCOHOL, &[]), &first]),
    );
}
