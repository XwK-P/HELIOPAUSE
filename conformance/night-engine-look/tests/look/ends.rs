//! ART-16: one frame of the take at A shows both the brightest gas and the steel beside it.

use conformance_night_engine::firing::{BEFORE, STEPS, Trace};
use conformance_night_engine_look::look::{Lens, along_the_jet, jet, solids, spots};
use conformance_night_engine_look::screen::{lit_steel, value, values};
use conformance_register::{largest, not_here, report, smallest};
use glam::DVec3;
use helio_render::Exposure;
use helio_shape::StandLayout;
use helio_ui::take::Take;

use crate::{check, let_the_cloud_rise, quantities, through};

const SIZE: [u32; 2] = [640, 360];
/// Pictures of one moment. Each averages the ones before it.
const PICTURES: usize = 8;
/// Clip time of the frame, s. The camera has reached A, and the cutoff command is 3 s away.
const TIME: f32 = 14.0;
/// Clip time of the ignition command, s.
const COMMAND: f32 = 3.0;

#[test]
fn the_eye_sees_the_gas_and_the_steel_at_once() {
    let missing = |why: &str| quantities("ART-16").for_each(|row| not_here("ART-16", &row, why));
    check("ends::the_eye_sees_the_gas_and_the_steel_at_once", missing, |studio| {
        let trace = Trace::new(14, 14);
        let moment = BEFORE * STEPS + ((TIME - COMMAND) * STEPS as f32) as usize;
        let camera = through(&Take { stay: false, still: false, time: TIME }.pose());
        let mut stage = studio.night_stand(SIZE, None);
        let_the_cloud_rise(&mut stage, &trace, trace.first_flame()..moment);
        stage.renderer.exposure = Exposure::Settled(0.0);
        for _ in 0..PICTURES {
            stage.advance(&trace.0[moment], 0.0);
            stage.draw(&camera);
        }
        let (picture, lens, layout) = (stage.picture(), Lens::new(&camera, SIZE), StandLayout::default());
        // The spots are found in the light itself. The picture says how they look.
        let (places, shown) = (spots(&jet(&stage, &lens)), along_the_jet(&values(&picture), &lens));
        // From each spot down to the next one, or to where the jet strikes.
        let ends = places.iter().skip(1).map(|spot| spot.place).chain([shown.len()]);
        let gaps: Vec<_> = places.iter().zip(ends).map(|(spot, end)| smallest(shown[spot.place..end].iter().copied())).collect();
        let fire = [layout.nozzle_exit, layout.impact].map(DVec3::from_array);
        let steel = lit_steel(&solids(), &lens, fire, [0.0, 5.0]);
        // A jet without three spots shows none of this.
        let first = |i: usize| (gaps.get(i).copied().unwrap_or(f64::NAN), places.get(i).map_or(f64::NAN, |spot| shown[spot.place]));
        report("ART-16", "brightest gas between two spots, share of display white", largest((0..3).map(|i| first(i).0)));
        let rises = (0..3).map(|i| first(i).1 - first(i).0);
        report("ART-16", "least that one of the first three spots is brighter than the gap after it", smallest(rises));
        let steel = smallest(steel.iter().map(|i| value(&picture.pixels[*i])));
        report("ART-16", "darkest steel that faces the fire within 5 m, share of display white", steel);
    });
}
