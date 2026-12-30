//! Runs the core for the programs that show it (docs/tech/01, section 3).
//!
//! The clock follows real time in 10 ms steps. The picture is one step behind, so a command given
//! now can still take hold in the next step (docs/tech/01, section 5).
//!
//! What stands at the head of this crate drives the night engine. The whole game's is in [`campaign`].

pub mod campaign;
mod file;
mod rehearsal;
mod report;

use std::sync::Arc;

use helio_core::view::Step;
use helio_core::{Command, Published, Runner, Seen, SimTime, SourceId, Stamped, View, World};
use helio_packets::Plume;
use helio_time::{GRID_TICKS, TICKS_PER_SECOND};
pub use rehearsal::{Rehearsal, rehearse};

/// After a longer pause (a sleeping computer, a dragged window) the clock doesn't try to catch up.
const LONGEST_FRAME: f64 = 0.25;

pub struct Driver {
    runner: Runner,
    sent: u64,
    /// The moment on screen, in ticks.
    shown: i64,
    published: Published,
}

impl Driver {
    pub fn new(seed: u64) -> Driver {
        let runner = Runner::new(World::night_stand(seed));
        let published = runner.publish();
        let shown = runner.world().clock.0;
        Driver { runner, sent: 0, shown, published }
    }

    /// The player's command, for the next step.
    pub fn send(&mut self, cmd: Command) {
        let at = self.runner.world().clock.plus_ticks(GRID_TICKS);
        let sent = self.runner.apply(Stamped { at, source: SourceId::PLAYER, seq: self.sent, cmd });
        debug_assert!(sent.is_ok(), "{cmd:?}: {sent:?}");
        if sent.is_ok() {
            self.sent += 1;
        }
    }

    /// Moves on by `dt` seconds of real time.
    pub fn advance(&mut self, dt: f64) {
        self.shown += (dt.clamp(0.0, LONGEST_FRAME) * TICKS_PER_SECOND as f64) as i64;
        let before = self.runner.world().clock;
        self.runner.advance(SimTime(self.shown + GRID_TICKS));
        if self.runner.world().clock != before {
            self.published = self.runner.publish();
        }
    }

    /// Runs the next test, or the one that is on, up to this moment of its clock without showing it. Gives up
    /// after ten minutes.
    pub fn skip_into_test(&mut self, seconds: f64, clock: f64) {
        start_test(&mut self.runner, &mut self.sent, seconds, |view| view.clock.is_some_and(|c| c >= clock));
        self.shown = self.runner.world().clock.0;
        self.published = self.runner.publish();
    }

    /// The engine's exhaust in steady running, which drawing prepares for.
    pub fn rated_exhaust(&self) -> Plume {
        self.runner.rated_exhaust()
    }

    pub fn view(&self) -> &Arc<View> {
        &self.published.view
    }

    /// The latest true state, dated with the exact moment on screen so that motion stays even when
    /// frames and steps don't line up.
    pub fn seen(&self) -> Seen {
        Seen { time: SimTime(self.shown), ..(*self.published.seen).clone() }
    }
}

/// Arms, fires, and from the start of the count runs on until `done`, or for ten minutes.
fn start_test(runner: &mut Runner, sent: &mut u64, seconds: f64, mut done: impl FnMut(&View) -> bool) {
    let mut view = runner.publish().view;
    let mut counting = false;
    for _ in 0..60_000 {
        let at = runner.world().clock.plus_ticks(GRID_TICKS);
        let cmd = match view.step {
            Step::Safe if view.buttons.arm.is_ok() && !counting => Some(Command::Arm { seconds }),
            Step::Armed if view.buttons.fire.is_ok() => Some(Command::Fire),
            _ => None,
        };
        if let Some(cmd) = cmd
            && runner.apply(Stamped { at, source: SourceId::PLAYER, seq: *sent, cmd }).is_ok()
        {
            *sent += 1;
        }
        runner.advance(at);
        view = runner.publish().view;
        counting |= !matches!(view.step, Step::Safe | Step::Armed);
        if counting && done(&view) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(driver: &mut Driver, seconds: f64, frames_per_second: f64) {
        for _ in 0..(seconds * frames_per_second) as u32 {
            driver.advance(1.0 / frames_per_second);
        }
    }

    #[test]
    fn frame_rate_does_not_change_the_test() {
        let hash = |fps| {
            let mut driver = Driver::new(1);
            driver.send(Command::Arm { seconds: 10.0 });
            run(&mut driver, 2.0, fps);
            driver.send(Command::Fire);
            run(&mut driver, 15.0, fps);
            // Rounding frame times to ticks loses less than a step.
            driver.runner.advance(SimTime::from_millis(17_100));
            driver.runner.hash()
        };
        assert_eq!(hash(50.0), hash(100.0));
    }

    #[test]
    fn a_command_takes_hold_in_the_next_step() {
        let mut driver = Driver::new(1);
        driver.advance(0.013);
        driver.send(Command::Arm { seconds: 10.0 });
        driver.advance(0.01);
        assert_eq!(driver.view().step, Step::Armed);
    }

    #[test]
    fn skipping_lands_inside_the_count() {
        let mut driver = Driver::new(1);
        driver.skip_into_test(14.0, -5.0);
        assert_eq!(driver.view().step, Step::Count);
        assert!((driver.view().clock.unwrap() + 5.0).abs() < 0.02);
        driver.advance(0.1);
        driver.send(Command::Shutdown);
        driver.advance(0.1);
        assert_eq!(driver.view().step, Step::Safe);
    }

    #[test]
    fn skipping_works_again_after_a_test() {
        let mut driver = Driver::new(1);
        for tests in 1..3 {
            driver.skip_into_test(3.0, -5.0);
            assert_eq!((driver.view().step, driver.view().tests), (Step::Count, tests - 1));
            run(&mut driver, 60.0, 20.0);
            assert_eq!((driver.view().step, driver.view().tests), (Step::Safe, tests));
        }
    }

    #[test]
    fn a_long_pause_is_not_caught_up() {
        let mut driver = Driver::new(1);
        driver.advance(60.0);
        assert!(driver.seen().time.seconds() < 0.3);
    }
}
