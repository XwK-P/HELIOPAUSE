use helio_seen::Seen;

use crate::acoustics::Place;
use crate::cue::{CUE_VALUES, Cue, Listener, Range};
use crate::dsp::{Stereo, TICK};
use crate::ear::Ear;
use crate::link::SceneReceiver;
use crate::timeline::Timeline;
use crate::voice::Voice;

/// How long a cut between two places takes to cross over, s.
const CROSSFADE: f32 = 0.12;

/// The sound of the test stand for one listener.
pub struct Synth {
    timeline: Timeline,
    /// The second voice exists only to fade out of the old place after a cut.
    voices: [Box<Voice>; 2],
    active: usize,
    /// 1 when only the active voice sounds.
    fade: f32,
    cut_waits: bool,
    ear: Ear,
    ready: Stereo,
    used: usize,
    /// How loud and quiet are spread over the speakers, for [`Synth::set_scene`].
    pub range: Range,
    rate: f32,
}

impl Synth {
    /// `sample_rate` in Hz, 22,050 to 192,000.
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.clamp(22_050, 192_000) as f32;
        Synth {
            timeline: Timeline::new(rate),
            voices: [Box::new(Voice::new(rate)), Box::new(Voice::new(rate))],
            active: 0,
            fade: 1.0,
            cut_waits: false,
            ear: Ear::new(rate),
            ready: Stereo::SILENT,
            used: TICK,
            range: Range::default(),
            rate,
        }
    }

    /// Describes one video frame, when game and sound live in the same thread. `dt_until_next` is
    /// how long the frame will stay on screen, s.
    pub fn set_scene(&mut self, seen: &Seen, listener: &Listener, dt_until_next: f64) {
        self.timeline.push(Cue::new(seen, listener, self.range, dt_until_next));
    }

    /// Takes over the frames that another thread has sent. Call it at the top of the audio callback.
    pub fn receive(&mut self, link: &mut SceneReceiver) {
        while let Some(cue) = link.next() {
            self.timeline.push(cue);
        }
    }

    /// Takes over one frame made by [`crate::scene_values`].
    pub fn set_scene_values(&mut self, values: [f32; CUE_VALUES]) {
        self.timeline.push(Cue::from_array(values));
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
        self.cut_waits |= self.timeline.advance();
        let place = Place::new(&self.timeline.now);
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
