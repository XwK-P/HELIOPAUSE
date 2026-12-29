//! ART-08, ART-09: no flat patch of color and little white in the three judged stills (direction for the night firing,
//! section 6.3). Each is exposed as a photographer would, for the thing that section 4.8 names.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Lens, along_the_jet, jet, mean, solids, spots};
use conformance_night_engine_look::screen::{area, largest_patch, lit_steel, value, values};
use conformance_register::{largest, not_here, report, smallest};
use conformance_views::picture::Picture;
use conformance_views::studio::{Stage, camera};
use glam::DVec3;
use helio_render::{Camera, Exposure};
use helio_seen::Seen;
use helio_shape::StandLayout;
use helio_ui::camera::{CLOSE, OBSERVATION};

use crate::{check, let_the_cloud_rise, quantities, shot};

const SIZE: [u32; 2] = [640, 360];
/// Pictures of one moment. Each averages the ones before it.
const PICTURES: usize = 8;

/// The still at the exposure that gives what `read` looks at a value in the middle of this range, %. None if no exposure
/// brings it into the range, or if there is nothing to read.
fn still(stage: &mut Stage, seen: &Seen, camera: &Camera, range: [f64; 2], read: impl Fn(&Stage) -> f64) -> Option<Picture> {
    let draw = |stage: &mut Stage, stops: f32| {
        stage.renderer.exposure = Exposure::Fixed(stops.exp2());
        stage.advance(seen, 0.0);
        stage.draw(camera);
    };
    (0..PICTURES).for_each(|_| draw(stage, -8.0));
    // Halves the stops from -18 to 6 again and again, down to a tenth of one.
    let (mut stops, mut step) = (-6.0, 6.0);
    for _ in 0..7 {
        draw(stage, stops);
        // not a limit: which way to go on
        stops += if read(stage) < mean(range) { step } else { -step };
        step /= 2.0;
    }
    (0..PICTURES).for_each(|_| draw(stage, stops));
    // not a limit: outside its range the still isn't the one that is judged
    (range[0]..=range[1]).contains(&read(stage)).then(|| stage.picture())
}

/// One screen channel at 98% or more and another at 60% or less.
fn is_garish(p: &[u8; 3]) -> bool {
    // not a limit: which pixels the check counts
    p.iter().any(|c| f64::from(*c) >= 0.98 * 255.0) && p.iter().any(|c| f64::from(*c) <= 0.60 * 255.0)
}

fn is_white(p: &[u8; 3]) -> bool {
    // not a limit: which pixels the check counts
    p.iter().all(|c| f64::from(*c) >= 0.98 * 255.0)
}

#[test]
fn the_stills_burn_out_nowhere_but_at_the_core() {
    let missing = |why: &str| {
        quantities("ART-08").for_each(|row| not_here("ART-08", &row, why));
        quantities("ART-09").for_each(|row| not_here("ART-09", &row, why));
    };
    check("stills::the_stills_burn_out_nowhere_but_at_the_core", missing, |studio| {
        let trace = Trace::new(14, 14);
        let flame = trace.first_flame();
        // The lantern is seen before its sound arrives, the others at steady burn.
        let (silent, steady) = (flame + 5 * STEPS / 2, flame + 6 * STEPS);
        let mut stage = studio.night_stand(SIZE, None);
        let_the_cloud_rise(&mut stage, &trace, flame..silent);
        let lantern = still(&mut stage, &trace.0[silent], &shot(OBSERVATION), [60.0, 90.0], cloud);
        let_the_cloud_rise(&mut stage, &trace, silent..steady);
        let narrow = camera([30.0, 2.2, 51.96], [1.5, 4.4, 0.0], 10.0);
        let jet = still(&mut stage, &trace.0[steady], &narrow, [55.0, 75.0], |stage| gap(stage, &narrow));
        let (solids, wide, layout) = (solids(), shot(CLOSE), StandLayout::default());
        let fire = [layout.nozzle_exit, layout.impact].map(DVec3::from_array);
        let steel = lit_steel(&solids, &Lens::new(&wide, SIZE), fire, [3.0, 5.0]);
        let key = still(&mut stage, &trace.0[steady], &wide, [45.0, 70.0], |stage| mean(steel.iter().map(|i| value(&stage.picture().pixels[*i]))));
        // A still that couldn't be made says nothing.
        let judge = |still: &Option<Picture>, read: &dyn Fn(&Picture) -> f64| still.as_ref().map_or(f64::NAN, read);
        let garish = largest([&jet, &key, &lantern].map(|still| judge(still, &|picture| largest_patch(picture, is_garish))));
        report("ART-08", "largest saturated patch of the three stills, share of the frame", garish);
        let white = [&jet, &key, &lantern].map(|still| judge(still, &|picture| area(picture, is_white)));
        report("ART-09", "area at display white in the stills at A, share of the frame", largest([white[0], white[1]]));
        report("ART-09", "area at display white in the still at C, share of the frame", white[2]);
    });
}

/// The gas between the first two bright spots.
fn gap(stage: &Stage, camera: &Camera) -> f64 {
    let lens = Lens::new(camera, SIZE);
    let places: Vec<_> = spots(&jet(stage, &lens)).iter().map(|spot| spot.place).collect();
    let shown = along_the_jet(&values(&stage.picture()), &lens);
    // Without two spots there is no gap to expose for.
    if let [first, second, ..] = places[..] { smallest(shown[first..second].iter().copied()) } else { f64::NAN }
}

/// The cloud 10 m from the fire, downwind.
fn cloud(stage: &Stage) -> f64 {
    let lens = Lens::new(&shot(OBSERVATION), SIZE);
    let picture = stage.picture();
    let places = (0..16).map(|i| DVec3::new(8.5 + f64::from(i % 4), 2.0 + f64::from(i / 4), 0.0));
    mean(places.map(|place| value(&picture.pixels[lens.number(lens.pixel(place).expect("the cloud is in the picture"))])))
}
