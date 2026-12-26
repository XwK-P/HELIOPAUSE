//! A light wind over open ground: the quiet that the roar is measured against.

use crate::acoustics::{Path, Place};
use crate::dsp::Stereo;
use crate::hiss::{Hiss, Texture};

// Textures are Tuned by judgment.
const WIND: Texture = Texture { hz: 340.0, q: 0.35, grains: 1.0, grain_seconds: 0.1, grainy: 0.0, flutter_hz: 0.25, flutter: 0.35 };
const SCRUB: Texture = Texture { hz: 2_300.0, q: 0.5, grains: 1.0, grain_seconds: 0.1, grainy: 0.0, flutter_hz: 0.4, flutter: 0.45 };
/// Pressure of a 3 m/s wind at the ears, Pa rms: about 34 dB. Tuned by judgment.
const WIND_PRESSURE: f32 = 1.0e-3;

pub struct Night {
    wind: Hiss,
    scrub: Hiss,
}

impl Night {
    pub fn new(rate: f32) -> Self {
        Night { wind: Hiss::new(WIND, rate, 500), scrub: Hiss::new(SCRUB, rate, 510) }
    }

    pub fn render(&mut self, place: &Place, out: &mut Stereo) {
        // Behind a door only the draft at the slit is left.
        let open = 1.0 - 0.6 * place.indoors;
        let pressure = open * place.pressure * WIND_PRESSURE * (0.3 + 0.7 * place.wind / 3.0);
        let around = Path { left: 1.0, right: 1.0 };
        self.wind.render(pressure, &around, out);
        self.scrub.render(0.4 * pressure, &around, out);
    }
}
