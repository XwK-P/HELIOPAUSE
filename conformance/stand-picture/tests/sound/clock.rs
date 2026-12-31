//! AUD-27: a clock that runs fast or slow changes no pitch, above ten times only the ambience is left, and while it stands still
//! nothing.

use conformance_register::{largest, report, smallest};
use conformance_stand_picture::ear::{PICTURE, Sound, normal, played, pressure};
use conformance_stand_picture::pitch::{higher, tone};
use conformance_stand_picture::scene::{MILD, SEA_LEVEL, Source, at_a, quiet, windy};
use helio_seen::Seen;

/// Real seconds that a sound without a tone has to be heard for, so that chance moves its pitch by a few tenths of a percent.
const LONG: f64 = 200.0;
/// From here on the sound has begun and the first fade is over, s.
const GOING: f64 = 5.0;

/// The largest change of the pitch of a source without a tone in percent, at a quarter of normal speed and at 2, 5 and 10
/// times.
fn bent(source: Source) -> f64 {
    changed(source, LONG, higher)
}

/// `higher` says by how many percent the first of two sounds of so many seconds is higher than the second.
fn changed(source: Source, seconds: f64, higher: impl Fn(&[f64], &[f64]) -> f64) -> f64 {
    let hear = |clock: f64| {
        let frames = played(GOING + seconds, PICTURE, at_a(), |_| clock, |t| source.since(0.0, quiet(SEA_LEVEL, MILD, t)));
        let sound = pressure(&frames);
        Sound { samples: sound.between(GOING, GOING + seconds).to_vec(), ..sound }.left()
    };
    let as_usual = hear(1.0);
    let bends = [0.25, 2.0, 5.0, 10.0].map(|clock| higher(&hear(clock), &as_usual).abs());
    println!("{source:?} at a quarter, 2, 5 and 10 times: {bends:.3?} %");
    largest(bends)
}

#[test]
fn the_roar_keeps_its_pitch() {
    report("AUD-27", "largest change of the roar's pitch from a quarter to 10 times normal speed", bent(Source::Roar));
}

#[test]
fn the_machinery_keeps_its_pitch() {
    report(
        "AUD-27",
        "largest change of the pumps' pitch from a quarter to 10 times normal speed",
        changed(Source::Pumps, 20.0, |a, b| 100.0 * (tone(a) / tone(b) - 1.0)),
    );
    report("AUD-27", "largest change of the pitch of the turbine's steam from a quarter to 10 times normal speed", bent(Source::TurbineSteam));
    report("AUD-27", "largest change of the pitch of the oxygen that chills the engine from a quarter to 10 times normal speed", bent(Source::Chill));
}

#[test]
fn small_flames_keep_their_pitch() {
    report("AUD-27", "largest change of the igniter's pitch from a quarter to 10 times normal speed", bent(Source::Igniter));
    report("AUD-27", "largest change of the pitch of the leftover flame from a quarter to 10 times normal speed", bent(Source::Leftover));
}

#[test]
fn the_stand_keeps_its_pitch() {
    report("AUD-27", "largest change of the water's pitch from a quarter to 10 times normal speed", bent(Source::Water));
    report("AUD-27", "largest change of the pitch of the tank's vent from a quarter to 10 times normal speed", bent(Source::Vent));
}

/// The real second at which the clock is turned up, and the one at which the scene ends.
const FASTER: f64 = 3.0;
const END: f64 = 9.0;

/// The loudest that a source adds to a light wind at 60 m, from real second `listened` on, once the clock has been turned up
/// from normal to each of these speeds. `begins` is by the campaign's clock. Not a number if the source isn't heard at normal
/// speed.
fn left_over(source: Source, clocks: &[f64], begins: fn(f64) -> f64, listened: f64) -> f64 {
    let usual = |scene: &dyn Fn(f64) -> Seen| pressure(&played(2.0, PICTURE, at_a(), normal, scene));
    let heard = usual(&|t| source.since(0.5, windy(t))).parts_from(&usual(&windy));
    largest(clocks.iter().map(|fast| {
        let with = pressure(&played(END, PICTURE, at_a(), turned_up(*fast), |t| source.since(begins(*fast), windy(t))));
        let without = pressure(&played(END, PICTURE, at_a(), turned_up(*fast), windy));
        if heard.is_nan() { f64::NAN } else { with.without(&without).loudest(listened, END) }
    }))
}

/// Normal speed, and this one from `FASTER` on.
fn turned_up(fast: f64) -> impl Fn(f64) -> f64 {
    move |real| if real < FASTER { 1.0 } else { fast } // not a limit: the moment at which the clock is turned up
}

