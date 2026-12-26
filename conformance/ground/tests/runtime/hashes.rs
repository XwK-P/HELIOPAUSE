//! RUN-02: looking ahead is only a cache, so it changes nothing.

use std::collections::BTreeSet;

use conformance_ground::kepler::State;
use conformance_ground::probe::{IN_LUNAR_ORBIT, ORION, Probe, Scenario, Seen};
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

/// After 1, 3, 9 and 27 days, reached in calls of a day. The origin may be held from the start.
fn seen(scenario: &Scenario, origin: Option<&str>, look_ahead: Ticks) -> Vec<Seen> {
    let mut probe = Probe::fly(scenario);
    if origin.is_some() {
        probe.hold(origin);
    }
    let mut day = 0;
    let mut reach = |last: i64| {
        while day != last {
            day += 1;
            probe.advance_looking_ahead(scenario.start + day * DAY, look_ahead);
        }
        probe.seen()
    };
    [1, 3, 9, 27].map(&mut reach).into()
}

#[test]
fn looking_ahead_changes_no_hash() {
    let flights = flights();
    let of_flight = |scenario: &Scenario| {
        let runs = LOOKS.map(|look| seen(scenario, None, look));
        let at_one_time = |n: usize| runs.iter().map(|run| &run[n]).collect::<BTreeSet<_>>().len() as f64;
        largest([0, 1, 2, 3].map(at_one_time))
    };
    let most = largest(std::thread::scope(|s| flights.each_ref().map(|f| s.spawn(move || of_flight(f))).map(|run| run.join().expect("every flight ends"))));
    // A hash that never changes would agree with itself. So would one that doesn't see a millimeter, or that holds only the start
    // and the clock: this flight goes around the Moon outside its sphere, so holding the Moon changes the craft's numbers.
    let mut nudged = flights[0].clone();
    nudged.first.r[0] += 1e-3;
    let others = [seen(&flights[0], None, 0), seen(&nudged, None, 0), seen(&flights[0], Some("moon"), 0)].concat();
    let sees = others.iter().map(|s| &s.hash).collect::<BTreeSet<_>>().len() == others.len();
    report("RUN-02", "different hashes, places or lists of events of one flight at one time", if sees { most } else { f64::NAN });
}
