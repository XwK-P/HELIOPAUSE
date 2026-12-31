//! AUD-31: a burst is one blow, as strong as the simulation says.

use conformance_register::{largest, report};
use conformance_stand_picture::ear::{Frame, PICTURE, RATE, Sound, normal, played, pressure, render};
use conformance_stand_picture::scene::{MILD, SEA_LEVEL, burst, from_place, quiet, with_event};
use helio_audio::{Listener, Synth, scene_link};
use helio_math::DVec3;
use helio_seen::VisualEvent;

const PLACE: DVec3 = DVec3::new(0.0, 7.0, 0.0);

/// What a burst adds to so many real seconds. `clock` says how fast the clock of the campaign runs at each of them.
fn added(event: &VisualEvent, listener: Listener, seconds: f64, clock: impl Fn(f64) -> f64) -> Sound {
    let with = played(seconds, PICTURE, listener, &clock, |t| with_event(quiet(SEA_LEVEL, MILD, t), event));
    let without = played(seconds, PICTURE, listener, &clock, |t| quiet(SEA_LEVEL, MILD, t));
    pressure(&with).without(&pressure(&without))
}

/// The highest pressure from this real second on, kPa.
fn highest(sound: &Sound, from: f64) -> f64 {
    let all = &sound.samples[2 * (from * f64::from(sound.rate)) as usize..];
    largest(all.iter().map(|x| f64::from(*x))) / 1_000.0
}

#[test]
fn a_burst_is_as_strong_as_the_simulation_says() {
    let blow = |energy: f64, meters: f64| highest(&added(&burst(3, 1.0, PLACE, energy), from_place(PLACE, meters), 3.0, normal), 0.0);
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m", blow(1.5e6, 60.0));
    report("AUD-31", "highest pressure of a burst of 4 MJ at 60 m", blow(4.0e6, 60.0));
    report("AUD-31", "highest pressure of a burst of 4 MJ at 150 m", blow(4.0e6, 150.0));
}

/// Seconds after the beginning of a blow from which on it would be another one. A burst's own pressure is over sooner.
const APART: f64 = 0.1;

/// How many blows there are of at least half the highest pressure. A weaker echo is none.
fn blows(sound: &Sound) -> f64 {
    let half = sound.loudest(0.0, (sound.samples.len() / 2) as f64 / f64::from(sound.rate)) / 2.0;
    let apart = 2 * (APART * f64::from(sound.rate)) as usize;
    let (mut count, mut began) = (0.0, None);
    for (i, x) in sound.samples.iter().enumerate() {
        // not a limit: what a blow is, and in silence there is none
        if half > 0.0 && f64::from(x.abs()) >= half && began.is_none_or(|began| i > began + apart) {
            (count, began) = (count + 1.0, Some(i));
        }
    }
    count
}

#[test]
fn a_burst_is_heard_once() {
    // It stands in the list from second 1 to second 11.
    report("AUD-31", "times that a burst of 1.5 MJ is heard at 60 m", blows(&added(&burst(3, 1.0, PLACE, 1.5e6), from_place(PLACE, 60.0), 13.0, normal)));
}

/// The highest pressure of a burst of 1.5 MJ at 60 m, which happens at second `at` of the campaign's clock, from this real second
/// on, kPa.
fn with_clock(at: f64, from: f64, seconds: f64, clock: impl Fn(f64) -> f64) -> f64 {
    highest(&added(&burst(3, at, PLACE, 1.5e6), from_place(PLACE, 60.0), seconds, clock), from)
}

