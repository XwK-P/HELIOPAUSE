//! Sound returning from the few large surfaces around the stand, each at its true delay.
//!
//! There is no reverberation in the open. A steady roar's echo is noise that starts and stops
//! when the way there and back says, so it needs only the history of the jet's power.

use crate::acoustics::{Place, V3, directivity, site};
use crate::dsp::{Glide, Noise, OnePole, Stereo, Svf, TICK, Wander};
use crate::timeline::Timeline;

/// A surface that throws sound back.
pub struct Surface {
    middle: V3,
    /// How much it returns: pressure at 1 m from it over the pressure that meets it.
    size: f32,
    /// How far its parts lie one behind the other, m.
    depth: f32,
    /// How much longer than the original a sudden sound becomes.
    dull: f32,
}

pub const SURFACES: [Surface; 4] = [
    // The bunker's wall.
    Surface { middle: [-75.0, 1.8, 130.0], size: 6.0, depth: 4.0, dull: 1.3 },
    // A low outcrop, a ridge and a range of hills.
    Surface { middle: [-215.0, 9.0, -150.0], size: 24.0, depth: 60.0, dull: 2.5 },
    Surface { middle: [-430.0, 40.0, -610.0], size: 80.0, depth: 190.0, dull: 5.0 },
    Surface { middle: [560.0, 70.0, -1_480.0], size: 190.0, depth: 420.0, dull: 8.0 },
];

/// Parts of each surface: how deep each lies, 0 to 1, and its share of the pressure.
const PARTS: [(f32, f32); 5] = [(0.0, 0.50), (0.19, 0.62), (0.41, 0.45), (0.66, 0.33), (1.0, 0.24)];

impl Surface {
    fn way(&self, place: &Place) -> f32 {
        distance(self.middle, site::BUCKET_EXIT) + place.distance(self.middle)
    }

    /// Pressure at the listener for 1 Pa at 1 m from the stand.
    fn gain(&self, place: &Place) -> f32 {
        let back = place.distance(self.middle).max(self.size.sqrt() * 3.0);
        self.size / (distance(self.middle, site::BUCKET_EXIT) * back)
    }

    pub fn delay(&self, place: &Place) -> f32 {
        self.way(place) / place.sound_speed
    }

    /// Gains and dullness with which an event returns from here.
    pub fn event(&self, place: &Place) -> ((f32, f32), f32) {
        let gain = 0.6 * self.gain(place);
        let (left, right) = place.balance(self.middle);
        ((left * gain, right * gain), self.dull)
    }
}

fn distance(a: V3, b: V3) -> f32 {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>().sqrt()
}

struct Return {
    noises: [Noise; 2],
    floors: [Svf; 2],
    bodies: [OnePole; 2],
    tops: [OnePole; 2],
    gains: [Glide; 2],
    swells: [Wander; PARTS.len()],
}

pub struct Echo {
    returns: [Return; SURFACES.len()],
    rate: f32,
}

impl Echo {
    pub fn new(rate: f32) -> Self {
        let returns = std::array::from_fn(|i| {
            let seed = 700 + 20 * i as u32;
            Return {
                noises: [Noise::new(seed), Noise::new(seed + 1)],
                floors: [Svf::new(75.0, 0.7, rate); 2],
                bodies: [OnePole::new(210.0, rate); 2],
                tops: [OnePole::new(1_500.0, rate); 2],
                gains: [Glide::default(); 2],
                swells: std::array::from_fn(|part| Wander::new(2.5, rate, seed + 2 + part as u32)),
            }
        });
        Echo { returns, rate }
    }

    pub fn render(&mut self, timeline: &Timeline, place: &Place, out: &mut Stereo) {
        for (surface, returned) in SURFACES.iter().zip(&mut self.returns) {
            let way = surface.way(place);
            let mut square = 0.0;
            for ((depth, share), swell) in PARTS.iter().zip(&mut returned.swells) {
                let sent = timeline.read((way + 2.0 * depth * surface.depth) / place.sound_speed);
                let pressure = share * place.pressure_at_1m(sent.power) * swell.swell(0.35);
                square += pressure * pressure;
            }
            let toward = Place { position: surface.middle, ..*place };
            let angle = toward.angle_from_jet(site::BUCKET_EXIT);
            let level = square.sqrt() * surface.gain(place) * directivity(angle, 60.0);
            returned.render(level, place.balance(surface.middle), way, self.rate, out);
        }
    }
}

impl Return {
    fn render(&mut self, level: f32, (left, right): (f32, f32), way: f32, rate: f32, out: &mut Stereo) {
        // Brings the filtered noise to a deviation of 1.
        let unit = (rate / (2.0 * 170.0)).sqrt();
        self.gains[0].aim(level * unit * left);
        self.gains[1].aim(level * unit * right);
        if level < 1.0e-6 && self.gains[0].now < 1.0e-5 {
            return;
        }
        let top = (1.0e6 / way).clamp(300.0, 6_000.0);
        self.tops.iter_mut().for_each(|pole| pole.tune(top, rate));
        for i in 0..TICK {
            let (a, b) = (self.noises[0].white(), self.noises[1].white());
            for (side, out) in [&mut out.left, &mut out.right].into_iter().enumerate() {
                let noise = 0.8 * a + if side == 0 { 0.6 * b } else { -0.6 * b };
                let body = self.bodies[side].low(self.floors[side].step(noise).high);
                out[i] += self.tops[side].low(body) * self.gains[side].next();
            }
        }
    }
}
