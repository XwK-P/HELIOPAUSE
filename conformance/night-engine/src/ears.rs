//! What a listener hears of a firing, rendered without speakers.

use helio_audio::{Listener, Range, Synth};
use helio_seen::Seen;
use helio_time::{SimTime, TICKS_PER_SECOND};
use helio_ui::camera::{BUNKER, CLOSE, OBSERVATION, SHOTS};

use crate::firing::STEPS;

/// Samples a second.
pub const RATE: usize = 48_000;

/// The place of a listener who looks at the stand: position A, B in front of the bunker, or C.
fn stands(shot: usize) -> Listener {
    let pose = SHOTS[shot].pose();
    Listener { position: pose.position.to_array(), right: pose.right().to_array(), indoors: 0.0 }
}

pub fn at_a() -> Listener {
    stands(CLOSE)
}

pub fn at_b() -> Listener {
    stands(BUNKER)
}

pub fn in_the_bunker() -> Listener {
    Listener { indoors: 1.0, ..at_b() }
}

pub fn at_c() -> Listener {
    stands(OBSERVATION)
}

/// The two ears, one after the other for each sample.
#[derive(Clone)]
pub struct Sound(pub Vec<f32>);

impl Sound {
    pub fn left(&self) -> Vec<f64> {
        self.0.iter().step_by(2).map(|x| f64::from(*x)).collect()
    }

    pub fn right(&self) -> Vec<f64> {
        self.0.iter().skip(1).step_by(2).map(|x| f64::from(*x)).collect()
    }

    pub fn ears(&self) -> [Vec<f64>; 2] {
        [self.left(), self.right()]
    }
}

/// The pressure in pascals at the ears of a listener who stays where they are, through every step of `scenes`.
pub fn pressure<'a>(scenes: impl IntoIterator<Item = &'a Seen>, listener: Listener) -> Sound {
    pressure_along(scenes.into_iter().map(|seen| (seen, listener)))
}

/// The same for one who moves. The scenes follow each other step by step whatever time they carry, because to the sound a clock that
/// stands still is a pause (docs/tech/10). None of these scenes holds an event, whose moment would no longer fit.
pub fn pressure_along<'a>(scenes: impl IntoIterator<Item = (&'a Seen, Listener)>) -> Sound {
    let mut synth = Synth::new(RATE as u32);
    let mut out = Vec::new();
    for (i, (seen, listener)) in scenes.into_iter().enumerate() {
        let mut seen = seen.clone();
        seen.time = SimTime(i as i64 * TICKS_PER_SECOND / STEPS as i64);
        synth.set_scene(&seen, &listener, 1.0 / STEPS as f64);
        let start = out.len();
        out.resize(start + 2 * RATE / STEPS, 0.0);
        synth.render_pressure(&mut out[start..]);
    }
    Sound(out)
}

/// What the speakers get, 1 for the loudest that they can play. Each frame lasts `dt` seconds.
pub fn speakers(range: Range, frames: impl IntoIterator<Item = (Seen, Listener, f64)>) -> Sound {
    let mut synth = Synth::new(RATE as u32);
    synth.range = range;
    let mut out = Vec::new();
    for (seen, listener, dt) in frames {
        synth.set_scene(&seen, &listener, dt);
        let start = out.len();
        out.resize(start + 2 * (dt * RATE as f64) as usize, 0.0);
        synth.render(&mut out[start..]);
    }
    Sound(out)
}
