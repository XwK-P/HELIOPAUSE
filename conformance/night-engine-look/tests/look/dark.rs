//! ART-01, ART-03, ART-13: without light there is none, and each fire goes out with its own flow.

use std::ops::Range;

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Card, light_on_card, luminance};
use conformance_night_engine_look::screen::value;
use conformance_register::{largest, not_here, report, smallest};
use conformance_views::studio::{Stage, camera};
use glam::DVec3;
use helio_render::{Camera, Exposure};
use helio_seen::{EngineFx, Seen};
use helio_shape::{Mesh, StandLayout};
use helio_ui::camera::{CLOSE, SHOTS};

use crate::{check, let_the_cloud_rise, quantities, shot};

/// Seconds from the first flame until the engine burns steadily and its cloud stands.
const STANDING: usize = 6;

/// What there is to see when nothing at the site gives light.
fn lights_out(seen: &Seen) -> Seen {
    let mut seen = seen.clone();
    seen.engines[0] = EngineFx::default();
    seen.stand.floodlights = 0.0;
    seen
}

/// Pictures until the renderer has forgotten the light of the moments before, which it averages into the new ones.
const FORGOTTEN: usize = 40;

/// The brightest color of any pixel, 255 for the screen's white, once the eye has got used to the dark, and the brightest
/// light behind them all, cd/m². The last of so many pictures counts.
fn brightest(stage: &mut Stage, seen: &Seen, camera: &Camera, pictures: usize) -> [f64; 2] {
    stage.renderer.exposure = Exposure::Settled(0.0);
    for _ in 0..pictures {
        stage.advance(seen, 0.0);
        stage.draw(camera);
    }
    let inside = stage.renderer.inside();
    let light = largest(stage.read(inside.lit.texture()).iter().map(luminance)) * f64::from(inside.candela);
    [largest(stage.picture().pixels.iter().flat_map(|p| p.map(f64::from))), light]
}

#[test]
fn with_every_light_out_the_picture_is_black() {
    let missing = |why: &str| {
        quantities("ART-01").for_each(|row| not_here("ART-01", &row, why));
        quantities("ART-13").for_each(|row| not_here("ART-13", &row, why));
    };
    check("dark::with_every_light_out_the_picture_is_black", missing, |studio| {
        let trace = Trace::new(14, 10);
        let flame = trace.first_flame();
        let mut stage = studio.night_stand([320, 180], None);
        let dark = lights_out(&trace.0[flame]);
        stage.renderer.night = 0.0;
        let stand: Vec<_> = (0..SHOTS.len()).map(|i| brightest(&mut stage, &dark, &shot(i), 4)).collect();
        stage.renderer.night = 1.0;
        let lit = smallest((0..SHOTS.len()).map(|i| brightest(&mut stage, &trace.0[flame], &shot(i), 1)[0]));
        stage.renderer.night = 0.0;

        let photograph = |stage: &mut Stage, seen: &Seen| {
            stage.renderer.exposure = Exposure::Fixed(0.05);
            stage.advance(seen, 0.0);
            stage.draw(&shot(CLOSE));
            stage.picture()
        };
        let clear = photograph(&mut stage, &trace.0[flame + STANDING * STEPS]);
        let_the_cloud_rise(&mut stage, &trace, flame..flame + STANDING * STEPS);
        let clouded = photograph(&mut stage, &trace.0[flame + STANDING * STEPS]);
        // not a limit: finds the cloud
        let is_cloud = clear.pixels.iter().zip(&clouded.pixels).filter(|(a, b)| value(b) > value(a) + 5.0).count();
        let cloud = brightest(&mut stage, &lights_out(&trace.0[flame + STANDING * STEPS]), &shot(CLOSE), FORGOTTEN)[0];
        // not a limit: a picture that stays black with the lights on would prove nothing by being black
        let [pixel, light] = [0, 1].map(|n| if lit > 0.0 { largest(stand.iter().map(|view| view[n])) } else { f64::NAN });
        report("ART-01", "brightest pixel of seven views with every light out", pixel);
        report("ART-01", "brightest light in seven views with every light out", light);
        // not a limit: without a cloud in a twentieth of the picture there would be nothing to look at
        report("ART-13", "brightest pixel with every light out and the cloud standing", if 20 * is_cloud > clear.pixels.len() { cloud } else { f64::NAN });
    });
}

