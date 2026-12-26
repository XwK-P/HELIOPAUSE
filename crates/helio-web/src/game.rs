//! What the page can ask of the game.

mod readout;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use helio_audio::{Listener, Range, scene_values};
use helio_render::{Camera as Eye, QUALITIES, Quality, Renderer, Site};
use helio_session::{Controls, Frame, Session, USUAL_NIGHT};
use helio_shape::{EngineShape, StandLayout};
use helio_ui::benchmark::{self, Machine, PassTimes, Report, Sample, Stage};
use helio_ui::camera::CLOSE;
use helio_ui::frame_times::Recent;
use helio_ui::picture_size::{HEIGHTS, USUAL_HEIGHT, fitted};
use wasm_bindgen::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::now;
use crate::screen::Screen;

/// The scene doesn't try to keep up below this rate, s.
const LONGEST_STEP: f32 = 0.1;

#[wasm_bindgen]
pub struct Game {
    screen: Screen,
    renderer: Option<Renderer>,
    /// Its first picture has come back.
    ready: bool,
    /// The scene and the quality that the renderer was made for.
    made_for: (u32, usize),
    /// What the player chose: one of `QUALITIES`, or beyond them for checks without a graphics card.
    quality: usize,
    /// What the picture is drawn with. A new choice waits for the end of a test, because a new renderer starts
    /// without the cloud.
    drawn_with: usize,
    reduced_flash: bool,
    session: Session,
    controls: Controls,
    /// The switch is held right now.
    held: bool,
    height: u32,
    window: [u32; 2],
    recent: Recent,
    last: Option<Frame>,
    /// What the sound is heard on, which decides how loud and how quiet it may get.
    range: Range,
    renderer_ms: f64,
    passes: PassTimes,
    waiting: Arc<AtomicU32>,
}

/// How a benchmark went.
#[wasm_bindgen(getter_with_clone)]
pub struct Outcome {
    pub verdict: String,
    pub average: String,
    pub low: String,
    pub goals: String,
    pub slowest: String,
    /// Everything, to copy: for people first, then for programs.
    pub full: String,
}

#[wasm_bindgen]
impl Game {
    /// `seed` picks another night than the usual one. `still` is for people who asked their system for less motion.
    pub async fn open(canvas: HtmlCanvasElement, seed: Option<u32>, still: bool) -> Result<Game, JsError> {
        let screen = Screen::open(canvas).await?;
        let mut session = Session::new(seed.map_or(USUAL_NIGHT, u64::from));
        session.rig.still = still;
        session.rig.choose(CLOSE);
        Ok(Game {
            screen,
            renderer: None,
            ready: false,
            made_for: (0, 0),
            quality: 0,
            drawn_with: 0,
            reduced_flash: false,
            session,
            controls: Controls::default(),
            held: false,
            height: HEIGHTS[USUAL_HEIGHT],
            window: [0; 2],
            recent: Recent::default(),
            last: None,
            range: Range::default(),
            renderer_ms: 0.0,
            passes: PassTimes::default(),
            waiting: Arc::default(),
        })
    }

    pub fn hold_switch(&mut self, held: bool) {
        self.held = held;
        // A tap may be shorter than a frame.
        self.controls.switch |= held;
    }

    /// Lowers the guard, and ends a take or a benchmark.
    pub fn stand_down(&mut self) {
        self.controls.stand_down = true;
        self.session.stop();
    }

    pub fn choose(&mut self, shot: usize) {
        self.controls.shot = Some(shot);
    }

    /// In fractions of the picture's height.
    pub fn drag(&mut self, right: f32, down: f32) {
        let [x, y] = &mut self.controls.camera.drag;
        *x += right;
        *y += down;
    }

    pub fn zoom(&mut self, notches: f32) {
        self.controls.camera.zoom += notches;
    }

    /// Each from -1 to 1, until the next call.
    pub fn walk(&mut self, right: f32, up: f32, forward: f32, fast: bool) {
        self.controls.camera.walk = [right, up, forward];
        self.controls.camera.fast = fast;
    }

    pub fn play_take(&mut self, stay: bool) {
        self.session.play_take(stay);
    }

