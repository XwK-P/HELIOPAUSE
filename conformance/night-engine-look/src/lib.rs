//! What the look checks of the night engine firing measure with (docs/direction/scenes/night-engine-firing.md, section 8).
//! The checks themselves are in `tests/`, and those of the whole take (ART-10) in `conformance/night-engine-take` and
//! `conformance/night-engine-reduced-flash`. They have packages of their own because drawing takes minutes.

pub mod flash;
pub mod look;
pub mod screen;
pub mod shift;
pub mod take;

use conformance_views::pinned::pinned;
use conformance_views::studio::Studio;

/// Runs `measure` as the test `name` and in a program of its own. Without a software driver it calls `missing` with the reason.
pub fn check(name: &str, missing: impl FnOnce(&str), measure: impl FnOnce(&Studio)) {
    pinned(name, || match Studio::open() {
        Ok(studio) => measure(&studio),
        Err(why) => missing(&why),
    });
}
