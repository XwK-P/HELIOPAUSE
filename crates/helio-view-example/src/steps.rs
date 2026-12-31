//! The steps panel, as `base.static-fire` fills it.

use alloc::vec;
use alloc::vec::Vec;

use helio_record::{ChannelId, Phrase, RunId, Said};
use helio_view::console::{Step, StepState, Steps, Waits};

use crate::{Recording, length};

/// The line at which each step begins in the text, its name, and when it begins in a recording that ends its flame at `ends`.
fn begins(ends: f64) -> [(u32, &'static str, f64); 6] {
    [
        (39, "Set the controls", -210.0),
        (49, "Cool the pump and fill the tanks", -209.0),
        (67, "Go or no go", -55.0),
        (84, "Count down", -10.0),
        (100, "Run the engine", 0.0),
        (105, "Shut everything off", ends),
    ]
}

/// When the step that runs has begun. Nothing once the run is over.
pub fn began(recording: Recording, t: f64) -> Option<f64> {
    let ends = recording.times().flame_ends;
    let mut steps = begins(ends).into_iter().map(|(_, _, at)| at);
    steps.rfind(|at| *at <= t).filter(|_| t < ends + 4.0)
}

/// What the run waits for, and what stands in its row.
fn waits(recording: Recording, t: f64) -> Option<Waits> {
    let times = recording.times();
    let condition = |left: f64| Waits::Condition {
        sentence: Phrase::new("steps.until-filled"),
        channels: vec![ChannelId::new("oxygen.level"), ChannelId::new("alcohol.level")],
        left: Some(length(left)),
    };
    Some(match t {
        _ if t < -209.0 => Waits::Time(length(-209.0 - t)),
        _ if t < -89.0 => Waits::Time(length(-89.0 - t)),
        _ if t < times.gate_opens => condition(10_800.0 - (t + 89.0)),
        _ if t < times.go => Waits::Gate,
        _ if t < 0.0 => Waits::Time(length(-t)),
        _ if t < times.flame_ends => Waits::Time(length(recording.planned() - t)),
        _ if t < times.flame_ends + 4.0 => Waits::Time(length(times.flame_ends + 4.0 - t)),
        _ => return None,
    })
}

pub fn steps(recording: Recording, t: f64) -> Steps {
    let times = recording.times();
    let begins = begins(times.flame_ends);
    let running = begins.iter().rposition(|(_, _, at)| *at <= t).unwrap_or(0);
    let over = t >= times.flame_ends + 4.0;
    let step = |(place, (line, name, _)): (usize, &(u32, &str, f64))| Step {
        line: *line,
        name: (*name).into(),
        state: match place {
            _ if place < running || over => StepState::Done,
            _ if place == running => StepState::Running,
            _ => StepState::ToCome,
        },
    };
    let words = if over { vec![Phrase::new("steps.run-over").with("firing", Said::Count(recording.test().0))] } else { Vec::new() };
    Steps {
        run: Some(RunId(recording.test().0)),
        steps: begins.iter().enumerate().map(step).collect(),
        waits: waits(recording, t),
        stops_in: (0.0..times.flame_ends).contains(&t).then(|| length(recording.planned() - t)),
        words,
        in_hand: Vec::new(),
        dropped: None,
        no_stop: over.then(|| Phrase::new("refused.no-run")),
    }
}