/// What a picture of a fire and one of a card beside it show.
struct Fire {
    /// Of the whole picture, cd/m².
    brightest: f64,
    /// On the card, lux.
    light: f64,
    /// Pixels with any light in them, in the whole picture.
    pixels: f64,
    /// Of the pixels in which nothing solid stands, cd/m². That is the flame itself, or what hangs in the air beside it.
    flame: f64,
}

fn fire(stage: &mut Stage, seen: &Seen, card: &Card) -> Fire {
    let nozzle = StandLayout::default().nozzle_exit;
    let mut draw = |camera: &Camera| {
        // Twice, because light is the mean of two moments.
        for _ in 0..2 {
            stage.advance(seen, 0.0);
            stage.draw(camera);
        }
        let inside = stage.renderer.inside();
        (stage.read(inside.lit.texture()).iter().map(luminance).collect::<Vec<_>>(), stage.depth(), f64::from(inside.candela))
    };
    let (picture, depth, candela) = draw(&camera([30.0, 2.2, 51.96], [0.0, nozzle[1] - 1.5, 0.0], 10.0));
    // not a limit: whether a pixel shows any
    let pixels = picture.iter().filter(|light| **light > 0.0).count() as f64;
    // not a limit: nothing solid stands in a pixel of depth 0
    let flame = largest(picture.iter().zip(depth).filter(|(_, depth)| *depth == 0.0).map(|(light, _)| light * candela));
    draw(&card.camera());
    Fire { brightest: largest(picture) * candela, light: light_on_card(stage), pixels, flame }
}

/// The brightest pixel of a fire, its light and its pixels at the end of these steps of a firing in which `stop` has kept
/// its flow at zero. No numbers if the fire doesn't show in the same firing as it is, because then its absence would
/// prove nothing.
fn without(open: impl Fn() -> Stage, trace: &Trace, steps: Range<usize>, card: &Card, stop: impl Fn(&mut EngineFx)) -> [f64; 3] {
    let stopped = trace.with(|seen| stop(&mut seen.engines[0]));
    // Each on a stage of its own, because the renderer needs a while to forget light that it has drawn.
    let [lit, out] = [trace, &stopped].map(|trace| {
        let mut stage = open();
        let_the_cloud_rise(&mut stage, trace, steps.clone());
        fire(&mut stage, &trace.0[steps.end], card)
    });
    println!("the flame has up to {:.0} cd/m² and gives the card {:.3} lux", lit.flame, lit.light);
    // not a limit: a flame is brighter than white paper beside it, and air that it lights is not
    if lit.light > 0.0 && lit.flame > lit.light / std::f64::consts::PI { [out.brightest, out.light, out.pixels] } else { [f64::NAN; 3] }
}

#[test]
fn a_fire_goes_out_with_its_own_flow() {
    let missing = |why: &str| quantities("ART-03").for_each(|row| not_here("ART-03", &row, why));
    check("dark::a_fire_goes_out_with_its_own_flow", missing, |studio| {
        // Nothing but the engine: no lamps, and no water or steam that a cloud could come from.
        let trace = Trace::new(14, 22).with(|seen| {
            seen.stand = Default::default();
            seen.engines[0].turbine_exhaust = 0.0;
        });
        let faces = DVec3::from_array(StandLayout::default().nozzle_exit) - DVec3::Y * 2.0;
        let card = Card { place: faces + DVec3::new(-4.0, 0.0, 6.0), faces };
        let mut props = Mesh::default();
        card.stand(&mut props);
        let open = || {
            let mut stage = studio.night_stand([160, 90], Some(&props));
            stage.renderer.night = 0.0;
            stage.renderer.exposure = Exposure::Fixed(0.01);
            stage
        };
        let steady = trace.first_flame() + STANDING * STEPS;
        let plume = without(open, &trace, steady - STEPS..steady, &card, |engine| engine.plume.mass_flow = 0.0);
        // By 3 s after the last flow, what still hung in the air of the jet itself has burned.
        let late = trace.leftover() + 3 * STEPS;
        let leftover = without(open, &trace, trace.cutoff()..late, &card, |engine| engine.lazy_flow = 0.0);
        report("ART-03", "brightest pixel of the plume without the engine's flow", plume[0]);
        report("ART-03", "light of the plume on a card without the engine's flow", plume[1]);
        report("ART-03", "pixels of the plume without the engine's flow", plume[2]);
        report("ART-03", "brightest pixel of the leftover flame without leftover alcohol", leftover[0]);
        report("ART-03", "light of the leftover flame on a card without leftover alcohol", leftover[1]);
        report("ART-03", "pixels of the leftover flame without leftover alcohol", leftover[2]);
    });
}
