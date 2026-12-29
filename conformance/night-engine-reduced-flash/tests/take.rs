//! ART-10 with reduced flash: the whole take is safe to watch, and the start and the flare are held back.

use std::thread;

use conformance_night_engine_look::check;
use conformance_night_engine_look::look::mean;
use conformance_night_engine_look::screen::values;
use conformance_night_engine_look::take::{Seeing, Shown, Swell, film, in_order};
use conformance_register::{largest, not_here, report};

fn missing(why: &str) {
    not_here("ART-10", "how much brighter than settled a picture of the ignition gets with reduced flash", why);
    not_here("ART-10", "how much brighter than settled a picture of the flare gets with reduced flash", why);
    not_here("ART-10", "most flashes in any second with reduced flash", why);
    not_here("ART-10", "most swings by over 5% of display white in any second with reduced flash", why);
}

#[test]
fn the_take_is_safe_to_watch_with_reduced_flash() {
    check("the_take_is_safe_to_watch_with_reduced_flash", missing, |_| {
        let [reduced, settled] = thread::scope(|all| {
            let films = [Seeing::Reduced, Seeing::Settled].map(|seeing| all.spawn(move || film(seeing)));
            films.map(|film| film.join().expect("the take can be filmed"))
        });
        // Each picture beside those that a settled eye sees in the tenth of a second from then on. They differ a little from
        // one to the next, because the cloud moves.
        let brightness = |shown: &Shown| mean(values(&shown.picture));
        let settled: Vec<_> = settled.iter().map(|shown| (shown.time, brightness(shown))).collect();
        let over = |shown: &Shown| {
            // not a limit: the settled pictures that follow
            let follows = settled.iter().filter(|(time, _)| (shown.time..shown.time + 0.1).contains(time));
            brightness(shown) - largest(follows.map(|(_, brightness)| *brightness))
        };
        // not a limit: the pictures of this part of the take
        let excess = |swell: Swell| largest(reduced.iter().filter(|shown| shown.swell == Some(swell)).map(over));
        report("ART-10", "how much brighter than settled a picture of the ignition gets with reduced flash", excess(Swell::Ignition));
        report("ART-10", "how much brighter than settled a picture of the flare gets with reduced flash", excess(Swell::Flare));
        let reduced = in_order(reduced);
        report("ART-10", "most flashes in any second with reduced flash", reduced.flashes());
        let swings = reduced.swings_of_areas(5.0);
        report("ART-10", "most swings by over 5% of display white in any second with reduced flash", swings);
    });
}
