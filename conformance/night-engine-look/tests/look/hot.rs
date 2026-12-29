//! ART-14: the nozzle's hot lip glows as a black body does.

use conformance_night_engine_look::look::{luminance, mean};
use conformance_register::{not_here, report};
use glam::DVec3;
use helio_render::{Camera, Exposure};
use helio_seen::{EngineFx, Seen};
use helio_shape::StandLayout;

use crate::{check, quantities};

#[test]
fn hot_metal_glows_as_its_temperature_says() {
    let missing = |why: &str| quantities("ART-14").for_each(|row| not_here("ART-14", &row, why));
    check("hot::hot_metal_glows_as_its_temperature_says", missing, |studio| {
        let mut stage = studio.night_stand([64, 36], None);
        stage.renderer.night = 0.0;
        stage.renderer.exposure = Exposure::Fixed(0.01);
        // From 3 m away the picture shows 5 cm of the nozzle, all of it in the lowest 10.
        let lip = DVec3::from_array(StandLayout::default().nozzle_exit) + DVec3::Y * 0.05;
        let camera = Camera { position: lip + DVec3::new(-1.8, 0.0, 2.4), target: lip, fov: 1f32.to_radians() };
        let mut glow = |kelvin: f64| {
            let engine = EngineFx { wall_temperature: [kelvin; 2], ..Default::default() };
            let seen = Seen { engines: vec![engine], ..Default::default() };
            for _ in 0..2 {
                stage.advance(&seen, 0.0);
                stage.draw(&camera);
            }
            let inside = stage.renderer.inside();
            mean(stage.read(inside.lit.texture()).iter().map(luminance)) * f64::from(inside.candela)
        };
        report("ART-14", "brightness of the nozzle's lip at 1,000 K", glow(1000.0));
        report("ART-14", "brightness of the nozzle's lip at 1,200 K", glow(1200.0));
        report("ART-14", "brightness of the nozzle's lip at 799 K", glow(799.0));
    });
}
