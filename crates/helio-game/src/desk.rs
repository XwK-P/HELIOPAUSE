//! The player's desk: the running session, the settings, and what they put on the screen.

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::time::Real;
use bevy::window::PrimaryWindow;
use bevy::winit::{UpdateMode, WinitSettings};
use helio_audio::Range;
use helio_render::{Camera as Eye, QUALITIES, Quality};
use helio_session::{Controls, Session};
use helio_ui::benchmark::{MINIMUM, Pace, RECOMMENDED, Test, ULTRA};
use helio_ui::frame_times::Recent;
use helio_ui::picture_size::{HEIGHTS, USUAL_HEIGHT, fitted};

use crate::input::{self, Asked};
use crate::options::{Options, TakeChoice};
use crate::picture::{Drawn, Shown};
use crate::recording::{self, Beat, Recording};

/// The scene doesn't try to keep up below this rate, s. A benchmark that only checks whether all works takes larger steps:
/// without a graphics card a picture takes a second or two, and four hundred of them for each firing would take an hour.
const LONGEST_STEP: f32 = 0.1;
const LONGEST_CHECK: f32 = 0.5;
/// In the background (docs/tech/08, section 5), s.
const RESTING_FRAME: f32 = 1.0 / 30.0;
/// The benchmark's second column: what a picture costs at the rate that Recommended aims for. For the check the same holds.
const STEADY: Pace = Pace::Steady(60.0);
const STEADY_CHECK: Pace = Pace::Steady(1.0 / LONGEST_CHECK);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub quality: usize,
    pub height: usize,
    pub frame_rate: bool,
    pub hidden: bool,
    pub sound: bool,
    /// What it is heard on, which decides how loud and how quiet it may get.
    pub range: Range,
    pub reduced_flash: bool,
}

#[derive(Resource)]
pub struct Desk {
    pub session: Session,
    pub settings: Settings,
    pub recent: Recent,
    /// Seconds since the player last touched anything.
    pub idle: f32,
    /// How black the picture is, 0 to 1.
    pub fade: f32,
    pub slit: bool,
    /// Pictures are coming.
    pub ready: bool,
    pub options: Options,
    /// What a benchmark measures, and what it still has to.
    pub test: Test,
    pub pace: Pace,
    to_come: VecDeque<(Test, Pace)>,
    beat: Beat,
    /// The quality that the picture is drawn with. A new choice waits for the end of a test, because a new
    /// renderer starts without the cloud.
    drawn_with: usize,
}

pub struct DeskPlugin {
    pub options: Options,
}

/// Input and the simulation, before the interface looks at them.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeskSystems;

impl Plugin for DeskPlugin {
    fn build(&self, app: &mut App) {
        let desk = Desk::new(self.options.clone());
        app.insert_resource(desk.first_picture()).insert_resource(desk).init_resource::<Asked>().insert_resource(WinitSettings::continuous());
        app.add_systems(Update, (input::gather, step, input::window, pace).chain().in_set(DeskSystems));
    }
}

impl Desk {
    fn new(options: Options) -> Desk {
        let mut session = Session::new(options.seed);
        session.rig.choose(options.shot);
        session.rig.still = options.reduced_motion;
        match options.take {
            Some(choice) => session.play_take(choice == TakeChoice::StayAtC),
            None if options.benchmark => session.start_benchmark(),
            None if options.fire => session.fire_by_itself(),
            None => {}
        }
        let settings = Settings {
            quality: options.quality,
            height: USUAL_HEIGHT,
            frame_rate: true,
            hidden: options.hide,
            sound: !options.silent,
            range: Range::default(),
            reduced_flash: options.reduced_flash,
        };
        let mut to_come = firings(&options);
        let (test, pace) = to_come.pop_front().unwrap_or((MINIMUM, Pace::Free));
        let drawn_with = if options.benchmark { quality_of(test) } else { options.quality };
        let (recent, beat) = (Recent::default(), Beat::default());
        Desk { session, settings, recent, idle: 0.0, fade: 1.0, slit: false, ready: false, options, test, pace, to_come, beat, drawn_with }
    }

    /// Something to extract before the first step.
    fn first_picture(&self) -> Shown {
        Shown {
            seen: default(),
            eye: eye(self.session.rig.pose()),
            dt: 0.0,
            size: [1280, 720],
            quality: self.quality(),
            reduced_flash: self.settings.reduced_flash,
            rated: self.session.rated_exhaust(),
            scene: self.session.scene(),
            profile: false,
        }
    }

