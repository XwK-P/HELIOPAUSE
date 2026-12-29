//! AUD-01, AUD-05, AUD-08: every sound is late by its distance and never bent in pitch.

use conformance_night_engine::ears::{RATE, Sound, at_a, at_b, at_c, pressure, pressure_along};
use conformance_night_engine::firing::{BEFORE, STEPS, Trace};
use conformance_night_engine::signal::{SHORT, changes, pitch, strength, third_octaves};
use conformance_register::{largest, report};
use helio_audio::Listener;
use helio_seen::Seen;
use helio_shape::StandLayout;
use helio_ui::take::Take;

/// Seconds from this step until the two sounds first differ.
fn parted(a: &Sound, b: &Sound, step: usize) -> f64 {
    let sample = a.0.iter().zip(&b.0).position(|(a, b)| a != b);
    sample.map_or(f64::NAN, |i| (i / 2) as f64 / RATE as f64 - step as f64 / STEPS as f64)
}

#[test]
fn the_first_sound_arrives_late_by_its_distance() {
    let trace = Trace::new(8, 6);
    let flame = trace.first_flame();
    // An engine that stops changing just before its first flame differs in nothing but what is measured.
    let still = trace.frozen(flame);
    let late = |place: Listener| parted(&pressure(&trace.0, place), &pressure(&still.0, place), flame);
    report("AUD-01", "first sound at A after the first flame", late(at_a()));
    report("AUD-01", "first sound at B after the first flame", late(at_b()));
    report("AUD-01", "first sound at C after the first flame", late(at_c()));
}

/// Seconds before and after a sudden start or stop.
const AROUND: usize = 4;
/// Samples between two looks at the strength of the roar, 2.7 ms.
const LOOK: usize = 128;

/// Seconds after a sudden start or stop of the engine at which its roar starts or stops at both ears of a listener.
///
/// An engine that runs all the time makes the same noise, so the share of its strength shows the moment sharply. Taken is
/// the strength of the changes from sample to sample, which leaves out the push that the air gets from a sudden start.
fn roar_is_late(running: &Seen, place: Listener, starts: bool) -> f64 {
    let mut out = running.clone();
    out.engines[0].plume.thrust = 0.0;
    out.engines[0].plume.mass_flow = 0.0;
    let whole = vec![running; 2 * AROUND * STEPS];
    // not a limit: the moment of the change
    let cut = (0..whole.len()).map(|i| if (i < AROUND * STEPS) == starts { &out } else { running });
    let heard = |sound: Sound| sound.ears().map(|ear| changes(&ear).as_chunks::<LOOK>().0.iter().map(|look| strength(look)).collect::<Vec<f64>>());
    let ([l, r], [whole_l, whole_r]) = (heard(pressure(cut, place)), heard(pressure(whole, place)));
    let from = AROUND * RATE / LOOK;
    // not a limit: at half its strength the roar counts as begun or ended
    let has_changed = |part: f64, whole: f64| (part > 0.5 * whole) == starts;
    let look = (from..l.len()).find(|i| has_changed(l[*i], whole_l[*i]) && has_changed(r[*i], whole_r[*i]));
    look.map_or(f64::NAN, |i| (i as f64 + 0.5) * LOOK as f64 / RATE as f64 - AROUND as f64)
}

#[test]
fn the_roar_arrives_and_falls_late_by_its_distance() {
    let trace = Trace::new(8, 5);
    let running = &trace.0[(BEFORE + 4) * STEPS];
    report("AUD-01", "start of the roar at A when the engine starts all at once", roar_is_late(running, at_a(), true));
    report("AUD-01", "start of the roar at B when the engine starts all at once", roar_is_late(running, at_b(), true));
    report("AUD-01", "start of the roar at C when the engine starts all at once", roar_is_late(running, at_c(), true));
    report("AUD-01", "start of the roar's fall at A after the cutoff command", roar_is_late(running, at_a(), false));
    report("AUD-01", "start of the roar's fall at B after the cutoff command", roar_is_late(running, at_b(), false));
    report("AUD-01", "start of the roar's fall at C after the cutoff command", roar_is_late(running, at_c(), false));
}

#[test]
fn nothing_is_heard_at_c_before_the_roar_arrives() {
    let trace = Trace::new(8, 6);
    let night = trace.with(|seen| seen.engines[0] = Default::default());
    // 2.9 s after the first flame, and as many half pieces of a spectrum before it as reach back to the first flame.
    let end = (trace.first_flame() as f64 / STEPS as f64 + 2.9) * RATE as f64;
    let span = end as usize - 34 * SHORT / 2..end as usize;
    let bands = |trace: &Trace| pressure(&trace.0, at_c()).ears().map(|ear| third_octaves::<SHORT>(&ear[span.clone()]));
    // not a limit: puts the two ears in one row
    let rises = bands(&trace).into_iter().flatten().zip(bands(&night).into_iter().flatten()).map(|(fired, night)| fired - night);
    report("AUD-08", "largest rise of a third octave over the night at C in the 2.9 s after the first flame", largest(rises));
}

/// The pump's speed over its rated 166.7 turns a second at which its seven blades give 1 kHz.
const TURNING: f64 = 1_000.0 / (7.0 * 166.7);
/// Clip time at which the tone below begins and ends, s. The take moves from C to A between 8 and 11 s.
const TONE_ON: usize = 2;
const TONE_OFF: usize = 14;

#[test]
fn a_moving_camera_bends_no_pitch() {
    let night = Trace::new(8, 6).with(|seen| {
        seen.engines[0] = Default::default();
        seen.stand.deluge_flow = 0.0;
        seen.stand.tank_vent = 0.0;
    });
    // The pump at rest beside the engine is the source, and nothing else sounds but the wind.
    let scene = |from: usize, to: usize| {
        let mut scenes = vec![night.0[0].clone(); (TONE_OFF + 2) * STEPS];
        scenes[from * STEPS..to * STEPS].iter_mut().for_each(|seen| seen.engines[0].shaft_speed = TURNING);
        scenes
    };
    let flight = |i: usize| {
        let pose = Take { time: i as f32 / STEPS as f32, ..Take::new(false, false) }.pose();
        Listener { position: pose.position.to_array(), right: pose.right().to_array(), indoors: 0.0 }
    };
    let heard = |scenes: &[_]| pressure_along(scenes.iter().enumerate().map(|(i, seen)| (seen, flight(i))));
    let (whole, never, on) = (heard(&scene(TONE_ON, TONE_OFF)), heard(&scene(0, 0)), heard(&scene(TONE_ON, TONE_OFF + 2)));

    let source = StandLayout::default().nozzle_exit;
    let late = |place: Listener| {
        let away = place.position.iter().zip(source).map(|(a, b)| (a - b).powi(2)).sum::<f64>();
        helio_math::sqrt(away) / night.0[0].air.sound_speed()
    };
    let at = |step: usize| step * STEPS;
    report("AUD-05", "error of the delay at C, before the move", (parted(&whole, &never, at(TONE_ON)) - late(flight(at(TONE_ON)))).abs());
    report("AUD-05", "error of the delay at A, after the move", (parted(&whole, &on, at(TONE_OFF)) - late(flight(at(TONE_OFF)))).abs());

    let bends = whole.ears().map(|tone| {
        let rest = pitch(&tone[6 * RATE..]);
        println!("the tone at rest: {rest:.1} Hz");
        largest((8 * RATE..11 * RATE).step_by(SHORT / 4).map(|i| 100.0 * (pitch(&tone[i..]) / rest - 1.0).abs()))
    });
    report("AUD-05", "largest change of the pitch during the move", largest(bends));
}
