//! RUN-02: looking ahead is only a cache, so it changes nothing. Neither does the length of the calls.

use std::collections::BTreeSet;

use conformance_ground::kepler::State;
use conformance_ground::probe::{IN_LUNAR_ORBIT, ORION, Probe, Scenario, Seen};
use conformance_ground::vector::plus;
use conformance_ground::{DAY, Ticks};
use conformance_register::{largest, report};

/// How far each request goes, and how it moves the clock. A cache may change nothing, and neither may the length of the calls.
type Way = (Ticks, fn(&mut Probe, Ticks));
const PLAIN: Way = (DAY, |probe, until| probe.advance(until));
const WAYS: [Way; 5] = [
    PLAIN,
    (DAY, |probe, until| probe.advance_looking_ahead(until, DAY)),
    (DAY, |probe, until| probe.advance_looking_ahead(until, 30 * DAY)),
    (DAY / 8, |probe, until| probe.advance(until)),
    // The fastest warp in Coast. Its calls go 28 minutes.
    (DAY, |probe, until| {
        probe.advance_at_warp(until, 100_000);
    }),
];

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

/// After 1, 3, 9 and 27 days. The origin may be held from the start.
fn seen(scenario: &Scenario, origin: Option<&str>, (request, go): Way) -> Vec<Seen> {
    let mut probe = Probe::fly(scenario);
    if origin.is_some() {
        probe.hold(origin);
    }
    let mut requests = 0;
    let mut reach = |day: i64| {
        while requests != day * DAY / request {
            requests += 1;
            go(&mut probe, scenario.start + requests * request);
        }
        probe.seen()
    };
    [1, 3, 9, 27].map(&mut reach).into()
}

#[test]
fn neither_calls_nor_looking_ahead_change_a_hash() {
    let flights = flights();
    let of_flight = |scenario: &Scenario| {
        let runs = WAYS.map(|way| seen(scenario, None, way));
        let at_one_time = |n: usize| runs.iter().map(|run| &run[n]).collect::<BTreeSet<_>>().len() as f64;
        largest([0, 1, 2, 3].map(at_one_time))
    };
    let most = largest(std::thread::scope(|s| flights.each_ref().map(|f| s.spawn(move || of_flight(f))).map(|run| run.join().expect("every flight ends"))));
    // A hash that never changes would agree with itself. So would one that doesn't see a millimeter, or that holds only the start
    // and the clock: this flight goes around the Moon outside its sphere, so holding the Moon changes the craft's numbers.
    let mut nudged = flights[0].clone();
    nudged.first.r[0] += 1e-3;
    let others = [seen(&flights[0], None, PLAIN), seen(&nudged, None, PLAIN), seen(&flights[0], Some("moon"), PLAIN)].concat();
    // The first two flights start at one place, and only their speeds differ.
    let [slow, fast] = [0, 1].map(|n| Probe::fly(&flights[n]).hash());
    let sees = slow != fast && others.iter().map(|s| &s.hash).collect::<BTreeSet<_>>().len() == others.len();
    report("RUN-02", "different hashes, places or lists of events of one flight at one time", if sees { most } else { f64::NAN });
}
