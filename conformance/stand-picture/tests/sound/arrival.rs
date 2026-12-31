//! CON-15: at sea level the first sample arrives at distance over sound speed.

use conformance_register::{largest, report};
use conformance_stand_picture::ear::{PICTURE, RATE, normal, played, pressure_at};
use conformance_stand_picture::scene::{MILD, SEA_LEVEL, Source, above, at_a, at_b, at_c, burst, close_by, delay, far_off, quiet, with_event};
use helio_audio::Listener;
use helio_math::DVec3;
use helio_seen::Seen;

/// When it begins or happens, s: between two pictures, as nearly everything does.
const BEGINS: f64 = 2.004;

/// How many seconds the first sample of a source is off from distance over sound speed.
fn off(source: Source, listener: Listener, temperature: f64, rate: u32, picture: f64) -> f64 {
    let delay = delay(source.place(), &listener, &quiet(SEA_LEVEL, temperature, 0.0).air);
    let hear =
        |scene: &dyn Fn(Seen) -> Seen| pressure_at(rate, &played(BEGINS + delay + 0.5, picture, listener, normal, |t| scene(quiet(SEA_LEVEL, temperature, t))));
    let first = hear(&|seen| source.since(BEGINS, seen)).parts_from(&hear(&|seen| seen));
    (first - BEGINS - delay).abs()
}

/// The largest error on a frosty, a mild and a hot day, from 30 m to 1,500 m away and from above.
fn everywhere(source: Source) -> f64 {
    let days = [253.15, MILD, 313.15];
    let places = [close_by(), above(), at_a(), at_b(), at_c(), far_off()];
    largest(days.into_iter().flat_map(|day| places.map(|place| off(source, place, day, RATE, PICTURE))))
}

#[test]
fn what_goes_on_arrives_by_its_distance() {
    report("CON-15", "largest error of the arrival of the pumps", everywhere(Source::Pumps));
    report("CON-15", "largest error of the arrival of the turbine's steam", everywhere(Source::TurbineSteam));
    report("CON-15", "largest error of the arrival of the oxygen that chills the engine", everywhere(Source::Chill));
    report("CON-15", "largest error of the arrival of the igniter", everywhere(Source::Igniter));
}

#[test]
fn what_burns_or_flows_arrives_by_its_distance() {
    report("CON-15", "largest error of the arrival of the leftover flame", everywhere(Source::Leftover));
    report("CON-15", "largest error of the arrival of the water", everywhere(Source::Water));
    report("CON-15", "largest error of the arrival of the tank's vent", everywhere(Source::Vent));
}

#[test]
fn the_roar_arrives_by_its_distance() {
    report("CON-15", "largest error of the arrival of the roar", everywhere(Source::Roar));
}

#[test]
fn what_happens_arrives_by_its_distance() {
    report("CON-15", "largest error of the arrival of a burst", everywhere(Source::Burst));
    report("CON-15", "largest error of the arrival of a fireball", everywhere(Source::Fireball));
    report("CON-15", "largest error of the arrival of a flame through a wall", everywhere(Source::BurnThrough));
    report("CON-15", "largest error of the arrival of something shed", everywhere(Source::Shed));
}

#[test]
fn a_slow_computer_and_other_speakers_delay_nothing() {
    // The first picture that shows the event comes 96 ms after it, and its sound needs at least 0.18 s.
    let slow = [at_a(), at_b(), at_c()].map(|place| off(Source::Burst, place, MILD, RATE, 0.1));
    report("CON-15", "largest error of the arrival of a burst with ten pictures a second", largest(slow));
    let other = |rate| largest([Source::Roar, Source::Pumps, Source::Burst].map(|source| off(source, at_c(), MILD, rate, PICTURE)));
    report("CON-15", "largest error of the arrival at 1,000 m with 44,100 samples a second", other(44_100));
    report("CON-15", "largest error of the arrival at 1,000 m with 96,000 samples a second", other(96_000));
}

#[test]
fn a_second_burst_arrives_by_its_own_distance() {
    let events = [burst(7, 2.004, DVec3::new(0.0, 7.0, 0.0), 1.5e6), burst(8, 2.124, DVec3::new(-60.0, 12.0, -90.0), 4.0e6)];
    let off = [at_a(), at_b(), at_c()].map(|place| {
        let hear =
            |count: usize| pressure_at(RATE, &played(6.5, PICTURE, place, normal, |t| events[..count].iter().fold(quiet(SEA_LEVEL, MILD, t), with_event)));
        let delay = delay(events[1].place, &place, &quiet(SEA_LEVEL, MILD, 0.0).air);
        (hear(2).parts_from(&hear(1)) - 2.124 - delay).abs()
    });
    report("CON-15", "largest error of the arrival of a second burst, 0.12 s after the first and somewhere else", largest(off));
}
