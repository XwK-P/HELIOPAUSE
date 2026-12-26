//! Cooling water: spray on steel, water pouring into the trench, and steam where it boils.

use crate::acoustics::{Place, site};
use crate::dsp::Stereo;
use crate::hiss::{Hiss, Texture};
use crate::timeline::Emission;

// Textures and pressures are Tuned by judgment.
const SPRAY: Texture = Texture { hz: 2_100.0, q: 0.3, grains: 400.0, grain_seconds: 0.003, grainy: 0.35, flutter_hz: 1.5, flutter: 0.08 };
const POUR: Texture = Texture { hz: 480.0, q: 0.55, grains: 38.0, grain_seconds: 0.018, grainy: 0.55, flutter_hz: 2.5, flutter: 0.15 };
const STEAM: Texture = Texture { hz: 4_300.0, q: 0.45, grains: 28.0, grain_seconds: 0.012, grainy: 0.5, flutter_hz: 3.0, flutter: 0.25 };

/// Pressures at 1 m, Pa rms: the first two at this flow of water, kg/s, the steam's on hot steel.
const FULL_FLOW: f32 = 200.0;
const SPRAY_PRESSURE: f32 = 0.9;
const POUR_PRESSURE: f32 = 0.55;
const STEAM_PRESSURE: f32 = 2.2;

pub struct Water {
    spray: Hiss,
    pour: Hiss,
    steam: Hiss,
}

impl Water {
    pub fn new(rate: f32) -> Self {
        Water { spray: Hiss::new(SPRAY, rate, 400), pour: Hiss::new(POUR, rate, 410), steam: Hiss::new(STEAM, rate, 420) }
    }

    pub fn render(&mut self, sent: &Emission, place: &Place, out: &mut Stereo) {
        let path = place.path(site::BUCKET_EXIT);
        let flow = place.pressure * (sent.deluge / FULL_FLOW).sqrt();
        self.spray.render(SPRAY_PRESSURE * flow, &path, out);
        self.pour.render(POUR_PRESSURE * flow, &path, out);
        self.steam.render(STEAM_PRESSURE * place.pressure * sent.boil, &path, out);
    }
}
