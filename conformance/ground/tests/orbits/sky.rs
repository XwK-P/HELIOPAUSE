//! Planets, dates and turning axes against tables that SPICE made (oracles/ground).

use conformance_ground::kepler::State;
use conformance_ground::probe::{Probe, Scenario};
use conformance_ground::table::{cell, rows, vector};
use conformance_ground::vector::{distance, minus};
use conformance_ground::{SECOND, Ticks};
use conformance_register::{largest, report};

/// Any craft in the real sky. These tests only ask about the sky.
fn sky() -> Probe {
    Probe::fly(&Scenario::new(0, "sun", State { r: [1.5e11, 0.0, 0.0], v: [0.0, 3.0e4, 0.0] }))
}

#[test]
fn places_the_planets() {
    let mut sky = sky();
    let bodies: Vec<_> = rows("planets.csv", "body,ticks,x,y,z,vx,vy,vz")
        .into_iter()
        .map(|row| (row[0].clone(), cell::<Ticks>(&row, 1), State { r: vector(&row, 2), v: vector(&row, 5) }))
        .collect();
    let mut miss = |name: &str, from: &str, at: Ticks, there: State| {
        let State { r, v } = sky.body(name, from, at);
        [distance(r, there.r), distance(v, there.v) * 1e3]
    };
    let mut misses: Vec<[f64; 2]> = bodies.iter().map(|(name, at, there)| miss(name, "barycenter", *at, *there)).collect();
    // At J2000 and the two ends of the campaign the table holds every body, so there it also says where they are from each other.
    for (name, at, there) in &bodies {
        for (from, _, here) in bodies.iter().filter(|(from, when, _)| from != name && when == at) {
            misses.push(miss(name, from, *at, State { r: minus(there.r, here.r), v: minus(there.v, here.v) }));
        }
    }
    // Where a body is also follows from where the craft is from there. The clock stands at J2000 all the time.
    let from_barycenter = sky.truth("barycenter");
    for (name, _, there) in bodies.iter().filter(|(_, at, _)| *at == 0) {
        let from_there = sky.truth(name);
        let (r, v) = (minus(from_barycenter.r, from_there.r), minus(from_barycenter.v, from_there.v));
        misses.push([distance(r, there.r), distance(v, there.v) * 1e3]);
    }
    report("ORB-V45a", "largest distance of a body from DE440", largest(misses.iter().map(|m| m[0])));
    report("ORB-V45b", "largest error of a body's velocity from DE440", largest(misses.iter().map(|m| m[1])));
}

#[test]
fn turns_dates_into_times() {
    let mut sky = sky();
    let dates = rows("dates.csv", "utc,ticks");
    let miss = |time: Ticks, row: &[String]| (time - cell::<Ticks>(row, 1)).abs() as f64 / SECOND as f64 * 1e6;
    let asked: Vec<f64> = dates.iter().map(|row| miss(sky.ticks(&row[0]), row)).collect();
    // Every eighth of them starts a flight.
    let started = dates.iter().step_by(8).map(|row| miss(Probe::starts_on(&row[0]), row));
    report("ORB-V46", "largest error of a date turned into a time", largest(asked.into_iter().chain(started)));
}

#[test]
fn turns_the_planets() {
    let mut sky = sky();
    // The distance between the tips of two unit vectors is the angle between them when it is small.
    let miss = |row: Vec<String>| {
        let axes = sky.axes(&row[0], cell(&row, 1));
        largest([0, 1, 2].map(|i| distance(axes[i], vector(&row, 2 + 3 * i))))
    };
    report("ORB-V47", "largest angle of an axis from pck00011", largest(rows("axes.csv", "body,ticks,ax,ay,az,bx,by,bz,cx,cy,cz").into_iter().map(miss)));
}
