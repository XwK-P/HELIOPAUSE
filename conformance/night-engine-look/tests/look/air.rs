//! ART-12: hot air bends the view a little, and only where it lies in front.

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_night_engine_look::look::{Lens, luminance};
use conformance_night_engine_look::screen::values;
use conformance_night_engine_look::shift::Pair;
use conformance_register::{largest, not_here, report, smallest};
use conformance_views::studio::{Stage, camera};
use glam::DVec3;
use helio_render::{Camera, Exposure};
use helio_seen::Seen;
use helio_shape::{MaterialId, Mesh};
use helio_ui::camera::{BUNKER, CLOSE};

use crate::{check, quantities, shot};

const SIZE: [u32; 2] = [320, 180];

#[test]
fn hot_air_bends_the_view_a_little_and_only_where_it_is() {
    let missing = |why: &str| quantities("ART-12").for_each(|row| not_here("ART-12", &row, why));
    check("air::hot_air_bends_the_view_a_little_and_only_where_it_is", missing, |studio| {
        let trace = Trace::new(14, 20);
        let flame = trace.first_flame();
        let last = trace.leftover();
        let mut stage = studio.night_stand(SIZE, None);
        stage.renderer.exposure = Exposure::Fixed(0.001);
        let cameras = [shot(CLOSE), shot(BUNKER), camera([30.0, 2.2, 51.96], [0.0, 5.0, 0.0], 5.0)];
        let mut bends = |step: usize| cameras.iter().flat_map(|camera| bends(&mut stage, &trace.0[step], camera)).collect::<Vec<_>>();
        let before = bends(flame - STEPS);
        // The start, steady burn and the flame that is left over at the end.
        let hot: Vec<_> = [flame + STEPS / 2, flame + 5 * STEPS, flame + 6 * STEPS, last + STEPS / 5].into_iter().flat_map(&mut bends).collect();
        // not a limit: air that never bends anything would prove nothing by not bending it here
        let shimmers = hot.iter().any(|bend| bend.over_gas && bend.radians > 0.0);
        let shown = |bend: f64| if shimmers { bend } else { f64::NAN };
        let nowhere = before.iter().chain(hot.iter().filter(|bend| !bend.over_gas));
        report("ART-12", "largest bend anywhere", shown(largest(hot.iter().map(|bend| bend.radians))));
        report("ART-12", "largest bend where no hot gas lies in front", shown(largest(nowhere.map(|bend| bend.radians))));
    });
}

struct Bend {
    radians: f64,
    /// Hot gas may lie between the camera and what this pixel shows.
    over_gas: bool,
}

fn bends(stage: &mut Stage, seen: &Seen, camera: &Camera) -> Vec<Bend> {
    stage.advance(seen, 0.01);
    stage.draw(camera);
    let (bend, depth, lens) = (stage.bend(), stage.depth(), Lens::new(camera, SIZE));
    let over_gas = |pixel: usize| {
        // The gas leaves along the trench, in the plane z = 0. Upwind of the stand there is none, nor in front of whatever
        // stands on the camera's side of the trench.
        let ray = lens.ray(pixel);
        let crossing = lens.eye - ray * (lens.eye.z / ray.z);
        let shows: DVec3 = lens.place(pixel, depth[pixel]);
        // not a limit: where the stand and its trench are, m
        ray.z < 0.0 && crossing.x > -3.0 && (depth[pixel] == 0.0 || shows.z < 4.0)
    };
    bend.iter().enumerate().map(|(i, [x, y])| Bend { radians: f64::from(x.hypot(*y)), over_gas: over_gas(i) }).collect()
}

/// White squares of several sizes, 20 m behind the exhaust and scattered so that no part of them looks like another.
fn squares() -> Mesh {
    let mut mesh = Mesh::default();
    for i in (0..500).map(f64::from) {
        // Steps like these fill a square evenly and never repeat (Roberts 2018).
        let share = |step: f64| (i * step).fract() - 0.5;
        let middle = DVec3::new(5.0 + 1.6 * share(0.754_877_67), 1.5 + share(0.569_840_29), -20.0 - 0.001 * i);
        let half = 0.01 + 0.003 * (i % 5.0);
        let corners = [[-half, -half], [half, -half], [half, half], [-half, half]].map(|[x, y]| (middle + DVec3::new(x, y, 0.0)).to_array());
        mesh.face(&corners, MaterialId::WhiteCard.of(0));
    }
    mesh
}

#[test]
fn hot_air_shifts_the_picture_no_farther_than_it_may() {
    const SHIFTED: &str = "farthest that hot air shifts what is seen through it";
    check(
        "air::hot_air_shifts_the_picture_no_farther_than_it_may",
        |why| not_here("ART-12", SHIFTED, why),
        |studio| {
            let trace = Trace::new(14, 3);
            let mut seen = trace.0[trace.first_flame() + STEPS].clone();
            let mut stage = studio.night_stand([640, 360], Some(&squares()));
            stage.renderer.exposure = Exposure::Fixed(3.0);
            // Across the exhaust where it leaves the trench, from 5 m before it and close over the ground.
            let camera = camera([5.0, 1.6, 5.0], [5.0, 1.5, -20.0], 1.5);
            let mut found = Vec::new();
            for _ in 0..10 {
                // The hot air moves on. No time passes for the cloud, so there is none that could hide the squares.
                seen.time = seen.time.plus_ticks(helio_time::TICKS_PER_SECOND / 5);
                stage.advance(&seen, 0.0);
                stage.draw(&camera);
                // The last pass turns the averaged image into the picture, and shifts it.
                let before: Vec<_> = stage.read(stage.renderer.inside().averaged.texture()).iter().map(|p| luminance(p).sqrt()).collect();
                found.extend(Pair { before: &before, after: &values(&stage.picture()), width: 640 }.found(12));
            }
            println!("{} pieces, the least alike {:.3}", found.len(), smallest(found.iter().map(|piece| piece.alike)));
            let farthest = largest(found.iter().map(|piece| piece.shift.length()));
            // not a limit: a picture that is never shifted, or a piece that isn't found again, would prove nothing
            let is_measured = farthest > 0.0 && found.iter().all(|piece| piece.alike > 0.75);
            let pixel = f64::from(camera.fov) / 360.0;
            report("ART-12", SHIFTED, if is_measured { farthest * pixel } else { f64::NAN });
        },
    );
}
