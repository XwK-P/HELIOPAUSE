//! What a listener hears of a scene, rendered without speakers.

use helio_audio::{Listener, Range, Synth};
use helio_seen::Seen;

/// Samples a second, unless a test says otherwise.
pub const RATE: u32 = 48_000;
/// Seconds that a picture stays on the screen, unless a test says otherwise.
pub const PICTURE: f64 = 0.01;

/// What there is to see and hear, who hears it, and for how many seconds this picture stays on the screen.
pub type Frame = (Seen, Listener, f64);

/// The pictures of a scene that lasts so many real seconds, for a listener who stays where they are. `clock` says how fast the
/// clock of the campaign runs at a real second, 1 for normal, and `scene` what there is to see at a second of that clock.
pub fn played(seconds: f64, picture: f64, listener: Listener, clock: impl Fn(f64) -> f64, scene: impl Fn(f64) -> Seen) -> Vec<Frame> {
    let mut at = 0.0;
    let count = (seconds / picture) as usize;
    let frame = |i: usize| {
        let seen = scene(at);
        at += picture * clock(i as f64 * picture);
        (seen, listener, picture)
    };
    (0..count).map(frame).collect()
}

/// The clock at its normal speed.
pub fn normal(_: f64) -> f64 {
    1.0
}

/// The two ears, one after the other for each sample.
#[derive(Clone)]
pub struct Sound {
    pub samples: Vec<f32>,
    pub rate: u32,
}

impl Sound {
    /// Both ears from one real second to another.
    pub fn between(&self, from: f64, to: f64) -> &[f32] {
        let at = |seconds: f64| 2 * (seconds * f64::from(self.rate)) as usize;
        &self.samples[at(from)..at(to)]
    }

    /// The loudest of these samples, up or down.
    pub fn loudest(&self, from: f64, to: f64) -> f64 {
        conformance_register::largest(self.between(from, to).iter().map(|x| f64::from(x.abs())))
    }

    /// What is left if another sound is taken away from this one.
    pub fn without(&self, other: &Sound) -> Sound {
        Sound { samples: self.samples.iter().zip(&other.samples).map(|(a, b)| a - b).collect(), rate: self.rate }
    }

    /// The second at which this sound first differs from another, or not a number if it never does.
    pub fn parts_from(&self, other: &Sound) -> f64 {
        let first = self.samples.iter().zip(&other.samples).position(|(a, b)| a != b);
        first.map_or(f64::NAN, |i| (i / 2) as f64 / f64::from(self.rate))
    }

    /// How many samples of the two are not the same. Not a number if one is longer, or if there is nothing to hear in one.
    pub fn differ(&self, other: &Sound) -> f64 {
        // not a limit: nothing at all to hear
        let silent = |sound: &Sound| sound.samples.iter().all(|x| *x == 0.0);
        if self.samples.len() != other.samples.len() || silent(self) || silent(other) {
            return f64::NAN;
        }
        self.samples.iter().zip(&other.samples).filter(|(a, b)| a.to_bits() != b.to_bits()).count() as f64
    }

    /// The left ear alone.
    pub fn left(&self) -> Vec<f64> {
        self.samples.iter().step_by(2).map(|x| f64::from(*x)).collect()
    }
}

/// Runs a synthesizer through pictures. `show` hands it one, and `play` fills in the samples until the next.
pub fn render(synth: &mut Synth, frames: &[Frame], mut show: impl FnMut(&mut Synth, &Frame), play: fn(&mut Synth, &mut [f32])) -> Sound {
    render_bunches(synth, frames, 1, |synth, bunch| bunch.iter().for_each(|frame| show(synth, frame)), play)
}

/// The same with so many pictures at a time, as a sound card asks for samples that last longer than a picture.
pub fn render_bunches(synth: &mut Synth, frames: &[Frame], size: usize, mut show: impl FnMut(&mut Synth, &[Frame]), play: fn(&mut Synth, &mut [f32])) -> Sound {
    let rate = synth.sample_rate();
    let (mut samples, mut until) = (Vec::new(), 0.0);
    for bunch in frames.chunks(size) {
        show(synth, bunch);
        until += bunch.iter().map(|frame| frame.2).sum::<f64>();
        let from = samples.len();
        // not a limit: a picture ends with the sample nearest to its time
        samples.resize(2 * (until * f64::from(rate)).round() as usize, 0.0);
        play(synth, &mut samples[from..]);
    }
    Sound { samples, rate }
}

/// Hands over a picture in the same thread.
pub fn show(synth: &mut Synth, (seen, listener, seconds): &Frame) {
    synth.set_scene(seen, listener, *seconds);
}

/// The pressure at the two ears, Pa.
pub fn pressure(frames: &[Frame]) -> Sound {
    pressure_at(RATE, frames)
}

pub fn pressure_at(rate: u32, frames: &[Frame]) -> Sound {
    render(&mut Synth::new(rate), frames, show, Synth::render_pressure)
}

/// What the speakers get, 1 for the loudest that they can play.
pub fn speakers(range: Range, frames: &[Frame]) -> Sound {
    let mut synth = Synth::new(RATE);
    synth.range = range;
    render(&mut synth, frames, show, Synth::render)
}
