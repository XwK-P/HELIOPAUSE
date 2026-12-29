//! ART-04, ART-05: the bright spots of the free jet, and how still they stand.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Lens, jet, mean, spots};
use conformance_register::{largest, not_here, report};
use conformance_views::studio::camera;
use helio_render::{Camera, Exposure};

use crate::{check, let_the_cloud_rise, quantities};

/// Nothing but the free jet and the plate below it, from A. A pixel is 3 cm wide there.
const SIZE: [u32; 2] = [320, 180];
fn view() -> Camera {
    camera([30.0, 2.2, 51.96], [0.0, 4.3, 0.0], 5.0)
}
/// Pictures a second, and how many are looked at.
const RATE: usize = 60;
const PICTURES: usize = 60;
/// Centimeters above the plate at which the strike's light begins to mix in.
const STRIKE: usize = 30;

#[test]
fn the_jet_has_four_bright_spots_that_stand_still() {
    let missing = |why: &str| {
        quantities("ART-04").for_each(|row| not_here("ART-04", &row, why));
        quantities("ART-05").for_each(|row| not_here("ART-05", &row, why));
    };
    check("jet::the_jet_has_four_bright_spots_that_stand_still", missing, |studio| {
        let trace = Trace::new(14, 14);
        let steady = trace.first_flame() + 4 * STEPS;
        let mut stage = studio.night_stand(SIZE, None);
        let_the_cloud_rise(&mut stage, &trace, trace.first_flame()..steady);
        stage.renderer.exposure = Exposure::Fixed(0.0006);
        let lens = Lens::new(&view(), SIZE);
        // The first pictures still average into one another.
        let mut look = |i: usize| {
            stage.advance(&trace.0[steady + i * STEPS / RATE], 1.0 / RATE as f64);
            stage.draw(&view());
            jet(&stage, &lens)
        };
        let pictures: Vec<_> = (0..12 + PICTURES).map(&mut look).skip(12).collect();
        let whole: Vec<_> = (0..pictures[0].len()).map(|i| mean(pictures.iter().map(|jet| jet[i]))).collect();
        let four = first_four(&whole);
        let dimmer = largest((1..4).map(|i| four[i][1] / four[i - 1][1]));
        let light: Vec<_> = pictures.iter().map(|jet| mean(jet[..jet.len() - STRIKE].iter().copied())).collect();
        let usual = mean(light.iter().copied());
        let rms = helio_math::sqrt(mean(light.iter().map(|l| (l / usual - 1.0) * (l / usual - 1.0))));
        let moved = |i: usize| {
            let places: Vec<_> = pictures.iter().map(|jet| first_four(jet)[i][0]).collect();
            let usual = mean(places.iter().copied());
            largest(places.iter().map(|place| (place - usual).abs()))
        };
        report("ART-04", "first bright spot below the nozzle", four[0][0]);
        report("ART-04", "second bright spot below the nozzle", four[1][0]);
        report("ART-04", "third bright spot below the nozzle", four[2][0]);
        report("ART-04", "fourth bright spot below the nozzle", four[3][0]);
        report("ART-04", "largest brightness of a spot over the one before it", dimmer);
        report("ART-05", "brightness of the free jet from frame to frame, RMS", 100.0 * rms);
        report("ART-05", "farthest that a spot moves from its mean place", largest((0..4).map(moved)));
    });
}

/// Where the spots are from the top, m, and how bright. One that isn't there has no place.
fn first_four(jet: &[f64]) -> [[f64; 2]; 4] {
    let found = spots(jet);
    std::array::from_fn(|i| found.get(i).map_or([f64::NAN; 2], |spot| [spot.below, spot.brightness]))
}
