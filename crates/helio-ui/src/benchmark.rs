//! Experiments X-03 and X-14: a fixed firing, filmed from every camera, with its frames timed.

mod report;

use helio_command::night::Command;
use helio_view::night::{Step, View};

pub use report::{Card, GoAhead, Machine, PassTime, PassTimes, Report, gather, summary};

/// What a run draws, and how fast that has to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Test {
    /// Its row in docs/tech/09.
    pub id: &'static str,
    /// Its name among the renderer's qualities.
    pub quality: &'static str,
    /// The picture is always this size inside, whatever the window.
    pub size: [u32; 2],
    /// Frames a second: the budget of docs/tech/08, section 5, and one and a half times that, the least to go ahead.
    pub goal: f64,
    pub least: f64,
}

/// For a Mac mini with an M6 and 16 GB.
pub const MINIMUM: Test = Test { id: "X-03", quality: "Minimum", size: [1920, 1080], goal: 30.0, least: 20.0 };
/// For a Windows PC with a card like an RTX 4060.
pub const RECOMMENDED: Test = Test { id: "X-14", quality: "Recommended", size: [2560, 1440], goal: 60.0, least: 40.0 };
/// For the fastest graphics cards. No experiment asks for it, so nothing waits for its result, and no part of its picture has
/// a limit.
pub const ULTRA: Test = Test { id: "Ultra", quality: "Ultra", ..RECOMMENDED };

/// How far the scene goes on from one picture to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pace {
    /// By the time that the last picture took. Some work comes so many times a second, such as moving the cloud's air. The
    /// faster the pictures, the thinner it is spread over them. X-03 and X-14 are judged by this.
    #[default]
    Free,
    /// By the same step in every picture, as if so many were shown a second. Each then has the work that it has in a game
    /// that keeps to this rate, however fast it is drawn here.
    Steady(f32),
}

impl Pace {
    /// How far the scene goes on, s, when the last picture took `passed`.
    pub fn step(self, passed: f32) -> f32 {
        match self {
            Pace::Free => passed,
            Pace::Steady(rate) => 1.0 / rate,
        }
    }
}

/// What the browser version measures at.
pub const SIZE: [u32; 2] = MINIMUM.size;
/// Length of the measured part, s.
pub const LENGTH: f32 = 40.0;
/// The engine runs from 10 s to 36 s, so that the last cameras see all the steam there will be.
pub const PLANNED_SECONDS: f64 = 26.0;
/// Frames drawn before measuring, for shaders, caches and history to settle, s.
const SETTLE: f32 = 3.0;

/// Which camera from when: idle, count, ignition, then the growing cloud from everywhere.
const CUTS: [(f32, usize); 10] = [(0.0, 0), (4.0, 4), (7.0, 5), (9.5, 0), (16.0, 4), (20.0, 5), (23.0, 6), (27.0, 3), (31.0, 1), (34.0, 2)];
/// The end, back in the first place with the cloud at its largest.
const LAST_CUT: (f32, usize) = (36.0, 0);

pub fn camera_at(t: f32) -> usize {
    if t >= LAST_CUT.0 {
        return LAST_CUT.1;
    }
    CUTS.iter().rev().find(|(from, _)| t >= *from).map_or(0, |(_, shot)| *shot)
}

/// The time of one measured frame, all in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sample {
    /// Since the frame before.
    pub frame: f32,
    /// Processor time of the frame outside our renderer: Bevy or the browser host, input, simulation, sound.
    pub host: f32,
    /// Processor time spent recording our renderer's commands.
    pub renderer: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Settling,
    Measuring,
    Done,
}

/// What the session must do this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Direction {
    pub shot: usize,
    pub command: Option<Command>,
}

/// One run. Start it with a fresh simulation, so that every run sees the same test.
#[derive(Clone, Debug, Default)]
pub struct Run {
    settled: f32,
    /// Time since the count started, s.
    time: f32,
    armed: bool,
    fired: bool,
    samples: Vec<(usize, Sample)>,
}

impl Run {
    /// `dt` is how far the scene moves this frame.
    pub fn direct(&mut self, view: &View, dt: f32) -> Direction {
        if !self.fired {
            return self.prepare(view, dt);
        }
        self.time += dt;
        Direction { shot: camera_at(self.time), command: None }
    }

    pub fn stage(&self) -> Stage {
        match self.time {
            _ if !self.fired => Stage::Settling,
            t if t < LENGTH => Stage::Measuring,
            _ => Stage::Done,
        }
    }

    /// 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.time / LENGTH).min(1.0)
    }

    fn prepare(&mut self, view: &View, dt: f32) -> Direction {
        self.settled += dt;
        let command = if !self.armed && view.buttons.arm.is_ok() {
            self.armed = true;
            Some(Command::Arm { seconds: PLANNED_SECONDS })
        } else if view.step == Step::Armed && view.buttons.fire.is_ok() && self.settled > SETTLE {
            self.fired = true;
            Some(Command::Fire)
        } else {
            None
        };
        Direction { shot: camera_at(0.0), command }
    }

    pub fn record(&mut self, sample: Sample) {
        if self.fired && self.time > 0.0 && self.time < LENGTH {
            self.samples.push((camera_at(self.time), sample));
        }
    }

    /// The camera and times of every measured frame.
    pub fn take_samples(&mut self) -> Vec<(usize, Sample)> {
        std::mem::take(&mut self.samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_camera_is_used() {
        for shot in 0..crate::camera::SHOTS.len() {
            assert!((0..400).any(|i| camera_at(i as f32 * 0.1) == shot), "{shot}");
        }
        assert_eq!(camera_at(39.0), 0);
        assert_eq!(camera_at(5.0), 4);
    }

    #[test]
    fn a_steady_pace_asks_nothing_about_the_last_picture() {
        assert_eq!([0.004, 0.09].map(|passed| Pace::Free.step(passed)), [0.004, 0.09]);
        assert_eq!([0.004, 0.09].map(|passed| Pace::Steady(60.0).step(passed)), [1.0 / 60.0; 2]);
    }
}
