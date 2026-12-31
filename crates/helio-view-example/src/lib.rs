//! Recordings to build an interface against before the core can play them: the first firing, a firing that loses its engine, and
//! the Bench between them. They are written by hand, so their curves have the right shapes and round numbers and are no result of
//! the simulation. **Nobody may measure anything against them.**
//!
//! Every function gives the same for the same input.
#![no_std]
extern crate alloc;

mod article;
mod bench;
mod firing;
mod page;
mod panels;
mod steps;

pub use article::{ALCOHOL, ASSEMBLY, ENGINE, NEXT_ENGINE, OXYGEN, STAND, article};
pub use bench::{bench, bench_past_a_limit};
pub use page::{Sensors, names, page_of_the_loss, trace_of_the_loss};

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_record::{Phrase, Place, Rules, Said, TestId};
use helio_time::{SimDuration, SimTime, TICKS_PER_DAY, TICKS_PER_SECOND};
use helio_view::console::{ConsoleView, Control, Kept, Panel, ResultPanel, Steps, TestState};
use helio_view::{Alert, AlertKind, Callout, ClockFace, ForClock, Given, Speaker, View};

/// Midnight at the beginning of 1951.
const FIRST_DAY: SimTime = SimTime(-35_795 * TICKS_PER_DAY / 2);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Recording {
    /// The supplied article with the supplied plan: 30 s, and nothing goes wrong.
    FirstFiring,
    /// The same with 70 s. The oxygen runs dry, the pumps race and burst after 59.1 s, and engine number 7 is lost. The steps then go on
    /// at once, while the supplied text would wait out the 70 s (docs/design/procedures/02, section 2.5).
    LostEngine,
}

/// When things happen in a recording, in seconds from the start command.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Times {
    /// The first picture.
    pub begins: f64,
    /// The panel of the gate reads go.
    pub gate_opens: f64,
    pub go: f64,
    /// The last moment with full pressure.
    pub flame_ends: f64,
    pub test_ends: f64,
    pub last_picture: f64,
}

impl Recording {
    pub const ALL: [Recording; 2] = [Recording::FirstFiring, Recording::LostEngine];

    pub fn times(self) -> Times {
        let (flame_ends, test_ends) = match self {
            Recording::FirstFiring => (30.0, 44.0),
            Recording::LostEngine => (59.1, 73.1),
        };
        Times { begins: -210.0, gate_opens: -55.0, go: -10.0, flame_ends, test_ends, last_picture: test_ends + 30.0 }
    }

    /// How long it is meant to run, s.
    pub fn planned(self) -> f64 {
        match self {
            Recording::FirstFiring => 30.0,
            Recording::LostEngine => 70.0,
        }
    }

    pub fn test(self) -> TestId {
        TestId(match self {
            Recording::FirstFiring => 1,
            Recording::LostEngine => 2,
        })
    }

    /// The start command.
    pub fn zero(self) -> SimTime {
        let days = match self {
            Recording::FirstFiring => 0,
            Recording::LostEngine => 5,
        };
        moment(FIRST_DAY, days as f64 * 86_400.0 + 210.0)
    }

    /// Everything that the Console is given at this many seconds from the start command.
    pub fn at(self, seconds: f64) -> Given {
        let now = moment(self.zero(), seconds);
        let times = self.times();
        let ended = seconds >= times.test_ends;
        let alert = ended.then(|| Alert {
            number: 1,
            at: moment(self.zero(), times.test_ends),
            kind: AlertKind::TestEnded,
            object: STAND,
            test: Some(self.test()),
            words: Phrase::new("alert.test-ended").with("engine", Said::Count(7)),
            clock: if self == Recording::LostEngine { ForClock::Holds } else { ForClock::Slows },
        });
        let view = View {
            time: now,
            rules: Rules::default(),
            alerts: alert.into_iter().collect(),
            said: self.said(seconds),
            consoles: vec![Arc::new(firing::console(self, seconds))],
            units: article::units(self, ended).into(),
            blocks: article::blocks().into(),
            ..View::default()
        };
        let holds = ended && self == Recording::LostEngine;
        let because = holds.then(|| Phrase::new("clock.waits-for-choice"));
        let clock = ClockFace { now, rate: if holds { 0.0 } else { 1.0 }, asked: 1.0, because, ..ClockFace::default() };
        Given { place: Place::Console(STAND), view: Arc::new(view), clock, names: Arc::new(names()), ..Given::default() }
    }

    /// The Console before the count, with the panel of the starting Commit. Nothing runs yet, and only the plan has Lines.
    pub fn before_the_count(self) -> Given {
        let given = self.at(self.times().begins);
        let mut view = (*given.view).clone();
        let locked = |control: &Control| Control { refused: Some(Phrase::new("refused.stand-locked")), moved: None, ..control.clone() };
        let console = ConsoleView {
            state: TestState::NoTest,
            controls: view.consoles[0].controls.iter().map(locked).collect(),
            test: None,
            zero: None,
            steps: Steps::default(),
            strips: Vec::new(),
            panel: Panel::Count(Arc::new(panels::count(self))),
            ..(*view.consoles[0]).clone()
        };
        view.consoles = vec![Arc::new(console)];
        view.said = Vec::new();
        Given { view: Arc::new(view), ..given }
    }

    /// This firing has just been kept. The panel of the next starting Commit is there already, and the Console covers it with the result
    /// until the player closes that.
    pub fn just_kept(self) -> Given {
        let ended = self.at(self.times().test_ends);
        let of = &ended.view.consoles[0];
        let result = Arc::new(ResultPanel { back: Vec::new(), kept_at: None, ..panels::result(self) });
        let kept = Kept { zero: of.zero, lines: of.lines.clone(), strips: of.strips.clone(), result };
        let ahead = self.before_the_count().view.consoles[0].clone();
        let console = ConsoleView { kept: Some(Arc::new(kept)), ..(*ahead).clone() };
        let view = View { consoles: vec![Arc::new(console)], alerts: Vec::new(), ..(*ended.view).clone() };
        let clock = ClockFace { rate: 1.0, because: None, ..ended.clock.clone() };
        Given { view: Arc::new(view), clock, ..ended }
    }

    /// The last lines of the loop.
    fn said(self, seconds: f64) -> Vec<Callout> {
        let lines = [(-209.0, "all-clear"), (-9.9, "recorders-on"), (0.4, "ignition"), (3.0, "mainstage"), (self.times().flame_ends, "shutdown")];
        let mut said = vec![];
        for (number, (at, key)) in (1..).zip(lines) {
            if at <= seconds {
                let line = Phrase::new(&alloc::format!("loop.{key}"));
                said.push(Callout { number, at: moment(self.zero(), at), speaker: Speaker::Position("test-conductor".into()), line });
            }
        }
        said
    }
}

/// So many seconds after another one.
pub fn moment(from: SimTime, seconds: f64) -> SimTime {
    from.plus(length(seconds))
}

fn length(seconds: f64) -> SimDuration {
    SimDuration((seconds * TICKS_PER_SECOND as f64) as i64)
}

#[cfg(test)]
mod tests;
