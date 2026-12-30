//! AUD-31: a burst is one blow, as strong as the simulation says.

use conformance_register::{largest, report};
use conformance_stand_picture::ear::{PICTURE, normal, played, pressure};
use conformance_stand_picture::scene::{MILD, SEA_LEVEL, burst, from_place, quiet, with_event};
use helio_math::DVec3;
use helio_seen::Seen;

const PLACE: DVec3 = DVec3::new(0.0, 7.0, 0.0);

/// The highest pressure of a burst of so many joules, so many meters from it, kPa.
fn blow(energy: f64, meters: f64) -> f64 {
    let event = burst(3, 1.0, PLACE, energy);
    let hear = |scene: &dyn Fn(Seen) -> Seen| {
        pressure(&played(3.0, PICTURE, from_place(PLACE, meters), normal, |t| scene(quiet(SEA_LEVEL, MILD, t))))
    };
    let blow = hear(&|seen| with_event(seen, &event)).without(&hear(&|seen| seen));
    largest(blow.samples.iter().map(|x| f64::from(*x))) / 1_000.0
}

#[test]
fn a_burst_is_as_strong_as_the_simulation_says() {
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m", blow(1.5e6, 60.0));
    report("AUD-31", "highest pressure of a burst of 4 MJ at 60 m", blow(4.0e6, 60.0));
    report("AUD-31", "highest pressure of a burst of 4 MJ at 150 m", blow(4.0e6, 150.0));
}

#[test]
fn a_burst_is_heard_once() {
    let event = burst(3, 1.0, PLACE, 1.5e6);
    let hear = |shown: f64| {
        let scene = |t: f64| {
            let seen = quiet(SEA_LEVEL, MILD, t);
            // not a limit: the last picture that has the event
            if t < 1.0 + shown { with_event(seen, &event) } else { seen }
        };
        pressure(&played(13.0, PICTURE, from_place(PLACE, 60.0), normal, scene))
    };
    let (once, never) = (hear(0.5 * PICTURE), hear(-1.0));
    let differ = if once.parts_from(&never).is_nan() { f64::NAN } else { hear(12.0).differ(&once) };
    report("AUD-31", "samples that differ if a burst stands in the list for ten seconds and not in one picture alone", differ);
}
