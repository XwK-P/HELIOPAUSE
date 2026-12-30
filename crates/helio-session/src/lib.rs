//! One sitting at the stand: the running simulation, the controls and the camera, put together
//! once for the desktop game and the browser. A host adds a window, a picture, sound and text.
//!
//! `sitting` is the whole game's. Everything else here is the night engine's.

pub mod sitting;
pub mod steps;

use std::sync::Arc;

use helio_command::night::{Command, USUAL_TEST};
use helio_driver::{Driver, Rehearsal, rehearse};
use helio_packets::Plume;
use helio_seen::Seen;
use helio_ui::benchmark::{self, Run, Sample, Stage};
use helio_ui::camera::{self, Pose, Rig};
use helio_ui::captions::caption;
use helio_ui::strip::{Prediction, Strip};
use helio_ui::switch::{Face, Switch};
use helio_ui::take::{self, Take};
use helio_view::night::{Callout, Channel, Step, View};

/// The night that is played when no other is asked for: its gusts, flicker and instrument noise.
pub const USUAL_NIGHT: u64 = 1951;

/// Engines that a rehearsal is run on.
const REHEARSED: u64 = 8;

/// What the player did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// The switch, by key or pointer, is held.
    pub switch: bool,
    /// Lower the guard of an armed stand again.
    pub stand_down: bool,
    pub shot: Option<usize>,
    pub camera: camera::Input,
}

/// What to draw this frame.
#[derive(Clone, Debug)]
pub struct Frame {
    pub seen: Seen,
    pub pose: Pose,
    /// How far the scene has moved, s.
    pub dt: f32,
    /// How black the picture is, 0 to 1.
    pub fade: f32,
    /// Seen through the bunker's slit.
    pub slit: bool,
}

#[derive(Clone, Debug, Default)]
enum Mode {
    #[default]
    Playing,
    /// Arms and fires without the player, for checks.
    FiringItself,
    Taking(Take),
    Benchmark(Run),
}

pub struct Session {
    seed: u64,
    driver: Driver,
    switch: Switch,
    pub rig: Rig,
    strip: Strip,
    /// What rehearsals of a planned length said, so that none is run twice.
    predictions: Vec<(f64, Prediction)>,
    /// Simulation time of the ignition command, past or to come, s.
    commanded: Option<f64>,
    mode: Mode,
    scene: u32,
}

impl Session {
    pub fn new(seed: u64) -> Session {
        let driver = Driver::new(seed);
        let mut session = Session {
            seed,
            driver,
            switch: Switch::default(),
            rig: Rig::default(),
            strip: Strip::default(),
            predictions: Vec::new(),
            commanded: None,
            mode: Mode::Playing,
            scene: 0,
        };
        session.expect(USUAL_TEST);
        session
    }

    /// Draws the prediction of the next test on the strip.
    fn expect(&mut self, planned_seconds: f64) {
        let known = self.predictions.iter().position(|(seconds, _)| *seconds == planned_seconds);
        let i = known.unwrap_or_else(|| {
            let Rehearsal { start, step, runs } = rehearse(planned_seconds, REHEARSED);
            self.predictions.push((planned_seconds, Prediction::from_runs(start as f32, step as f32, &runs)));
            self.predictions.len() - 1
        });
        self.strip.expect(self.predictions[i].1.clone());
        self.commanded = None;
    }

    /// The stand as it was before anyone touched it. The host must clear its steam too.
    fn start_over(&mut self) {
        self.driver = Driver::new(self.seed);
        self.scene += 1;
    }

    /// The host keeps one renderer per scene, and calls `update` only once that renderer is there.
    pub fn scene(&self) -> u32 {
        self.scene
    }

    /// The exhaust in steady running, which the renderer prepares for.
    pub fn rated_exhaust(&self) -> Plume {
        self.driver.rated_exhaust()
    }

    pub fn play_take(&mut self, stay: bool) {
        self.start_over();
        self.expect(take::FIRING);
        self.driver.skip_into_test(take::FIRING, -f64::from(take::COMMAND + take::LEAD));
        self.mode = Mode::Taking(Take::new(stay, self.rig.still));
    }

    /// Fires as soon as the stand allows, with the camera still in the player's hands.
    pub fn fire_by_itself(&mut self) {
        self.mode = Mode::FiringItself;
    }

    pub fn start_benchmark(&mut self) {
        self.start_over();
        self.expect(benchmark::PLANNED_SECONDS);
        self.mode = Mode::Benchmark(Run::default());
    }

    /// Back to the player's own controls.
    pub fn stop(&mut self) {
        if let Mode::Taking(take) = &self.mode {
            self.rig.take_over(take.pose());
        }
        self.mode = Mode::Playing;
    }

