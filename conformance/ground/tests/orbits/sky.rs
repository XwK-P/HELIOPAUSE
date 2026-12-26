//! Planets, dates and turning axes against tables that SPICE made (oracles/ground).

use conformance_ground::kepler::State;
use conformance_ground::probe::{Probe, Scenario};
use conformance_ground::table::{cell, rows, vector};
use conformance_ground::vector::distance;
use conformance_ground::{SECOND, Ticks};
use conformance_register::{largest, report};

/// Any craft in the real sky. These tests only ask about the sky.
fn sky() -> Probe {
    Probe::fly(&Scenario::new(0, "sun", State { r: [1.5e11, 0.0, 0.0], v: [0.0, 3.0e4, 0.0] }))
}

#[test]
fn places_the_planets() {
    let mut sky = sky();
    let miss = |row: Vec<String>| distance(sky.body(&row[0], "barycenter", cell(&row, 1)).r, vector(&row, 2));
    report("ORB-V45", "largest distance of a body from DE440", largest(rows("planets.csv", "body,ticks,x,y,z").into_iter().map(miss)));
}

#[test]
fn turns_dates_into_times() {
    let mut sky = sky();
    let miss = |row: Vec<String>| (sky.ticks(&row[0]) - cell::<Ticks>(&row, 1)).abs() as f64 / SECOND as f64 * 1e6;
    report("ORB-V46", "largest error of a date turned into a time", largest(rows("dates.csv", "utc,ticks").into_iter().map(miss)));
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
