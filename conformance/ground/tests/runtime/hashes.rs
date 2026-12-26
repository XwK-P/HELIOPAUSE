//! RUN-02: looking ahead is only a cache, so it changes no hash.

use std::collections::BTreeSet;

use conformance_ground::kepler::State;
use conformance_ground::probe::{IN_LUNAR_ORBIT, ORION, Probe, Scenario};
use conformance_ground::vector::plus;
use conformance_ground::{DAY, Ticks};
use conformance_register::{largest, report};

const LOOKS: [Ticks; 3] = [0, DAY, 30 * DAY];

/// Around the Moon just outside its sphere of influence, into that sphere and out again, out of the Earth's sphere and on
/// around the Sun, and a cruise with long steps. All start at 0h TDB on 26 November 2022.
fn flights() -> [Scenario; 4] {
    let closer = State { v: plus(ORION.v, [0.0, 300.0, 0.0]), ..ORION };
    let faster = State { v: plus(ORION.v, [900.0, -900.0, 0.0]), ..ORION };
    let cruise = State { r: [1.2e11, 1.1e11, 4.0e10], v: [-2.2e4, 2.3e4, 1.0e4] };
    let sunlit = Scenario { sunlit_area: 15.0, ..Scenario::new(IN_LUNAR_ORBIT, "sun", cruise) };
    let from_earth = |first| Scenario::new(IN_LUNAR_ORBIT, "earth", first);
    [from_earth(ORION), from_earth(closer), from_earth(faster), sunlit]
}

/// The hash after 1, 3, 9 and 27 days, reached in calls of a day.
fn hashes(scenario: &Scenario, look_ahead: Ticks) -> Vec<String> {
    let mut probe = Probe::fly(scenario);
    let mut day = 0;
    let mut reach = |last: i64| {
        while day != last {
            day += 1;
            probe.advance_looking_ahead(scenario.start + day * DAY, look_ahead);
        }
        probe.hash()
    };
    [1, 3, 9, 27].map(&mut reach).into()
}

#[test]
fn looking_ahead_changes_no_hash() {
    let flights = flights();
    let of_flight = |scenario: &Scenario| {
        let runs = LOOKS.map(|look| hashes(scenario, look));
        let at_one_time = |n: usize| runs.iter().map(|run| &run[n]).collect::<BTreeSet<_>>().len() as f64;
        largest([0, 1, 2, 3].map(at_one_time))
    };
    let most = largest(std::thread::scope(|s| flights.each_ref().map(|f| s.spawn(move || of_flight(f))).map(|run| run.join().expect("every flight ends"))));
    // A hash that never changes would agree with itself, and so would one that doesn't see a millimeter.
    let mut nudged = flights[0].clone();
    nudged.first.r[0] += 1e-3;
    let mut others = hashes(&flights[0], 0);
    others.extend(hashes(&nudged, 0));
    let sees = others.iter().collect::<BTreeSet<_>>().len() == others.len();
    report("RUN-02", "different hashes of one flight at one time", if sees { most } else { f64::NAN });
}
