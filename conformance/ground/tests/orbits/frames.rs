//! The body that the craft's numbers are kept about may not change where it goes.

use conformance_ground::probe::{IN_LUNAR_ORBIT, ORION, Probe, Scenario};
use conformance_ground::vector::{Vector, distance};
use conformance_ground::{DAY, Ticks};
use conformance_register::{largest, report};

/// How long the origin stays with one body.
const HALF_DAY: Ticks = DAY / 2;

/// Four flights in the orbit of Artemis I that start 2.5 days apart.
///
/// Where two segments of a fitted Moon meet, it jumps, and a craft whose numbers are kept about it must not jump along. The
/// tests don't know where that is. These flights last 4 days each and cover 11.5 days without a gap. So wherever the segments
/// begin, one that is shorter than 10 days ends during a flight. With the 4.55 days of ORB-M1 even a craft that jumps along stays
/// within the limit. With segments of 7 days and more it doesn't.
fn starts() -> [Scenario; 4] {
    let mut probe = Probe::fly(&Scenario::new(IN_LUNAR_ORBIT, "earth", ORION));
    [0, 1, 2, 3].map(|n| {
        let start = IN_LUNAR_ORBIT + n * 5 * HALF_DAY;
        probe.advance(start);
        Scenario::new(start, "earth", probe.truth("earth"))
    })
}

/// Its places from the Earth each half day for four days. `origins` are held in turn, each for half a day.
fn flight(scenario: &Scenario, origins: [&str; 2]) -> Vec<Vector> {
    let mut probe = Probe::fly(scenario);
    let half_day = |n: i64| {
        let origin = origins[(n % 2) as usize];
        probe.hold(Some(origin));
        probe.advance(scenario.start + (n + 1) * HALF_DAY);
        if probe.origin() != origin {
            panic!("the craft's numbers are not kept about the {origin}");
        }
        probe.truth("earth").r
    };
    (0..8).map(half_day).collect()
}

/// The largest distance between a flight kept about the Earth throughout and one with these origins.
fn apart(starts: &[Scenario], origins: [&str; 2]) -> f64 {
    let worst = |scenario| largest(flight(scenario, ["earth", "earth"]).into_iter().zip(flight(scenario, origins)).map(|(a, b)| distance(a, b)));
    largest(starts.iter().map(worst))
}

#[test]
fn origin_changes_nothing() {
    let starts = starts();
    report("ORB-V11", "largest distance in four days between a flight kept about the Earth and one about the Moon", apart(&starts, ["moon", "moon"]));
    report("ORB-V38", "largest distance in four days between a flight with 8 changes of origin and one without", apart(&starts, ["moon", "earth"]));
}
