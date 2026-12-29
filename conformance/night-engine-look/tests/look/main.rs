//! ART-01 to ART-14 and ART-16 to ART-19: the look of the night engine firing, drawn without a graphics card from the
//! real simulation. Each check runs in a program of its own, because the software driver's settings belong to a program.

mod air;
mod dark;
mod ends;
mod eye;
mod glare;
mod hot;
mod jet;
mod light;
mod stars;
mod stills;
mod take;

use std::ops::Range;

use conformance_night_engine::firing::{STEPS, Trace};
use conformance_register::rows;
use conformance_views::pinned::pinned;
use conformance_views::studio::{LONGEST_STEP, Stage, Studio};
use helio_render::Camera;
use helio_ui::camera::{Pose, SHOTS};

/// Runs `measure` as the test `name` and in a program of its own. Without a software driver it calls `missing` with the reason.
fn check(name: &str, missing: impl FnOnce(&str), measure: impl FnOnce(&Studio)) {
    pinned(name, || match Studio::open() {
        Ok(studio) => measure(&studio),
        Err(why) => missing(&why),
    });
}

/// Every quantity that the register wants to know of the check `id`.
fn quantities(id: &str) -> impl Iterator<Item = String> {
    let rows = rows(include_str!("../../../register/night-engine-look/look.toml")).expect("the register can be read");
    rows.into_iter().filter(move |row| row.id == id).map(|row| row.quantity)
}

/// Lets the scene's steam move through these steps of the simulation, with nothing drawn.
fn let_the_cloud_rise(stage: &mut Stage, trace: &Trace, steps: Range<usize>) {
    steps.step_by(STEPS / 20).for_each(|i| stage.advance(&trace.0[i], LONGEST_STEP));
}

fn through(pose: &Pose) -> Camera {
    Camera { position: pose.position, target: pose.target, fov: pose.fov }
}

/// What the camera with this number of the game shows.
fn shot(i: usize) -> Camera {
    through(&SHOTS[i].pose())
}
