//! What the page writes and shows.

use helio_ui::gauges::gauges;
use helio_ui::switch::{refusal, test_clock};
use wasm_bindgen::prelude::*;

use super::Game;

#[wasm_bindgen(getter_with_clone)]
pub struct Readout {
    /// There is a picture to show.
    pub ready: bool,
    /// The player has the controls: no take and no benchmark runs.
    pub playing: bool,
    pub taking: bool,
    /// How far a benchmark has come, 0 to 1. Negative when none runs.
    pub benchmark: f32,
    /// Nothing has happened yet, so there is room for the title.
    pub title: bool,
    pub speaker: String,
    pub caption: String,
    pub prompt: String,
    /// The word on the switch's guard.
    pub button: String,
    /// How far up the guard is, 0 to 1.
    pub guard: f32,
    pub thrown: bool,
    pub clock: String,
    pub gauges: Vec<String>,
    /// Which camera is in use, or -1 when the player has walked away from all of them.
    pub shot: i32,
    /// How black the picture is, 0 to 1.
    pub fade: f32,
    /// Seen through the bunker's slit.
    pub slit: bool,
}

#[wasm_bindgen]
impl Game {
    pub fn readout(&self) -> Readout {
        let s = &self.session;
        let (view, face, caption) = (s.view(), s.face(), s.caption());
        let clock = test_clock(view);
        Readout {
            ready: self.ready,
            playing: s.is_playing(),
            taking: s.take().is_some(),
            benchmark: s.benchmark().map_or(-1.0, |run| run.progress()),
            title: s.is_playing() && clock.is_none() && !face.thrown(),
            speaker: caption.map_or("", |c| c.speaker.title()).into(),
            caption: caption.map_or("", |c| &c.line).into(),
            prompt: refusal(view).unwrap_or(face.prompt()).into(),
            button: face.button().into(),
            guard: face.guard(),
            thrown: face.thrown(),
            clock: clock.unwrap_or_default(),
            gauges: gauges(view).iter().map(ToString::to_string).collect(),
            shot: s.rig.shot().map_or(-1, |i| i as i32),
            fade: self.last.as_ref().map_or(1.0, |f| f.fade),
            slit: self.last.as_ref().is_some_and(|f| f.slit),
        }
    }

    /// Chamber pressure against time, as straight-alpha RGBA. `scale` is how many pixels make one point.
    pub fn strip(&self, width: usize, height: usize, scale: f32) -> Vec<u8> {
        let mut pixels = vec![0; width * height * 4];
        self.session.strip().draw(&mut pixels, [width, height], scale);
        pixels
    }

    /// How far along the strip each whole ten seconds lies, 0 to 1, from the start of the test.
    pub fn marks(&self) -> Vec<f32> {
        self.session.strip().marks().iter().map(|(_, along)| *along).collect()
    }

    pub fn frame_rate(&self) -> String {
        self.recent.summary().map_or(String::new(), |s| s.to_string())
    }
}
