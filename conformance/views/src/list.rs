//! The fixed views, `views.toml`, and how they are drawn.

use helio_render::Exposure;
use serde::Deserialize;

use crate::firing::Firing;
use crate::picture::Picture;
use crate::studio::{Studio, camera};

pub const SIZE: [u32; 2] = [640, 360];
/// Steps of the scene's time for steam, s.
const STEP: f64 = 0.1;
/// Pictures drawn of one moment. Each averages the ones before it, and the last is kept.
const PICTURES: u32 = 8;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// Also the name of its file in `goldens/`.
    pub name: String,
    /// What a person should see in it.
    pub shows: String,
    /// Seconds after the ignition command.
    pub time: f64,
    /// Where the camera stands and what it looks at, m.
    pub position: [f64; 3],
    pub target: [f64; 3],
    /// Angle of view from top to bottom, degrees.
    pub view: f64,
    /// Display white over candela per square meter. Without it, an eye that has had time to adapt.
    pub exposure: Option<f32>,
    /// It shows lit hardware close up, where a missing part must not go unseen.
    #[serde(default)]
    pub craft: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    /// How long the engine is planned to run, s.
    firing: f64,
    view: Vec<View>,
}

/// The views in the order of their moments.
fn list() -> List {
    let mut list: List = toml::from_str(include_str!("../views.toml")).expect("views.toml has the form of the list");
    list.view.sort_by_key(|view| steps(view.time));
    list
}

pub fn views() -> Vec<View> {
    list().view
}

fn steps(time: f64) -> i64 {
    (time / STEP).round() as i64 // not a limit: the times in the list are whole steps
}

/// Draws all of them in one simulated test of the engine, and hands each over with the seconds that its pictures took. In the
/// very first one the driver still builds its shaders.
pub fn draw(studio: &Studio, mut each: impl FnMut(&View, Picture, &[f64])) {
    let list = list();
    let mut firing = Firing::planned(list.firing);
    let mut stage = studio.night_stand(SIZE, None);
    let mut last = None;
    for view in &list.view {
        // The scene gets two seconds before the first view.
        let done = last.unwrap_or_else(|| steps(view.time) - 20);
        for step in done..steps(view.time) {
            firing.go_to((step + 1) as f64 * STEP);
            stage.advance(&firing.seen(), STEP);
        }
        last = Some(steps(view.time));
        stage.renderer.exposure = view.exposure.map_or(Exposure::Settled(0.0), Exposure::Fixed);
        let camera = camera(view.position, view.target, view.view);
        let mut one = || {
            let start = std::time::Instant::now();
            // Time stands still, and only the averages go on.
            stage.advance(&firing.seen(), 0.0);
            stage.draw(&camera);
            start.elapsed().as_secs_f64()
        };
        let took: Vec<_> = (0..PICTURES).map(|_| one()).collect();
        each(view, stage.picture(), &took);
    }
}
