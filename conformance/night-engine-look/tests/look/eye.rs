//! ART-06, ART-07: how fast the eye follows a fire that is switched on and off at once.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_register::{largest, not_here, report, smallest};
use conformance_views::studio::Stage;
use helio_render::Exposure;
use helio_seen::{EngineFx, Seen};
use helio_ui::camera::CLOSE;

use crate::{check, let_the_cloud_rise, quantities, shot};

/// Pictures a second.
const RATE: usize = 25;

/// The eye's exposure in stops after each picture of these moments.
fn follow<'a>(stage: &mut Stage, moments: impl IntoIterator<Item = &'a Seen>) -> Vec<f64> {
    let mut look = |seen: &Seen| {
        stage.advance(seen, 1.0 / RATE as f64);
        stage.draw(&shot(CLOSE));
        f64::from(stage.renderer.exposure_now().log2())
    };
    moments.into_iter().map(&mut look).collect()
}

/// The exposure in stops of an eye that has had all the time it needs for this moment. The stage's own eye waits.
fn settle(stage: &mut Stage, seen: &Seen) -> f64 {
    stage.renderer.exposure = Exposure::Settled(0.0);
    for _ in 0..6 {
        stage.advance(seen, 0.0);
        stage.draw(&shot(CLOSE));
    }
    let stops = f64::from(stage.renderer.exposure_now().log2());
    stage.renderer.exposure = Exposure::Eye(0.0);
    stops
}

/// Pictures over which the speed of the eye is measured.
const SPEED: usize = 10;

#[test]
fn the_eye_closes_fast_and_opens_slowly() {
    let missing = |why: &str| {
        quantities("ART-06").for_each(|row| not_here("ART-06", &row, why));
        quantities("ART-07").for_each(|row| not_here("ART-07", &row, why));
    };
    check("eye::the_eye_closes_fast_and_opens_slowly", missing, |studio| {
        let trace = Trace::new(14, 16);
        let steady = trace.first_flame() + 5 * STEPS;
        // Nothing burns, not even leftovers, and the lamps stay on.
        let out = trace.with(|seen| seen.engines[0] = EngineFx::default());
        let mut stage = studio.night_stand([160, 90], None);
        let_the_cloud_rise(&mut stage, &trace, trace.first_flame()..steady);
        settle(&mut stage, &out.0[steady]);
        follow(&mut stage, [&out.0[steady]]);

        let moments = |trace: &Trace, from: usize, count: usize| (1..=count).map(|i| trace.0[from + i * STEPS / RATE].clone()).collect::<Vec<_>>();
        let closing = follow(&mut stage, &moments(&trace, steady, 3 * RATE));
        let off = steady + 3 * STEPS;
        let settled = settle(&mut stage, &trace.0[off]);
        // not a limit: half a stop is what the check asks the time for
        let is_there = |stops: &f64| (stops - settled).abs() <= 0.5;
        // not a limit: an eye that is there from the start was never outside
        let outside = closing.iter().rposition(|stops| !is_there(stops)).map_or(0, |i| i + 1);

        let opening = follow(&mut stage, &moments(&out, off, 4 * RATE));
        // not a limit: three stops is what the check asks the time for
        let regained = opening.iter().position(|stops| stops - settled >= 3.0);
        // From the picture after that one on.
        let later = regained.and_then(|i| opening.get(i + 1..)).unwrap_or_default(); // not a limit: no pictures give no number
        let fastest = largest(later.windows(SPEED + 1).map(|part| (part[SPEED] - part[0]) * (3 * RATE) as f64 / SPEED as f64));
        report("ART-06", "time until the eye stays within half a stop of settled", (outside + 1) as f64 / RATE as f64);
        report("ART-06", "how far the eye closes beyond settled", settled - smallest(closing.iter().copied()));
        report("ART-07", "time in which the eye regains three stops", regained.map_or(f64::NAN, |i| (i + 1) as f64 / RATE as f64));
        report("ART-07", "fastest that the eye regains more after that", fastest);
    });
}