    pub fn start_benchmark(&mut self) {
        self.passes = PassTimes::default();
        self.session.start_benchmark();
    }

    pub fn next_quality(&mut self) {
        self.quality = (self.quality + 1) % QUALITIES.len();
    }

    /// Coarse steam and shadows, for checks without a graphics card.
    pub fn draw_coarsely(&mut self) {
        self.quality = QUALITIES.len();
    }

    #[wasm_bindgen(getter)]
    pub fn quality(&self) -> String {
        QUALITIES.get(self.quality).map_or("Check", |q| q.0).into()
    }

    /// The chosen quality comes into the picture when this test is over.
    #[wasm_bindgen(getter)]
    pub fn quality_waits(&self) -> bool {
        self.quality != self.drawn_with
    }

    /// Brightness on the screen rises slowly, never at once.
    #[wasm_bindgen(getter)]
    pub fn reduced_flash(&self) -> bool {
        self.reduced_flash
    }

    #[wasm_bindgen(setter)]
    pub fn set_reduced_flash(&mut self, on: bool) {
        self.reduced_flash = on;
    }

    /// A camera that stays put, and a short fade in place of the take's push.
    #[wasm_bindgen(getter)]
    pub fn reduced_motion(&self) -> bool {
        self.session.rig.still
    }

    #[wasm_bindgen(setter)]
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.session.rig.still = on;
    }

    /// Goes on to the next size of the picture.
    pub fn next_height(&mut self) {
        self.height = HEIGHTS.into_iter().find(|h| *h > self.height).unwrap_or(HEIGHTS[0]);
    }

    /// Lines of the picture before it is fitted to the page.
    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[wasm_bindgen(setter)]
    pub fn set_height(&mut self, lines: u32) {
        self.height = lines.clamp(8, HEIGHTS[HEIGHTS.len() - 1]);
    }

    /// A number that changes when the stand is again as it was before anyone touched it.
    #[wasm_bindgen(getter)]
    pub fn scene(&self) -> u32 {
        self.session.scene()
    }

    /// Moves on by `seconds` and draws. The window is in real pixels. `busy` is what the page spent
    /// on the frame before, this call included, in ms.
    pub fn frame(&mut self, seconds: f32, busy: f64, width: u32, height: u32) {
        self.window = [width, height];
        // Shaders are compiled on the way to the first picture of a scene.
        if !self.ready && self.waiting() > 0 {
            return;
        }
        self.recent.push(seconds);
        let host = ((busy - self.renderer_ms).max(0.0) * 1e-3) as f32;
        self.session.record(Sample { frame: seconds, host, renderer: (self.renderer_ms * 1e-3) as f32 });

        let fresh = self.keep_renderer();
        self.ready = !fresh;
        // The frame that waits for the renderer isn't part of the scene.
        let frame = self.session.update(&self.controls, if fresh { 0.0 } else { seconds.min(LONGEST_STEP) });
        self.controls.switch = self.held;
        self.controls.shot = None;
        self.controls.stand_down = false;
        (self.controls.camera.drag, self.controls.camera.zoom) = ([0.0; 2], 0.0);
        let started = now();
        self.draw(&frame);
        self.renderer_ms = now() - started;
        self.last = Some(frame);
    }

    /// The browser took the graphics card away: nothing can be drawn until the page is loaded again.
    #[wasm_bindgen(getter)]
    pub fn lost(&self) -> bool {
        self.screen.lost()
    }

    /// Frames that the graphics card still works on.
    #[wasm_bindgen(getter)]
    pub fn waiting(&self) -> u32 {
        self.waiting.load(Ordering::Relaxed)
    }

    /// Goes on to the next thing that the sound may be heard on.
    pub fn next_range(&mut self) {
        self.range = match self.range {
            Range::Medium => Range::Narrow,
            Range::Narrow => Range::Wide,
            Range::Wide => Range::Medium,
        };
    }

    #[wasm_bindgen(getter)]
    pub fn range(&self) -> String {
        match self.range {
            Range::Wide => "headphones",
            Range::Medium => "speakers",
            Range::Narrow => "small speakers",
        }
        .into()
    }

    /// What the audio thread must know about the last frame, for `Sound.describe`.
    pub fn sound(&self) -> Option<Vec<f32>> {
        let frame = self.last.as_ref()?;
        let listener = Listener { position: frame.pose.position.to_array(), right: frame.pose.right().to_array(), indoors: f32::from(u8::from(frame.slit)) };
        Some(scene_values(&frame.seen, &listener, self.range, f64::from(frame.dt)).to_vec())
    }

    /// The result of a benchmark that has just ended, once. The page knows better than this crate
    /// which browser and graphics card it runs on.
    pub fn outcome(&mut self, system: String, graphics: String, software: bool) -> Option<Outcome> {
        let report = Report::from_samples(&self.session.take_result()?)?;
        let report = Report {
            build: concat!(env!("CARGO_PKG_VERSION"), " in a browser").into(),
            machine: Machine { system, graphics, interface: "WebGPU".into(), driver: String::new(), software },
            quality: QUALITIES.get(self.drawn_with).map_or("Check", |q| q.0).into(),
            window: self.window,
            vsync: "up to the browser",
            passes: self.passes.list(),
            ..report
        };
        let card = report.card();
        let full = format!("{}\n{}", report.text(), report.json());
        Some(Outcome { verdict: card.verdict, average: card.average, low: card.low, goals: card.goals, slowest: card.slowest, full })
    }

    /// Their names, in the order of the number keys.
    pub fn cameras() -> Vec<String> {
        helio_ui::camera::SHOTS.iter().map(|s| s.name.to_owned()).collect()
    }
}