    pub fn quality_name(&self) -> &'static str {
        if self.options.quick { "Check" } else { QUALITIES[self.drawn_with].0 }
    }

    pub fn quality(&self) -> Quality {
        let mut q = if self.options.quick { Quality::CHECK } else { QUALITIES[self.drawn_with].1 };
        // Measuring only: HELIO_TRY="finest=off,rays=few,steps=96" changes Ultra.
        if self.quality_name() == "Ultra" {
            for word in std::env::var("HELIO_TRY").unwrap_or_default().split(',') {
                match word.split_once('=') {
                    Some(("finest", v)) => q.steam.finest = v == "on",
                    Some(("rays", v)) => q.steam.every_ray = v == "every",
                    Some(("steps", v)) => q.steam.march_steps = v.parse().unwrap(),
                    Some(("scale", v)) => q.steam.march_scale = v.parse().unwrap(),
                    _ => assert!(word.is_empty(), "HELIO_TRY: {word}"),
                }
            }
        }
        q
    }

    /// The quality that the player chose, if it isn't in the picture yet.
    pub fn quality_to_come(&self) -> Option<&'static str> {
        (self.settings.quality != self.drawn_with && !self.options.quick).then(|| QUALITIES[self.settings.quality].0)
    }

    /// A benchmark measures what its test says, whatever the player has chosen.
    fn choose_quality(&mut self, new_scene: bool) {
        if new_scene || self.session.is_at_rest() {
            self.drawn_with = if self.session.benchmark().is_some() { quality_of(self.test) } else { self.settings.quality };
        }
    }

    /// Goes on with the next firing of a benchmark, if there is one.
    pub fn fire_again(&mut self) -> bool {
        let Some(next) = self.to_come.pop_front() else {
            return false;
        };
        (self.test, self.pace) = next;
        self.session.start_benchmark();
        true
    }

    /// The picture's own size for a window of this many pixels.
    pub fn inside(&self, window: [u32; 2]) -> [u32; 2] {
        if let Some(size) = self.options.inside {
            return size;
        }
        if self.session.benchmark().is_some() {
            return self.test.size;
        }
        fitted(HEIGHTS[self.settings.height], window)
    }

    fn apply(&mut self, asked: &Asked) {
        let s = &mut self.settings;
        if asked.next_quality {
            s.quality = (s.quality + 1) % QUALITIES.len();
        }
        if asked.next_height {
            s.height = (s.height + 1) % HEIGHTS.len();
        }
        s.frame_rate ^= asked.frame_rate;
        s.hidden ^= asked.hide;
        s.sound ^= asked.sound;
        s.reduced_flash ^= asked.reduced_flash;
        self.session.rig.still ^= asked.reduced_motion;
        if asked.next_range {
            s.range = match s.range {
                Range::Medium => Range::Narrow,
                Range::Narrow => Range::Wide,
                Range::Wide => Range::Medium,
            };
        }
        if let Some(stay) = asked.take {
            self.session.play_take(stay);
        }
        if asked.benchmark {
            (self.test, self.pace) = (MINIMUM, Pace::Free);
            self.to_come.clear();
            self.session.start_benchmark();
        }
        if asked.stop {
            self.session.stop();
        }
    }
}

/// What a benchmark asked for on the command line measures, in this order. The free runs come first, so that nothing before
/// them has warmed the computer up more than it always has, and so that they are there if anything stops the rest.
fn firings(options: &Options) -> VecDeque<(Test, Pace)> {
    let tests: &[Test] = match (options.benchmark, options.benchmark_both, options.benchmark_ultra) {
        (_, true, true) => &[RECOMMENDED, MINIMUM, ULTRA],
        (_, true, false) => &[RECOMMENDED, MINIMUM],
        (_, false, true) => &[ULTRA],
        (true, false, false) => &[MINIMUM],
        _ => &[],
    };
    let steady = if options.quick { STEADY_CHECK } else { STEADY };
    [Pace::Free, steady].into_iter().flat_map(|pace| tests.iter().map(move |test| (*test, pace))).collect()
}

/// Its place in `QUALITIES`.
fn quality_of(test: Test) -> usize {
    QUALITIES.iter().position(|(name, _)| *name == test.quality).expect("every test names a quality that there is")
}

fn eye(pose: helio_ui::camera::Pose) -> Eye {
    Eye { position: pose.position, target: pose.target, fov: pose.fov }
}

