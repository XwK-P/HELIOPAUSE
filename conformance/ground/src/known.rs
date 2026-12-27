//! Events whose times are known, and what a probe tells about them.

use crate::probe::Event;
use crate::{SECOND, Ticks};

#[derive(Clone, Debug)]
pub struct Known {
    /// Seconds after the start.
    pub at: f64,
    pub kind: String,
    pub body: String,
}

/// The kind of each known event with its error in microseconds, and how many are missing, doubled, invented or out of order.
/// None of them may happen twice.
pub fn compare(known: &[Known], start: Ticks, told: &[Event]) -> (Vec<(String, f64)>, usize) {
    let disordered = told.windows(2).filter(|pair| pair[1].at < pair[0].at).count(); // not a limit: whether a later event comes first
    let (mut errors, mut wrong) = (Vec::new(), disordered + told.len().abs_diff(known.len()));
    for Known { at, kind, body } in known {
        let same: Vec<_> = told.iter().filter(|e| e.kind == *kind && e.body == *body).collect();
        if let [event] = same[..] {
            errors.push((kind.clone(), ((event.at - start) as f64 / SECOND as f64 - at).abs() * 1e6));
        } else {
            println!("{} times {kind} at {body}", same.len());
            wrong += 1;
        }
    }
    (errors, wrong)
}

/// How many events are told too early or not yet when the clock stands at `now`, which is not the time of any of them.
pub fn mistimed(known: &[Known], start: Ticks, now: Ticks, told: &[Event]) -> usize {
    let passed = (now - start) as f64 / SECOND as f64;
    let due = known.iter().filter(|k| k.at < passed).count(); // not a limit: which events have happened
    let ahead = told.iter().filter(|e| e.at > now).count(); // not a limit: which events lie ahead of the clock
    ahead + told.len().abs_diff(due)
}

/// Whether the craft has hit something when the clock stands at `now`.
pub fn is_hit(known: &[Known], start: Ticks, now: Ticks) -> bool {
    known.iter().any(|k| k.kind == "impact" && k.at < (now - start) as f64 / SECOND as f64) // not a limit: whether the time of the impact has passed
}