impl Game {
    /// Builds a renderer when there is none for this scene. Says whether it did.
    fn keep_renderer(&mut self) -> bool {
        let scene = self.session.scene();
        if self.renderer.is_none() || self.made_for.0 != scene || self.session.is_at_rest() {
            // Every benchmark measures the same thing, whatever the player has chosen.
            let measuring = self.session.benchmark().is_some() && self.quality < QUALITIES.len();
            self.drawn_with = if measuring { 0 } else { self.quality };
        }
        let wanted = (scene, self.drawn_with);
        let fresh = self.renderer.is_none() || self.made_for != wanted;
        if fresh {
            self.made_for = wanted;
            let quality = QUALITIES.get(self.drawn_with).map_or(Quality::CHECK, |q| q.1);
            let site = Site { layout: StandLayout::default(), engine: EngineShape::default(), rated: self.session.rated_exhaust() };
            self.renderer = Some(Renderer::new(self.screen.gpu.clone(), self.size(), self.screen.format(), site, quality));
        }
        fresh
    }

    /// The picture's own size.
    fn size(&self) -> [u32; 2] {
        if self.session.benchmark().is_some() { benchmark::SIZE } else { fitted(self.height, self.window) }
    }

    fn draw(&mut self, frame: &Frame) {
        self.screen.resize(self.window.map(|v| v.max(8)));
        let stage = self.session.benchmark().map(|run| run.stage());
        let size = self.size();
        let (Some(renderer), Some(onto)) = (&mut self.renderer, self.screen.next()) else {
            return;
        };
        renderer.reduced_flash = self.reduced_flash;
        renderer.profile(stage.is_some());
        // The quiet seconds before the test would make every average look better.
        if let Some(times) = renderer.profiler().and_then(|p| p.collect())
            && stage == Some(Stage::Measuring)
        {
            self.passes.add(&times);
        }
        renderer.resize(size);
        renderer.advance(&frame.seen, frame.dt);
        let mut encoder = self.screen.gpu.device.create_command_encoder(&Default::default());
        renderer.draw(&mut encoder, &Eye { position: frame.pose.position, target: frame.pose.target, fov: frame.pose.fov }, &onto);
        if let Some(p) = renderer.profiler() {
            p.end(&mut encoder);
        }
        let queue = &self.screen.gpu.queue;
        queue.submit([encoder.finish()]);
        self.waiting.fetch_add(1, Ordering::Relaxed);
        let waiting = self.waiting.clone();
        queue.on_submitted_work_done(move || {
            waiting.fetch_sub(1, Ordering::Relaxed);
        });
    }
}