fn step(
    mut desk: ResMut<Desk>,
    asked: Res<Asked>,
    drawn: Res<Drawn>,
    time: Res<Time<Real>>,
    window: Single<&Window, With<PrimaryWindow>>,
    recording: Res<Recording>,
    mut shown: ResMut<Shown>,
) {
    let desk = &mut *desk;
    let frame = if desk.options.save_frames.is_some() { 1.0 / recording::RATE as f32 } else { time.delta_secs() };
    desk.recent.push(frame);
    desk.idle = if asked.touched { 0.0 } else { desk.idle + frame };
    desk.apply(&asked);

    desk.choose_quality(shown.scene != desk.session.scene());
    shown.quality = desk.quality();
    shown.reduced_flash = desk.settings.reduced_flash;
    shown.scene = desk.session.scene();
    shown.profile = desk.session.benchmark().is_some();
    shown.size = desk.inside([window.physical_width(), window.physical_height()]);
    desk.ready = drawn.scene == Some(shown.scene);
    if !desk.ready || desk.options.save_frames.is_some() && recording.is_behind() {
        desk.fade = if desk.ready { desk.fade } else { 1.0 };
        shown.dt = 0.0;
        return;
    }
    let controls = if desk.session.is_playing() { asked.controls } else { Controls::default() };
    let checking = desk.options.quick && desk.session.benchmark().is_some();
    let passed = frame.min(if checking { LONGEST_CHECK } else { LONGEST_STEP });
    let step = match (desk.session.benchmark(), desk.session.take()) {
        (Some(_), _) => desk.pace.step(passed),
        (_, Some(_)) if desk.options.record.is_some() => desk.beat.step(passed),
        _ => passed,
    };
    let next = desk.session.update(&controls, step);
    shown.seen = next.seen;
    shown.eye = eye(next.pose);
    shown.dt = next.dt;
    desk.fade = next.fade;
    desk.slit = next.slit;
}

/// Behind other windows the game takes it easy, unless someone waits for what it makes.
fn pace(desk: Res<Desk>, mut settings: ResMut<WinitSettings>) {
    let busy = desk.session.benchmark().is_some() || desk.options.recorded().is_some();
    let wanted = if busy { UpdateMode::Continuous } else { UpdateMode::reactive_low_power(std::time::Duration::from_secs_f32(RESTING_FRAME)) };
    if settings.unfocused_mode != wanted {
        settings.unfocused_mode = wanted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_benchmark_draws_what_its_test_says() {
        let options = |line: &str| Options::parse(line.split_whitespace().map(str::to_owned)).unwrap();
        let mut desk = Desk::new(options("--benchmark-both --quality high"));
        let mut seen = vec![];
        loop {
            desk.choose_quality(true);
            seen.push((desk.quality_name(), desk.inside([800, 600]), desk.pace));
            if !desk.fire_again() {
                break;
            }
        }
        let (recommended, minimum) = (("Recommended", [2560, 1440]), ("Minimum", [1920, 1080]));
        let all = [(recommended, Pace::Free), (minimum, Pace::Free), (recommended, STEADY), (minimum, STEADY)];
        assert_eq!(seen, all.map(|((name, size), pace)| (name, size, pace)));

        let mut desk = Desk::new(options("--benchmark"));
        assert_eq!((desk.quality_name(), desk.pace), ("Minimum", Pace::Free));
        let ultra = |line: &str| firings(&options(line)).into_iter().map(|(test, _)| QUALITIES[quality_of(test)].0).collect::<Vec<_>>();
        assert_eq!(ultra("--benchmark-ultra"), ["Ultra"; 2]);
        assert_eq!(ultra("--benchmark-ultra --benchmark-both"), ["Recommended", "Minimum", "Ultra"].repeat(2));
        // One that is asked for in the menu is a single firing.
        let mut asked = Asked::default();
        asked.benchmark = true;
        desk.apply(&asked);
        assert!(desk.session.benchmark().is_some() && !desk.fire_again());
    }

    #[test]
    fn a_new_quality_waits_for_the_end_of_the_test() {
        let mut desk = Desk::new(Options::default());
        let ask = |what: fn(&mut Asked)| {
            let mut asked = Asked::default();
            what(&mut asked);
            asked
        };
        desk.apply(&ask(|a| a.next_quality = true));
        desk.choose_quality(false);
        assert_eq!((desk.quality_name(), desk.quality_to_come()), (QUALITIES[1].0, None));

        desk.apply(&ask(|a| a.benchmark = true));
        desk.choose_quality(true);
        assert_eq!((desk.quality_name(), desk.quality_to_come()), (QUALITIES[0].0, Some(QUALITIES[1].0)));

        desk.apply(&ask(|a| a.stop = true));
        while desk.session.is_at_rest() {
            desk.session.update(&Controls { switch: true, ..default() }, 0.05);
        }
        desk.choose_quality(false);
        assert_eq!(desk.quality_to_come(), Some(QUALITIES[1].0), "not in the middle of a test");
    }
}