#[test]
fn above_ten_times_the_wind_goes_on() {
    let wind = [12.0, 100.0, 100_000.0].map(|fast| pressure(&played(END, PICTURE, at_a(), turned_up(fast), windy)).loudest(FASTER + 4.0, END));
    report("AUD-27", "loudest of a light wind above 10 times normal speed", smallest(wind));
}

/// What goes on has gone on from the start, and gets four seconds to fade out.
fn goes_on(source: Source) -> f64 {
    left_over(source, &[12.0, 100.0, 100_000.0], |_| 0.0, FASTER + 4.0)
}

/// What happens does so one real second after the clock was turned up. At higher speeds it can fall between two pictures.
fn happens(source: Source) -> f64 {
    left_over(source, &[12.0, 100.0], |fast| FASTER + fast, FASTER + 1.0)
}

#[test]
fn above_ten_times_the_engine_is_not_heard() {
    report("AUD-27", "loudest that is left of the roar above 10 times normal speed", goes_on(Source::Roar));
    report("AUD-27", "loudest that is left of the pumps above 10 times normal speed", goes_on(Source::Pumps));
    report("AUD-27", "loudest that is left of the turbine's steam above 10 times normal speed", goes_on(Source::TurbineSteam));
    report("AUD-27", "loudest that is left of the oxygen that chills the engine above 10 times normal speed", goes_on(Source::Chill));
    report("AUD-27", "loudest that is left of the igniter above 10 times normal speed", goes_on(Source::Igniter));
    report("AUD-27", "loudest that is left of the leftover flame above 10 times normal speed", goes_on(Source::Leftover));
}

#[test]
fn above_ten_times_the_stand_is_not_heard() {
    report("AUD-27", "loudest that is left of the water above 10 times normal speed", goes_on(Source::Water));
    report("AUD-27", "loudest that is left of the tank's vent above 10 times normal speed", goes_on(Source::Vent));
}

#[test]
fn above_ten_times_nothing_that_happens_is_heard() {
    report("AUD-27", "loudest that is heard of a burst above 10 times normal speed", happens(Source::Burst));
    report("AUD-27", "loudest that is heard of a fireball above 10 times normal speed", happens(Source::Fireball));
    report("AUD-27", "loudest that is heard of a flame through a wall above 10 times normal speed", happens(Source::BurnThrough));
    report("AUD-27", "loudest that is heard of something shed above 10 times normal speed", happens(Source::Shed));
}

/// Normal speed again after one second at this speed.
fn for_a_second(other: f64) -> impl Fn(f64) -> f64 {
    move |real| if (FASTER..FASTER + 1.0).contains(&real) { other } else { 1.0 } // not a limit: that second
}

#[test]
fn what_happened_under_a_fast_clock_is_not_made_up_for() {
    // Half of the fast second is over when it happens, and its ten seconds in the list last until real second 8.
    let hear = |scene: &dyn Fn(f64) -> Seen| pressure(&played(END, PICTURE, at_a(), for_a_second(12.0), scene));
    let added = hear(&|t| Source::Burst.since(FASTER + 6.0, windy(t))).without(&hear(&windy));
    let usual = |scene: &dyn Fn(f64) -> Seen| pressure(&played(2.0, PICTURE, at_a(), normal, scene));
    let heard = usual(&|t| Source::Burst.since(0.5, windy(t))).parts_from(&usual(&windy));
    report(
        "AUD-27",
        "loudest that is heard of a burst under a clock that is fast for one second, then or later",
        if heard.is_nan() { f64::NAN } else { added.loudest(FASTER, END) },
    );
}

#[test]
fn the_roar_comes_back_with_its_pitch() {
    let hear = |clock: &dyn Fn(f64) -> f64| {
        let frames = played(END + LONG, PICTURE, at_a(), clock, |t| Source::Roar.since(0.0, quiet(SEA_LEVEL, MILD, t)));
        let sound = pressure(&frames);
        Sound { samples: sound.between(END, END + LONG).to_vec(), ..sound }.left()
    };
    let as_usual = hear(&normal);
    let bent = [12.0, 0.0].map(|other| higher(&hear(&for_a_second(other)), &as_usual).abs());
    println!("after 12 times and after a pause: {bent:.3?} %");
    report("AUD-27", "largest change of the roar's pitch after a second at 12 times normal speed, and after a pause", largest(bent));
}

#[test]
fn a_pause_is_silent() {
    let everything = |t: f64| Source::GOES_ON.into_iter().fold(windy(t), |seen, source| source.since(0.0, seen));
    let sound = pressure(&played(END, PICTURE, at_a(), turned_up(0.0), everything));
    // not a limit: nothing at all to hear
    let left = if sound.loudest(0.0, FASTER) == 0.0 { f64::NAN } else { sound.loudest(FASTER + 2.0, END) };
    report("AUD-27", "loudest that is left of everything 2 s after the clock was stopped", left);
}