    pub fn update(&mut self, controls: &Controls, dt: f32) -> Frame {
        let frame = match &mut self.mode {
            Mode::Playing => self.play(controls, dt),
            Mode::FiringItself => {
                let cmd = match self.driver.view().step {
                    Step::Safe if self.driver.view().buttons.arm.is_ok() => Some(Command::Arm { seconds: USUAL_TEST }),
                    Step::Armed if self.driver.view().buttons.fire.is_ok() => Some(Command::Fire),
                    _ => None,
                };
                if let Some(cmd) = cmd {
                    self.driver.send(cmd);
                    if cmd == Command::Fire {
                        self.mode = Mode::Playing;
                    }
                }
                self.play(controls, dt)
            }
            Mode::Taking(take) => {
                take.time += dt;
                let (take, over) = (*take, take.is_over());
                self.driver.advance(f64::from(dt));
                self.rig.update(&camera::Input::default(), 0.0, dt);
                if over {
                    self.stop();
                }
                self.frame(self.rig.breathe(take.pose(), 0.0), dt, take.fade())
            }
            Mode::Benchmark(run) => {
                let direction = run.direct(self.driver.view(), dt);
                if let Some(cmd) = direction.command {
                    self.driver.send(cmd);
                }
                if self.rig.shot() != Some(direction.shot) {
                    self.rig.choose(direction.shot);
                }
                self.driver.advance(f64::from(dt));
                let pose = self.rig.update(&camera::Input::default(), self.noise(), dt);
                self.frame(pose, dt, 0.0)
            }
        };
        self.watch();
        frame
    }

    fn play(&mut self, controls: &Controls, dt: f32) -> Frame {
        let view = Arc::clone(self.driver.view());
        if let Some(cmd) = self.switch.update(&view, controls.switch, USUAL_TEST, dt) {
            if matches!(cmd, Command::Arm { .. }) {
                self.expect(USUAL_TEST);
            }
            self.driver.send(cmd);
        }
        if controls.stand_down && view.step == Step::Armed {
            self.driver.send(Command::Shutdown);
        }
        if let Some(shot) = controls.shot {
            self.rig.choose(shot);
        }
        self.driver.advance(f64::from(dt));
        let pose = self.rig.update(&controls.camera, self.noise(), dt);
        self.frame(pose, dt, 0.0)
    }

    fn frame(&self, pose: Pose, dt: f32, fade: f32) -> Frame {
        Frame { seen: self.driver.seen(), pose, dt, fade, slit: camera::in_bunker(pose.position) }
    }

    /// Keeps the strip up to date.
    fn watch(&mut self) {
        let view = Arc::clone(self.driver.view());
        let now = view.time.seconds();
        if let (Some(clock), true) = (view.clock, self.face().thrown()) {
            self.commanded = Some(now - clock);
        }
        if let (Some(at), Some(r)) = (self.commanded, view.reading(Channel::ChamberPressure)) {
            self.strip.record((now - at) as f32, (r.value / r.full_scale) as f32);
        }
    }

    /// Chamber pressure as a fraction of rated: how hard the engine shakes the air.
    fn noise(&self) -> f32 {
        let r = self.driver.view().reading(Channel::ChamberPressure);
        r.and_then(|r| Some((r.value / r.rated?) as f32)).unwrap_or(0.0)
    }

    /// No test is on, so a renderer can be exchanged without a cloud disappearing in the middle of one.
    pub fn is_at_rest(&self) -> bool {
        self.is_playing() && self.driver.view().step == Step::Safe
    }

    /// The player has the controls.
    pub fn is_playing(&self) -> bool {
        matches!(self.mode, Mode::Playing | Mode::FiringItself)
    }

    pub fn view(&self) -> &View {
        self.driver.view()
    }

    pub fn caption(&self) -> Option<&Callout> {
        caption(self.driver.view())
    }

    pub fn strip(&self) -> &Strip {
        &self.strip
    }

    pub fn face(&self) -> Face {
        self.switch.face(self.driver.view())
    }

    pub fn take(&self) -> Option<&Take> {
        match &self.mode {
            Mode::Taking(take) => Some(take),
            _ => None,
        }
    }

    pub fn benchmark(&self) -> Option<&Run> {
        match &self.mode {
            Mode::Benchmark(run) => Some(run),
            _ => None,
        }
    }

    /// Notes how long the last frame took. Outside a benchmark this does nothing.
    pub fn record(&mut self, sample: Sample) {
        if let Mode::Benchmark(run) = &mut self.mode {
            run.record(sample);
        }
    }

    /// Hands over the frames of a finished benchmark, once.
    pub fn take_result(&mut self) -> Option<Vec<(usize, Sample)>> {
        let Mode::Benchmark(run) = &mut self.mode else {
            return None;
        };
        if run.stage() != Stage::Done {
            return None;
        }
        let samples = run.take_samples();
        self.mode = Mode::Playing;
        Some(samples)
    }
}

#[cfg(test)]
mod tests;
