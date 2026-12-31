use std::ops::RangeInclusive;

use helio_seen::Seen;

use crate::acoustics::Place;
use crate::cue::{CUE_VALUES, Cue, Listener, Range};
use crate::dsp::{Glide, Stereo, TICK};
use crate::ear::Ear;
use crate::link::SceneReceiver;
use crate::timeline::Timeline;
use crate::voice::Voice;

/// How long a cut between two places takes to cross over, s. Tuned by judgment.
const CROSSFADE: f32 = 0.12;
/// How long all sound takes to come and go, s: at the start, between two scenes and when muted.
/// Tuned by judgment.
const FADE: f32 = 0.03;

/// The sound of the test stand for one listener.
pub struct Synth {
    timeline: Timeline,
    /// The second voice exists only to fade out of the old place after a cut.
    voices: [Box<Voice>; 2],
    active: usize,
    /// 1 when only the active voice sounds.
    fade: f32,
    cut_waits: bool,
    /// The active voice hasn't found its place in the scene yet.
    arriving: bool,
    ear: Ear,
    volume: Glide,
    ready: Stereo,
    used: usize,
    /// How loud and quiet are spread over the speakers, for [`Synth::set_scene`].
    pub range: Range,
    /// Number of the scene, for [`Synth::set_scene`]. With a new number the sound fades out, forgets
    /// everything that was still on its way, and fades in again.
    pub scene: u32,
    /// Fades all sound out, and in again when it is switched back.
    pub muted: bool,
    rate: f32,
}

impl Synth {
    /// Sample rates that it can make, Hz.
    pub const RATES: RangeInclusive<u32> = 22_050..=192_000;

    /// `sample_rate` in Hz. One outside `RATES` becomes the nearest inside: ask `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.clamp(*Self::RATES.start(), *Self::RATES.end()) as f32;
        Synth {
            timeline: Timeline::new(rate),
            voices: [Box::new(Voice::new(rate)), Box::new(Voice::new(rate))],
            active: 0,
            fade: 1.0,
            cut_waits: false,
            arriving: true,
            ear: Ear::new(rate),
            volume: Glide::ZERO,
            ready: Stereo::SILENT,
            used: TICK,
            range: Range::default(),
            scene: 0,
            muted: false,
            rate,
        }
    }

    /// Samples a second for each ear. Speakers with another rate would play all at a wrong pitch.
    pub fn sample_rate(&self) -> u32 {
        self.rate as u32
    }

    /// Describes one video frame, when game and sound live in the same thread. `dt_until_next` is
    /// how long the frame before it stayed on screen, s, which is the best guess for this one.
    pub fn set_scene(&mut self, seen: &Seen, listener: &Listener, dt_until_next: f64) {
        let cue = Cue::new(seen, listener, self.range, dt_until_next);
        self.timeline.push(Cue { scene: self.scene as f32, ..cue });
    }

    /// Takes over the frames that another thread has sent. Call it at the top of the audio callback.
    pub fn receive(&mut self, link: &mut SceneReceiver) {
        while let Some(cue) = link.next() {
            self.timeline.push(cue);
        }
    }

    /// Takes over one frame of `scene` made by [`crate::scene_values`].
    pub fn set_scene_values(&mut self, values: [f32; CUE_VALUES]) {
        self.timeline.push(Cue { scene: self.scene as f32, ..Cue::from_array(values) });
    }

    /// Fills `out` with interleaved left and right samples between -0.9 and 0.9.
    pub fn render(&mut self, out: &mut [f32]) {
        self.fill(out, true);
    }

    /// The pressure at the two ears in pascals, before the ear adapts to it. For measurements.
    pub fn render_pressure(&mut self, out: &mut [f32]) {
        self.fill(out, false);
    }

    fn fill(&mut self, out: &mut [f32], for_speakers: bool) {
        for frame in out.chunks_mut(2) {
            if self.used == TICK {
                self.tick(for_speakers);
                self.used = 0;
            }
            for (sample, block) in frame.iter_mut().zip([&self.ready.left, &self.ready.right]) {
                *sample = block[self.used];
            }
            self.used += 1;
        }
    }

    fn tick(&mut self, for_speakers: bool) {
        if self.timeline.is_over() && self.volume.now <= 0.0 {
            self.start_over();
        }
        self.cut_waits |= self.timeline.advance();
        let place = Place::new(&self.timeline.now);
        if self.arriving && self.timeline.has_begun() {
            self.arriving = false;
            self.voices[self.active].begin(&self.timeline, place);
        }
        if self.cut_waits && self.fade >= 1.0 {
            self.cut_to(place);
        } else if !self.cut_waits {
            self.voices[self.active].place = place;
        }
        self.ready = Stereo::SILENT;
        self.voices[self.active].render(&self.timeline, &mut self.ready);
        if self.fade < 1.0 {
            self.cross_over();
        }
        if for_speakers {
            self.ear.hear(&mut self.ready, self.timeline.now.window);
        }
        self.come_or_go(for_speakers);
    }

    fn come_or_go(&mut self, for_speakers: bool) {
        let heard = self.timeline.has_begun() && !self.timeline.is_over() && !self.muted;
        let step = TICK as f32 / (FADE * self.rate);
        let goal = (self.volume.now + if heard { step } else { -step }).clamp(0.0, 1.0);
        self.volume.aim(goal);
        for (left, right) in self.ready.left.iter_mut().zip(&mut self.ready.right) {
            let volume = self.volume.next();
            if for_speakers {
                *left *= volume;
                *right *= volume;
            }
        }
        // Exactly, because only a volume of 0 lets the next scene begin.
        self.volume.now = goal;
    }

    /// Makes room for the scene that waits, once nothing is heard any more. Allocates nothing.
    fn start_over(&mut self) {
        self.timeline.start_over();
        self.ear = Ear::new(self.rate);
        (self.fade, self.cut_waits, self.arriving) = (1.0, false, true);
    }

    fn cut_to(&mut self, place: Place) {
        self.cut_waits = false;
        self.active = 1 - self.active;
        self.fade = 0.0;
        self.ear.refocus();
        self.voices[self.active].begin(&self.timeline, place);
    }

    fn cross_over(&mut self) {
        let mut old = Stereo::SILENT;
        self.voices[1 - self.active].render(&self.timeline, &mut old);
        let step = 1.0 / (CROSSFADE * self.rate);
        for i in 0..TICK {
            self.fade = (self.fade + step).min(1.0);
            let quarter = self.fade * std::f32::consts::FRAC_PI_2;
            let (rising, falling) = quarter.sin_cos();
            self.ready.left[i] = rising * self.ready.left[i] + falling * old.left[i];
            self.ready.right[i] = rising * self.ready.right[i] + falling * old.right[i];
        }
    }
}
