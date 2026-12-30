//! What is said on the control room's loop, written out. The lines come from the simulation, so
//! picture, sound and text agree (direction for the night firing, section 5.5).

use helio_view::night::{Callout, View};

/// Time to notice a line, and to read each letter of it, s.
const NOTICE: f64 = 1.8;
const PER_LETTER: f64 = 0.055;

/// The line to show now: the latest one, for as long as it takes to read.
pub fn caption(view: &View) -> Option<&Callout> {
    let line = view.callouts.last()?;
    let age = view.time.seconds() - line.at.seconds();
    (0.0..NOTICE + PER_LETTER * line.line.len() as f64).contains(&age).then_some(line)
}
