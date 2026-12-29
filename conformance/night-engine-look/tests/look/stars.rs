//! ART-18: the fire doesn't put out the stars at the observation point.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Lens, luminance};
use conformance_night_engine_look::screen::value;
use conformance_register::{not_here, report};
use conformance_views::picture::Picture;
use conformance_views::studio::Stage;
use glam::{DQuat, DVec3};
use helio_render::{Camera, Exposure};
use helio_seen::Seen;
use helio_shape::StandLayout;
use helio_ui::camera::{OBSERVATION, SHOTS};

use crate::light::SETTLED;
use crate::{check, let_the_cloud_rise, quantities, through};

const SIZE: [u32; 2] = [640, 360];
/// Light of a star of magnitude 4, lux (Allen's Astrophysical Quantities: 2.54e-6 lux at magnitude 0).
const MAGNITUDE_4: f64 = 6.4e-8;
/// Pictures of one moment. Each averages the ones before it.
const PICTURES: usize = 6;

/// Views from C with the fire always in the picture: at its middle, near its left edge and near its right one.
fn views() -> [Camera; 4] {
    let shot = SHOTS[OBSERVATION].pose();
    let turned = |across: f64, up: f64, degrees: f64| {
        let ahead = shot.target - shot.position;
        let right = ahead.cross(DVec3::Y).normalize();
        let turn = DQuat::from_rotation_y(-across.to_radians()) * DQuat::from_axis_angle(right, up.to_radians());
        Camera { position: shot.position, target: shot.position + turn * ahead, fov: degrees.to_radians() as f32 }
    };
    [through(&shot), turned(-15.0, 5.0, 20.0), turned(0.0, 5.0, 20.0), turned(15.0, 5.0, 20.0)]
}

/// The moment as an eye sees it that has settled on it.
fn look(stage: &mut Stage, seen: &Seen, camera: &Camera) -> Picture {
    stage.renderer.exposure = Exposure::Settled(0.0);
    for _ in 0..PICTURES {
        stage.advance(seen, 0.0);
        stage.draw(camera);
    }
    stage.picture()
}

/// A square of pixels around this one, `reach` to each side. None at the picture's edge.
fn around(pixel: usize, reach: usize) -> Option<impl Iterator<Item = usize>> {
    let [width, height] = SIZE.map(|n| n as usize);
    let (x, y) = (pixel % width, pixel / width);
    // not a limit: the picture's edge
    let fits = x >= reach && y >= reach && x + reach < width && y + reach < height;
    fits.then(|| (y - reach..=y + reach).flat_map(move |y| (x - reach..=x + reach).map(move |x| y * width + x)))
}

/// The pixels whose middle a star brighter than magnitude 4 is nearest to, away from the fire.
fn stars(stage: &Stage, camera: &Camera) -> Vec<usize> {
    let inside = stage.renderer.inside();
    let light: Vec<_> = stage.read(inside.lit.texture()).iter().map(|p| luminance(p) * f64::from(inside.candela)).collect();
    let (depth, lens) = (stage.depth(), Lens::new(camera, SIZE));
    let fire = (DVec3::from_array(StandLayout::default().nozzle_exit) - lens.eye).normalize();
    // The angle that one pixel covers, sr.
    let step = f64::from(camera.fov) / f64::from(SIZE[1]);
    let is_star = |pixel: &usize| {
        let Some(near) = around(*pixel, 3) else { return false };
        let near: Vec<_> = near.collect();
        let mut sky: Vec<_> = near.iter().map(|i| light[*i]).collect();
        sky.sort_by(f64::total_cmp);
        let sky = sky[sky.len() / 4];
        let lux: f64 = near.iter().map(|i| (light[*i] - sky) * step * step).sum();
        // not a limit: which pixels are stars that count
        lux > MAGNITUDE_4 && near.iter().all(|i| depth[*i] == 0.0 && light[*i] <= light[*pixel]) && lens.ray(*pixel).angle_between(fire).to_degrees() > 2.0
    };
    (0..light.len()).filter(is_star).collect()
}

/// Whether the star shows on the screen: whether it is 4 points of value brighter than the sky around it, as much as
/// ART-16 asks of a bright spot that shows.
fn shows(picture: &Picture, star: usize) -> bool {
    let read = |i: usize| value(&picture.pixels[i]);
    let mut sky: Vec<_> = around(star, 3).expect("the star is inside the picture").map(read).collect();
    sky.sort_by(f64::total_cmp);
    // not a limit: which stars show
    read(star) - sky[sky.len() / 4] >= 4.0
}

/// Fewer stars than this would say nothing.
const ENOUGH: usize = 5;

#[test]
fn the_stars_stay_at_the_observation_point() {
    let missing = |why: &str| quantities("ART-18").for_each(|row| not_here("ART-18", &row, why));
    check("stars::the_stars_stay_at_the_observation_point", missing, |studio| {
        let trace = Trace::new(14, 14);
        let flame = trace.first_flame();
        let steady = flame + SETTLED * STEPS;
        let mut stage = studio.night_stand(SIZE, None);
        let mut counted: Vec<DVec3> = Vec::new();
        let before = views().map(|camera| {
            let picture = look(&mut stage, &trace.0[flame - STEPS], &camera);
            let (mut stars, lens) = (stars(&stage, &camera), Lens::new(&camera, SIZE));
            stars.retain(|star| shows(&picture, *star));
            // The views overlap, and a star counts once.
            stars.retain(|star| {
                let there = lens.ray(*star);
                // not a limit: two pixels, by which one star may be off between two views
                let is_new = counted.iter().all(|other| other.angle_between(there).to_degrees() > 0.12);
                counted.extend(is_new.then_some(there));
                is_new
            });
            stars
        });
        let_the_cloud_rise(&mut stage, &trace, flame..steady);
        let after = views().map(|camera| look(&mut stage, &trace.0[steady], &camera));
        let remain = |(stars, picture): (&Vec<usize>, &Picture)| stars.iter().filter(|star| shows(picture, **star)).count();
        let (there, still): (usize, usize) = (before.iter().map(Vec::len).sum(), before.iter().zip(&after).map(remain).sum());
        // not a limit: how many stars it takes to look
        let share = if there >= ENOUGH { 100.0 * still as f64 / there as f64 } else { f64::NAN };
        report("ART-18", "share of the bright stars that remain at steady burn", share);
    });
}
