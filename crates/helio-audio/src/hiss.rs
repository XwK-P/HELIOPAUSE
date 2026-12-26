//! Broad, textured noise: gas through a valve, spray, steam, sparks, fire.

use crate::acoustics::Path;
use crate::dsp::{Glide, Noise, Stereo, Svf, TICK, Wander};

/// The sound of one kind of rushing thing.
#[derive(Clone, Copy, Debug)]
pub struct Texture {
    pub hz: f32,
    /// Narrowness of the band.
    pub q: f32,
    /// Droplets, sparks or crackles per second.
    pub grains: f32,
    pub grain_seconds: f32,
    /// 0 to 1, how much of the sound comes in grains.
    pub grainy: f32,
    /// How fast and how far it swells, Hz and nepers.
    pub flutter_hz: f32,
    pub flutter: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Hiss {
    texture: Texture,
    middle: Noise,
    side: Noise,
    chance: Noise,
    filters: [Svf; 2],
    grain: f32,
    grain_decay: f32,
    grain_mean: f32,
    flutter: Wander,
    gains: [Glide; 2],
    unit: f32,
    rate: f32,
}

impl Hiss {
    pub fn new(texture: Texture, rate: f32, seed: u32) -> Self {
        let filter = Svf::new(texture.hz, texture.q, rate);
        let grain_mean = (texture.grains * texture.grain_seconds).max(1.0e-3);
        Hiss {
            texture,
            middle: Noise::new(seed),
            side: Noise::new(seed + 1),
            chance: Noise::new(seed + 2),
            filters: [filter; 2],
            grain: 0.0,
            grain_decay: (-1.0 / (texture.grain_seconds * rate)).exp(),
            // Root mean square of exponentials that overlap as often as these do.
            grain_mean: (grain_mean + grain_mean * grain_mean).sqrt(),
            flutter: Wander::new(texture.flutter_hz, rate, seed + 3),
            gains: [Glide::default(); 2],
            unit: (rate * texture.q / (std::f32::consts::PI * texture.hz)).sqrt(),
            rate,
        }
    }

    /// Adds the sound of a source with `pressure` Pa rms at 1 m.
    pub fn render(&mut self, pressure: f32, path: &Path, out: &mut Stereo) {
        let level = pressure * self.unit * self.flutter.swell(self.texture.flutter);
        self.gains[0].aim(level * path.left);
        self.gains[1].aim(level * path.right);
        if pressure <= 0.0 && self.gains[0].now + self.gains[1].now < 1.0e-7 {
            return;
        }
        let chance = self.texture.grains / self.rate;
        let (steady, grainy) = (1.0 - self.texture.grainy, self.texture.grainy / self.grain_mean);
        for i in 0..TICK {
            self.grain *= self.grain_decay;
            if self.chance.unit() < chance {
                self.grain += self.chance.exponential();
            }
            let strength = steady + grainy * self.grain;
            let (middle, side) = (0.75 * self.middle.white(), 0.66 * self.side.white());
            let left = self.filters[0].step(strength * (middle + side)).band;
            let right = self.filters[1].step(strength * (middle - side)).band;
            out.left[i] += left * self.gains[0].next();
            out.right[i] += right * self.gains[1].next();
        }
    }
}
