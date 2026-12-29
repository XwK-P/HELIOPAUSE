//! AUD-06, AUD-07, AUD-10: what comes out of the speakers.

use conformance_night_engine::ears::{RATE, Sound, at_a, at_b, at_c, in_the_bunker, pressure, pressure_along, speakers};
use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine::signal::{cut_off, level, strength, true_peak};
use conformance_register::{largest, report};
use helio_audio::{Listener, Range};
use helio_seen::Seen;
use helio_session::{Controls, Session, USUAL_NIGHT};

const FRAME: f32 = 1.0 / 60.0;

/// Every frame of the take, as the game hands it to its sound.
fn take() -> Vec<(Seen, Listener, f64)> {
    let mut session = Session::new(USUAL_NIGHT);
    session.play_take(false);
    let mut frames = Vec::new();
    while session.take().is_some() {
        let frame = session.update(&Controls::default(), FRAME);
        let listener = Listener { position: frame.pose.position.to_array(), right: frame.pose.right().to_array(), indoors: f32::from(u8::from(frame.slit)) };
        frames.push((frame.seen, listener, f64::from(FRAME)));
    }
    frames
}

#[test]
fn the_take_is_safe_to_hear() {
    let frames = take();
    let sounds: Vec<Vec<f64>> =
        [Range::Wide, Range::Medium, Range::Narrow].into_iter().flat_map(|range| speakers(range, frames.iter().cloned()).ears()).collect();
    let peaks: Vec<f64> = sounds.iter().map(|s| 20.0 * helio_math::log10(true_peak(s))).collect();
    println!("true peaks for each range and ear: {peaks:.2?} dB");
    report("AUD-06", "true peak of the take, highest of the three listening ranges", largest(peaks));
    // Something may also be cut off on the way, before the ear turns it up or down.
    let along = pressure_along(frames.iter().map(|(seen, listener, _)| (seen, *listener)));
    let cut: Vec<usize> = sounds.iter().chain(&along.ears()).map(|s| cut_off(s)).collect();
    println!("samples cut off for each range and ear, and before the ear: {cut:?}");
    report("AUD-06", "samples of the take whose wave is cut off", cut.iter().map(|n| *n as f64).sum());
}

/// Looks at the ear in a second.
const LOOKS: usize = 10;

/// Seconds after the cutoff command until the night is back, at each listening range: the first moment from which the ear
/// turns it down by no more than 3 dB beyond what it did before the water ran, and keeps to that for 2 s.
fn night_returns(trace: &Trace, place: Listener) -> [f64; 3] {
    let levels = |sound: Sound| {
        let both: Vec<f64> = sound.0.iter().map(|x| f64::from(*x)).collect();
        both.as_chunks::<{ 2 * RATE / LOOKS }>().0.iter().map(|look| level(strength(look))).collect::<Vec<f64>>()
    };
    let real = levels(pressure(&trace.0, place));
    [Range::Wide, Range::Medium, Range::Narrow].map(|range| {
        let out = levels(speakers(range, trace.0.iter().map(|seen| (seen.clone(), place, 1.0 / STEPS as f64))));
        // What the ear adds to the pressure outside. The night has swells of its own, and they aren't in this.
        let added: Vec<f64> = out.iter().zip(&real).map(|(out, real)| out - real).collect();
        // From 2 to 4 s, before the water runs and after the first fade.
        let rest = added[2 * LOOKS..4 * LOOKS].iter().sum::<f64>() / (2 * LOOKS) as f64;
        let after = &added[trace.cutoff() * LOOKS / STEPS..];
        // not a limit: the sheet defines the moment by these 3 dB
        let back = after.windows(2 * LOOKS).position(|looks| looks.iter().all(|added| rest - added <= 3.0));
        back.map_or(f64::NAN, |look| look as f64 / LOOKS as f64)
    })
}

#[test]
fn the_night_returns() {
    // The roar still sounds everywhere at the cutoff command, so the ear is closed then.
    let trace = &Trace::new(14, 35);
    let [a, wall, bunker, c] = std::thread::scope(|threads| {
        let places = [at_a(), at_b(), in_the_bunker(), at_c()].map(|place| threads.spawn(move || night_returns(trace, place)));
        places.map(|place| place.join().expect("no place fails"))
    });
    println!("back at the wide, default and narrow range, at A {a:.1?}, B {wall:.1?}, in the bunker {bunker:.1?}, at C {c:.1?} s");
    report("AUD-07", "time from the cutoff command until the night is back at A", a[1]);
    report("AUD-07", "time from the cutoff command until the night is back at B, outside", wall[1]);
    report("AUD-07", "time from the cutoff command until the night is back at C", c[1]);
    report("AUD-07", "time by which the night is back sooner in the bunker than outside its wall", wall[1] - bunker[1]);
    let apart = |[wide, usual, narrow]: [f64; 3]| largest([wide, narrow].map(|time| (time - usual).abs()));
    report("AUD-07", "largest difference that the listening range makes to that time at any place", largest([a, wall, bunker, c].map(apart)));
}

#[test]
fn no_music_plays() {
    // Without air the stand makes no sound, so whatever is left is music.
    let trace = Trace::new(14, 28).with(|seen| seen.air.pressure = 0.0);
    let out = speakers(Range::default(), trace.0.iter().map(|seen| (seen.clone(), at_a(), 1.0 / STEPS as f64)));
    report(
        "AUD-10",
        "loudest sample from the count to 10 s after shutdown, with no air to carry the stand's own sounds",
        largest(out.0.iter().map(|x| f64::from(x.abs()))),
    );
}
