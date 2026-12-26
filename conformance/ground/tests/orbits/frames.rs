//! The body that the craft's numbers are kept about may not change where it goes.

use conformance_ground::probe::{IN_LUNAR_ORBIT, ORION, Probe, Scenario};
use conformance_ground::vector::{Vector, distance};
use conformance_ground::{DAY, Ticks};
use conformance_register::{largest, report};

/// How long the origin stays with one body.
const HALF_DAY: Ticks = DAY / 2;

/// Its places from the Earth each half day for four days. `origins` are held in turn, each for half a day.
fn flight(origins: [&str; 2]) -> Vec<Vector> {
    let mut probe = Probe::fly(&Scenario::new(IN_LUNAR_ORBIT, "earth", ORION));
    let half_day = |n: i64| {
        let origin = origins[(n % 2) as usize];
        probe.hold(Some(origin));
        probe.advance(IN_LUNAR_ORBIT + (n + 1) * HALF_DAY);
        if probe.origin() != origin {
            panic!("the craft's numbers are not kept about the {origin}");
        }
        probe.truth("earth").r
    };
    (0..8).map(half_day).collect()
}

fn apart(one: Vec<Vector>, other: Vec<Vector>) -> f64 {
    largest(one.into_iter().zip(other).map(|(a, b)| distance(a, b)))
}

#[test]
fn origin_changes_nothing() {
    let earth = flight(["earth", "earth"]);
    report(
        "ORB-V11",
        "largest distance in four days between a flight kept about the Earth and one about the Moon",
        apart(earth.clone(), flight(["moon", "moon"])),
    );
    report("ORB-V38", "largest distance in four days between a flight with 8 changes of origin and one without", apart(earth, flight(["moon", "earth"])));
}
