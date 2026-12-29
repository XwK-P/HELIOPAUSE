//! The first engine on its stand: the hash after every hundredth of a second, and every second all numbers of its World and
//! all that is shown and heard of it.

use std::fmt::Debug;
use std::path::Path;

use helio_core::{Command, Runner, SimTime, SourceId, Stamped, World};

use crate::flights::Job;
use crate::machine::run;
use crate::sheet::Answer;

/// Each has other small faults of its engine and of its instruments.
struct Firing {
    name: &'static str,
    seed: u64,
    /// Milliseconds from the start of the simulation, and what the player does then.
    orders: &'static [(i64, Command)],
    seconds: i64,
}

const FIRINGS: [Firing; 3] = [
    Firing {
        name: "the first static firing",
        seed: 1,
        orders: &[(1000, Command::Arm { seconds: 14.0 }), (6000, Command::Fire)],
        // Until 15 s after the end, as `helio run first-static-firing` does it.
        seconds: 45,
    },
    Firing { name: "a long firing of another engine", seed: 20_271, orders: &[(500, Command::Arm { seconds: 50.0 }), (900, Command::Fire)], seconds: 76 },
    Firing {
        name: "a firing that is cut off",
        seed: 4,
        orders: &[
            (1000, Command::Arm { seconds: 30.0 }),
            (2000, Command::SetFloodlights(0.3)),
            (3000, Command::SetDeluge(true)),
            (4000, Command::Fire),
            // At first while the pressure still rises.
            (14_600, Command::Shutdown),
            (30_000, Command::Arm { seconds: 5.0 }),
            (31_000, Command::Fire),
            (43_210, Command::Shutdown),
        ],
        seconds: 60,
    },
];

impl Firing {
    fn fire(&self) -> Result<Vec<Answer>, String> {
        let mut runner = Runner::new(World::night_stand(self.seed));
        for (seq, (ms, cmd)) in self.orders.iter().enumerate() {
            let order = Stamped { at: SimTime::from_millis(*ms), source: SourceId::PLAYER, seq: seq as u64, cmd: *cmd };
            runner.apply(order).map_err(|e| format!("{}: {cmd:?} was turned away: {e:?}", self.name))?;
        }
        let mut answers = Vec::new();
        for step in 0..=self.seconds * 100 {
            runner.advance(SimTime::from_millis(10 * step));
            let moment = format!("second {}.{:02}", step / 100, step % 100);
            answers.push(Answer::new(self.name, &moment, "hash", format!("{:016x}", runner.hash().0)));
            if step % 100 == 0 {
                let numbers = parts("World", runner.world()).into_iter().chain(parts("shown", &runner.publish()));
                answers.extend(numbers.map(|(what, is)| Answer::new(self.name, &moment, &what, is)));
            }
        }
        Ok(answers)
    }
}

/// Every number and word in something, by where it stands. `Debug` writes all digits that a number needs.
fn parts(name: &str, whole: &impl Debug) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    // The names of what is open, and how many parts each had so far.
    let mut open = vec![(name.to_string(), 0)];
    for line in format!("{whole:#?}").lines().skip(1) {
        let line = line.trim().trim_end_matches(',');
        let closes = line.starts_with(['}', ']', ')']);
        if closes {
            open.pop();
        }
        let Some((_, count)) = open.last_mut() else { break };
        *count += 1;
        let (field, is) = match line.split_once(": ") {
            Some((field, is)) if field.chars().all(|c| c.is_alphanumeric() || c == '_') => (field.to_string(), is),
            _ => (count.to_string(), line),
        };
        if line.ends_with(['{', '[', '(']) {
            open.push((field, 0));
        } else if !closes {
            let place = open.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(".");
            parts.push((format!("{place}.{field}"), is.to_string()));
        }
    }
    parts
}

/// The command that anybody can repeat (docs/tech/07, section 4), and what it prints.
fn repeated(helio: &Path) -> Result<Vec<Answer>, String> {
    let lines = run(helio, &["run", "first-static-firing"], String::new())?;
    let answer = |(n, line)| Answer::new("helio run first-static-firing", "the end", &format!("line {}", n + 1), line);
    Ok(lines.into_iter().enumerate().map(answer).collect())
}

pub fn jobs(helio: &Path) -> Vec<Job> {
    let helio = helio.to_path_buf();
    let firings = FIRINGS.iter().map(|firing| -> Job { Box::new(move || firing.fire()) });
    firings.chain([Box::new(move || repeated(&helio)) as Job]).collect()
}
