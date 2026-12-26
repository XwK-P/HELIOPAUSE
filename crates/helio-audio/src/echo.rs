//! Sound returning from the few large surfaces around the stand, each at its true delay.
//!
//! There is no reverberation in the open. A steady roar's echo is noise that starts and stops
//! when the way there and back says, so it needs only the history of the jet's power.

use crate::acoustics::{Place, V3, site};
use crate::dsp::{Glide, Noise, OnePole, Stereo, Svf, TICK, Wander, smoothstep};
use crate::roar::{overall_favor, spread_favor};
use crate::timeline::Timeline;

/// A surface that throws sound back.
pub struct Surface {
    middle: V3,
    /// How much it returns: pressure at 1 m from it over the pressure that meets it, m.
    size: f32,
    /// How far most of its parts lie one behind the other, m.
    depth: f32,
    /// How much longer than the original a sudden sound becomes.
    dull: f32,
}

/// Only what is drawn, at its place in helio-shape. Size, depth and dullness are Tuned by judgment:
/// a flat wall returns about its area over the wavelength, a round tank about half its radius and more.
pub const SURFACES: [Surface; 2] = [
    // The bunker's wall.
    Surface { middle: [-75.0, 1.8, 130.0], size: 18.0, depth: 4.0, dull: 1.3 },
    // The water tower's tank.
    Surface { middle: [13.0, 17.7, -78.0], size: 2.5, depth: 3.0, dull: 1.2 },
];

/// Parts of each surface: how deep each lies, in units of `depth`, and its share of the pressure.
/// Tuned by judgment.
const PARTS: [(f32, f32); 8] = [(0.0, 0.50), (0.19, 0.62), (0.41, 0.45), (0.66, 0.33), (1.0, 0.22), (1.45, 0.13), (2.0, 0.07), (2.7, 0.035)];

impl Surface {
    fn way(&self, place: &Place) -> f32 {
        distance(self.middle, site::BUCKET_EXIT) + place.distance(self.middle)
    }

    /// Pressure at the listener for 1 Pa at 1 m from the stand.
    fn gain(&self, place: &Place) -> f32 {
        let back = place.distance(self.middle).max(self.size.sqrt() * 3.0);
        // Someone right at a wall hears it as part of the sound itself, not as an echo.
        let apart = smoothstep(10.0, 45.0, place.distance(self.middle));
        apart * self.size / (distance(self.middle, site::BUCKET_EXIT) * back)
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
    /// How much the two ears share.
    alike: f32,
    unit: f32,
    noises: [Noise; 2],
    floors: [Svf; 2],
    bodies: [OnePole; 2],
    tops: [OnePole; 2],
    gains: [Glide; 2],
    swells: [Wander; PARTS.len()],
}

/// Brush, rocks and uneven ground between the stand and the listener send back a little of the
/// roar from all around: part of the direct pressure per square root of a kilometer. Tuned by judgment.
const SCATTER: f32 = 0.26;
/// Extra way of the scattered sound, m, and its share. Tuned by judgment.
const SCATTER_PARTS: [(f32, f32); 5] = [(10.0, 0.6), (28.0, 0.52), (65.0, 0.42), (130.0, 0.32), (240.0, 0.22)];

pub struct Echo {
    scatter: Return,
    returns: [Return; SURFACES.len()],
    rate: f32,
}

impl Echo {
    pub fn new(rate: f32) -> Self {
        let returns = std::array::from_fn(|i| Return::new(75.0, 210.0, 0.8, 700 + 20 * i as u32, rate));
        Echo { scatter: Return::new(110.0, 480.0, 0.35, 690, rate), returns, rate }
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
            let level = square.sqrt() * surface.gain(place) * overall_favor(angle);
            returned.render(level, place.balance(surface.middle), way, self.rate, out);
        }
        self.scatter_along_the_way(timeline, place, out);
    }

    fn scatter_along_the_way(&mut self, timeline: &Timeline, place: &Place, out: &mut Stereo) {
        let straight = place.distance(site::BUCKET_EXIT).max(1.5);
        let mut square = 0.0;
        for ((extra, share), swell) in SCATTER_PARTS.iter().zip(&mut self.scatter.swells) {
            let sent = timeline.read((straight + extra) / place.sound_speed);
            let pressure = share * place.pressure_at_1m(sent.power) * swell.swell(0.25);
            square += pressure * pressure;
        }
        let part = SCATTER * (straight / 1_000.0).sqrt().min(1.2);
        let level = part * spread_favor() * square.sqrt() / straight;
        self.scatter.render(level, (1.0, 1.0), straight, self.rate, out);
    }
}

impl Return {
    fn new(floor_hz: f32, body_hz: f32, alike: f32, seed: u32, rate: f32) -> Self {
        // What is left of white noise between the two edges, 12 and 6 dB per octave steep.
        let width = std::f32::consts::FRAC_PI_2 * body_hz - 1.11 * floor_hz * (1.0 - 0.4 * floor_hz / body_hz);
        Return {
            alike,
            unit: (rate / (2.0 * width)).sqrt(),
            noises: [Noise::new(seed), Noise::new(seed + 1)],
            floors: [Svf::new(floor_hz, 0.7, rate); 2],
            bodies: [OnePole::new(body_hz, rate); 2],
            tops: [OnePole::new(1_500.0, rate); 2],
            gains: [Glide::default(); 2],
            swells: std::array::from_fn(|part| Wander::new(2.5, rate, seed + 2 + part as u32)),
        }
    }

    fn render(&mut self, level: f32, (left, right): (f32, f32), way: f32, rate: f32, out: &mut Stereo) {
        self.gains[0].aim(level * self.unit * left);
        self.gains[1].aim(level * self.unit * right);
        if level < 1.0e-6 && self.gains[0].now < 1.0e-5 {
            return;
        }
        let top = (1.0e6 / way).clamp(300.0, 6_000.0);
        self.tops.iter_mut().for_each(|pole| pole.tune(top, rate));
        let apart = (1.0 - self.alike * self.alike).sqrt();
        for i in 0..TICK {
            let (a, b) = (self.noises[0].white(), self.noises[1].white());
            for (side, out) in [&mut out.left, &mut out.right].into_iter().enumerate() {
                let noise = self.alike * a + if side == 0 { apart * b } else { -apart * b };
                let body = self.bodies[side].low(self.floors[side].step(noise).high);
                out[i] += self.tops[side].low(body) * self.gains[side].next();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use helio_shape::{EngineShape, StandLayout, build_scene};

    #[test]
    fn every_surface_is_drawn() {
        let layout = StandLayout::default();
        let (mesh, _) = build_scene(&layout, &EngineShape::default());
        for surface in &SURFACES {
            let near = mesh.vertices.iter().filter(|v| v.position[1] > 1.0 && distance(v.position, surface.middle) < 5.0).count();
            println!("{near} corners near {:?}", surface.middle);
            assert!(near > 20, "nothing stands at {:?}", surface.middle);
        }
        let bunker = layout.bunker_eye.map(|v| v as f32);
        assert!(distance(SURFACES[0].middle, bunker) < 3.0, "the bunker has moved to {bunker:?}");
    }
}