#[test]
fn a_burst_is_as_strong_whatever_the_clock_does() {
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m at a quarter of normal speed", with_clock(1.0, 0.0, 8.0, |_| 0.25));
    // not a limit: when the clock changes its speed
    let ten = |real: f64| if real < 2.0 { 1.0 } else { 10.0 };
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m at 10 times normal speed", with_clock(7.0, 2.0, 5.0, ten));
    // not a limit: when the clock changes its speed
    let twelve = |real: f64| if (2.0..3.0).contains(&real) { 12.0 } else { 1.0 };
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m, 2 s after the clock ran at 12 times", with_clock(16.0, 3.0, 7.0, twelve));
    // The campaign goes back by 4 s, to before the burst, which then happens a second time under the same number.
    // not a limit: when it goes back
    let back = |real: f64| if (real - 5.0).abs() < PICTURE / 2.0 { -4.0 / PICTURE } else { 1.0 };
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m that happens again after a rewind", with_clock(3.0, 5.5, 9.0, back));
}

/// Pictures that the game sends while nobody takes them, 60 to a second: half a second of them, which is more than a link has to
/// hold.
const WAITING: std::ops::Range<usize> = 90..120;

#[test]
fn a_burst_is_heard_after_pictures_were_refused() {
    let hear = |events: &[VisualEvent]| {
        let scene = |t: f64| events.iter().fold(quiet(SEA_LEVEL, MILD, t), with_event);
        let mut frames = played(5.0, 1.0 / 60.0, from_place(PLACE, 60.0), normal, scene);
        // Whoever makes the sound stands still for as long as they wait, so nothing is played then.
        let waiting: Vec<Frame> = frames.drain(WAITING).collect();
        let (mut sender, mut receiver) = scene_link();
        let mut count = 0;
        let show = |synth: &mut Synth, frame: &Frame| {
            // not a limit: the first picture after the wait
            let late: &[Frame] = if count == WAITING.start { &waiting } else { &[] };
            count += 1;
            for (seen, listener, seconds) in late.iter().chain([frame]) {
                sender.send(seen, listener, *seconds);
            }
            synth.receive(&mut receiver);
        };
        render(&mut Synth::new(RATE), &frames, show, Synth::render_pressure)
    };
    // It happens near the end of the wait, and its sound is still on its way when the pictures are taken again.
    let event = burst(3, 1.95, PLACE, 1.5e6);
    report(
        "AUD-31",
        "highest pressure of a burst of 1.5 MJ at 60 m that happens while pictures are refused",
        highest(&hear(&[event]).without(&hear(&[])), 0.0),
    );
}

/// Pictures a second, the one of them that stays longer, and for how long it does, s.
const FAST: f64 = 144.0;
const SLOW: usize = 288;
const STAYS: f64 = 0.1;

/// The highest pressure of a burst of 1.5 MJ at 60 m, kPa, which happens while a picture stays longer than the ones before it.
fn in_a_slow_picture(clock: f64) -> f64 {
    let stays = |i: usize| if i == SLOW { STAYS } else { 1.0 / FAST };
    // It happens shortly before that picture ends. So its sound arrives after the next picture, whether the delay is counted in the
    // world's time or in the player's.
    let event = burst(3, clock * (SLOW as f64 / FAST + 0.95 * STAYS), PLACE, 1.5e6);
    let hear = |events: &[VisualEvent]| {
        let (mut synth, mut samples) = (Synth::new(RATE), Vec::new());
        let mut at = 0.0;
        for i in 0..3 * SLOW {
            // The game knows how long a picture stayed only when it hands over the next.
            let before = stays(i.saturating_sub(1));
            let seen = events.iter().fold(quiet(SEA_LEVEL, MILD, clock * at), with_event);
            synth.set_scene(&seen, &from_place(PLACE, 60.0), before);
            at += stays(i);
            let from = samples.len();
            // not a limit: a picture ends with the sample nearest to its time
            samples.resize(2 * (at * f64::from(RATE)).round() as usize, 0.0);
            synth.render_pressure(&mut samples[from..]);
        }
        Sound { samples, rate: RATE }
    };
    highest(&hear(&[event]).without(&hear(&[])), 0.0)
}

#[test]
fn a_burst_is_heard_in_a_picture_that_stays_longer() {
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m in a picture that stays longer", in_a_slow_picture(1.0));
    report("AUD-31", "highest pressure of a burst of 1.5 MJ at 60 m in a picture that stays longer, at 10 times normal speed", in_a_slow_picture(10.0));
}
