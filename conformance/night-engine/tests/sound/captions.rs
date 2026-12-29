//! AUD-11: whoever hears nothing still reads everything.

use conformance_night_engine::firing::{is_burning, is_shutting_down};
use conformance_register::{largest, report};
use helio_seen::Seen;
use helio_session::{Controls, Session, USUAL_NIGHT};

/// Seconds of one picture.
const FRAME: f32 = 1.0 / 60.0;
/// Pictures from the moment the game starts until well after its first test, 50 s.
const PICTURES: usize = 3_000;

struct Shown {
    seen: Seen,
    /// Callouts that were new in this picture, and those that had no caption with their speaker in it.
    new: usize,
    missing: usize,
    caption: String,
}

/// A whole test of the usual length, armed and fired as soon as the stand allows, from the first callout to the last.
fn test() -> Vec<Shown> {
    let mut session = Session::new(USUAL_NIGHT);
    session.fire_by_itself();
    let mut heard = 0;
    let picture = |_| {
        let seen = session.update(&Controls::default(), FRAME).seen;
        let caption = session.caption();
        let new = &session.view().callouts[heard..];
        let is_read = |said: &&_| caption == Some(*said) && !said.speaker.title().is_empty() && !said.line.is_empty();
        let read = new.iter().filter(is_read).count();
        let shown = Shown { seen, new: new.len(), missing: new.len() - read, caption: caption.map_or(String::new(), |c| c.line.clone()) };
        heard = session.view().callouts.len();
        shown
    };
    (0..PICTURES).map(picture).collect()
}

#[test]
fn captions_say_what_is_heard_and_when() {
    let frames = test();
    println!("{} callouts in {} pictures", frames.iter().map(|f| f.new).sum::<usize>(), frames.len());
    report("AUD-11", "callouts without a caption and its speaker in the same frame", frames.iter().map(|f| f.missing as f64).sum());

    let at = |frame: Option<usize>| frame.map_or(f64::NAN, |i| i as f64 * f64::from(FRAME));
    let late = |happened: &dyn Fn(&Seen) -> bool, line: &str| {
        (at(frames.iter().position(|f| f.caption == line)) - at(frames.iter().position(|f| happened(&f.seen)))).abs()
    };
    // not a limit: mainstage is defined as nine tenths of full pressure
    let is_at_mainstage = |seen: &Seen| seen.engines[0].chamber >= 0.9;
    let latest = [late(&is_burning, "Ignition."), late(&is_at_mainstage, "Mainstage."), late(&is_shutting_down, "Shutdown.")];
    println!("ignition, mainstage and shutdown are {latest:.3?} s off");
    report("AUD-11", "longest time between ignition, mainstage or shutdown and its caption", largest(latest));
}
