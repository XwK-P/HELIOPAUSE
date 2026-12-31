//! CON-15: who stands outside in a vacuum hears nothing at all.

use conformance_register::{largest, report, smallest};
use conformance_stand_picture::ear::{Frame, PICTURE, Sound, normal, played, pressure, speakers};
use conformance_stand_picture::scene::{MILD, SEA_LEVEL, Source, at_a, at_b, at_c, close_by, quiet};
use helio_audio::{Listener, Range};
use helio_seen::Seen;
use helio_seen_example::Recording;

/// The loudest pressure of a source outside in a vacuum, near and far. Not a number if it can't be heard in air either.
fn in_vacuum(source: Source) -> f64 {
    let places = [close_by(), at_a(), at_b(), at_c()];
    largest(places.map(|place| {
        let hear = |air: f64, scene: &dyn Fn(Seen) -> Seen| pressure(&played(6.0, PICTURE, place, normal, |t| scene(quiet(air, MILD, t))));
        let begins = |seen| source.since(1.0, seen);
        let in_air = hear(SEA_LEVEL, &begins).parts_from(&hear(SEA_LEVEL, &|seen| seen));
        if in_air.is_nan() { f64::NAN } else { hear(0.0, &begins).loudest(0.0, 6.0) }
    }))
}

/// The loudest that a source adds at 60 m in air.
fn in_air(source: Source) -> f64 {
    let hear = |scene: &dyn Fn(Seen) -> Seen| pressure(&played(4.0, PICTURE, at_a(), normal, |t| scene(quiet(SEA_LEVEL, MILD, t))));
    let loudest = hear(&|seen| source.since(1.0, seen)).without(&hear(&|seen| seen)).loudest(0.0, 4.0);
    println!("{source:?}: {loudest:.2e} Pa");
    loudest
}

#[test]
fn everything_is_heard_in_air() {
    report(
        "CON-15",
        "loudest pressure at 60 m in air from the quietest of the twelve sources",
        smallest(Source::GOES_ON.into_iter().chain(Source::HAPPENS).map(in_air)),
    );
}

#[test]
fn what_goes_on_is_silent_in_vacuum() {
    report("CON-15", "loudest pressure outside in a vacuum from the roar", in_vacuum(Source::Roar));
    report("CON-15", "loudest pressure outside in a vacuum from the pumps", in_vacuum(Source::Pumps));
    report("CON-15", "loudest pressure outside in a vacuum from the turbine's steam", in_vacuum(Source::TurbineSteam));
    report("CON-15", "loudest pressure outside in a vacuum from the oxygen that chills the engine", in_vacuum(Source::Chill));
    report("CON-15", "loudest pressure outside in a vacuum from the igniter", in_vacuum(Source::Igniter));
    report("CON-15", "loudest pressure outside in a vacuum from the leftover flame", in_vacuum(Source::Leftover));
    report("CON-15", "loudest pressure outside in a vacuum from the water", in_vacuum(Source::Water));
    report("CON-15", "loudest pressure outside in a vacuum from the tank's vent", in_vacuum(Source::Vent));
}

#[test]
fn what_happens_is_silent_in_vacuum() {
    report("CON-15", "loudest pressure outside in a vacuum from a burst", in_vacuum(Source::Burst));
    report("CON-15", "loudest pressure outside in a vacuum from a fireball", in_vacuum(Source::Fireball));
    report("CON-15", "loudest pressure outside in a vacuum from a flame through a wall", in_vacuum(Source::BurnThrough));
    report("CON-15", "loudest pressure outside in a vacuum from something shed", in_vacuum(Source::Shed));
}

/// Everything that goes on, all at once, and everything that happens, one after the other from second 1 on.
fn everything(seen: Seen) -> Seen {
    let seen = Source::GOES_ON.into_iter().fold(seen, |seen, source| source.since(0.0, seen));
    Source::HAPPENS.into_iter().enumerate().fold(seen, |seen, (i, source)| source.since(1.0 + 0.2 * i as f64, seen))
}

fn loudest(from: f64, to: f64, scene: impl Fn(f64) -> Seen) -> f64 {
    let hear = |place: Listener| pressure(&played(to, PICTURE, place, normal, &scene));
    largest([at_a(), at_b(), at_c()].map(|place| hear(place).loudest(from, to)))
}

#[test]
fn a_vacuum_may_have_no_temperature_and_a_wind() {
    let scene = |t| {
        let mut seen = everything(quiet(0.0, 0.0, t));
        seen.air.wind = [4.0, 3.0];
        seen
    };
    report("CON-15", "loudest pressure outside in a vacuum without a temperature, with everything going on", loudest(0.0, 6.0, scene));
}

#[test]
fn nothing_is_left_once_the_air_is_gone() {
    // not a limit: the moment at which the air goes
    let scene = |t: f64| everything(quiet(if t < 2.0 { SEA_LEVEL } else { 0.0 }, MILD, t));
    // Until then even the farthest of the three hears what was on its way.
    let after = loudest(7.0, 9.0, scene);
    let before = loudest(0.0, 2.0, scene);
    // not a limit: nothing at all to hear
    report("CON-15", "loudest pressure outside from 5 s after the air has gone, with everything going on", if before == 0.0 { f64::NAN } else { after });
}

/// The loudest sample that the speakers get from one of the example recordings, if there were no air. Not a number if they
/// get nothing from it in air.
fn recorded(recording: Recording) -> f64 {
    let begins = recording.flame_ends() - 1.5;
    let hear = |air: f64| -> Sound {
        let frames: Vec<Frame> = (0..800)
            .map(|i| {
                let mut seen = recording.at(begins + f64::from(i) * PICTURE);
                seen.air.pressure *= air;
                seen.engines[0].plume.ambient_pressure *= air;
                (seen, at_a(), PICTURE)
            })
            .collect();
        speakers(Range::Wide, &frames)
    };
    // not a limit: nothing at all to hear
    if hear(1.0).loudest(0.0, 8.0) == 0.0 { f64::NAN } else { hear(0.0).loudest(0.0, 8.0) }
}

#[test]
fn the_speakers_get_nothing_from_a_vacuum() {
    report("CON-15", "loudest sample at the speakers from the first firing in a vacuum", recorded(Recording::FirstFiring));
    report("CON-15", "loudest sample at the speakers from the lost engine in a vacuum", recorded(Recording::LostEngine));
    report("CON-15", "loudest sample at the speakers from the hard start in a vacuum", recorded(Recording::HardStart));
}
