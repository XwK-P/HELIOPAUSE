//! What a changing jet does to the air besides roaring.
//!
//! New gas pushes the air away as the engine starts, and leaves room for it to fall back as the
//! engine stops. The jet's own force pushes along its direction as well. While starting and
//! stopping, chamber and feed lines also pulse against each other, which is heard as a short hum.
//! PRP-M23, "Start, shutdown and rough running".

use std::f32::consts::PI;

use crate::acoustics::Place;
use crate::dsp::{Glide, OnePole, Stereo, TICK, Wander, sine};
use crate::jet::Jet;
use crate::timeline::Timeline;

/// Seconds over which the change of flow and force is measured, as on the page.
const SPAN: f32 = 0.11;
/// Rounds off the corners. Tuned by judgment.
const FOLLOW_HZ: f32 = 14.0;
/// Pressure at 1 m of a pulsing of 10% at 230 Hz and 83% of rated chamber pressure, Pa rms:
/// 134 dB at 60 m.
const CHUG: f32 = 6_000.0;
/// This engine's pulsing over the page's 10%. It is well damped, so that starts don't sing.
/// Tuned by judgment.
const CHUG_SHARE: f32 = 0.3;

pub struct Pulse {
    follow: [OnePole; 2],
    push: Glide,
    hum: Glide,
    pitch: Wander,
    phase: f32,
    rate: f32,
}

impl Pulse {
    pub fn new(rate: f32) -> Self {
        Pulse {
            follow: [OnePole::new(FOLLOW_HZ, rate / TICK as f32); 2],
            push: Glide::default(),
            hum: Glide::default(),
            pitch: Wander::new(9.0, rate, 160),
            phase: 0.0,
            rate,
        }
    }

    pub fn render(&mut self, timeline: &Timeline, place: &Place, out: &mut Stereo) {
        let distance = Jet::distance(place);
        let delay = distance / place.sound_speed;
        let (now, before) = (timeline.read(delay), timeline.read(delay + SPAN));
        let density = place.pressure * 353.0 / place.temperature;
        let gas = density * (now.outflow - before.outflow) / SPAN;
        let force = Jet::cos(place) / place.sound_speed * (now.thrust - before.thrust) / SPAN;
        // Twice the free field's, because the ground reflects all of it.
        let push = 2.0 * (gas + place.pressure * force) / (4.0 * PI * distance);
        let push = self.follow.iter_mut().fold(push, |x, pole| pole.low(x));
        self.push.aim(push);
        let chamber = now.chamber.clamp(0.05, 1.0);
        let hz = (100.0 * (chamber / 0.1).powf(0.394) * (0.05 * self.pitch.tick()).exp()).clamp(60.0, 300.0);
        self.hum.aim(CHUG * CHUG_SHARE * now.rough * chamber / 0.83 * hz / 230.0 * place.pressure / distance * std::f32::consts::SQRT_2);
        for (left, right) in out.left.iter_mut().zip(&mut out.right) {
            self.phase = (self.phase + hz / self.rate).fract();
            let sum = self.push.next() + self.hum.next() * sine(self.phase);
            *left += sum;
            *right += sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cue::Cue;

    /// Highest and lowest pressure at A, 60 m and 60 degrees from the exhaust, while an engine
    /// starts evenly in `seconds`, runs, and stops at half that speed.
    fn push(seconds: f32) -> (f32, f32) {
        let rate = 48_000.0;
        let place = Place { position: [30.0, 2.0, 52.0], temperature: 288.15, pressure: 1.0, sound_speed: 340.3, ..Place::default() };
        let (mut timeline, mut pulse) = (Timeline::new(rate), Pulse::new(rate));
        let mut heard = Vec::new();
        for tick in 0..3_000 {
            if tick % 12 == 0 {
                let t = tick as f32 / 750.0;
                let share = ((t - 0.5) / seconds).clamp(0.0, 1.0) * (1.0 - (t - 2.0) / (2.0 * seconds)).clamp(0.0, 1.0);
                // 44.9 kg/s of exhaust, 15.5 m³/kg once burned, and 93 kN.
                timeline.push(Cue { dt: 0.016, outflow: 44.9 * 15.5 * share, thrust: 93.0e3 * share, ..Cue::default() });
            }
            timeline.advance();
            let mut out = Stereo::SILENT;
            pulse.render(&timeline, &place, &mut out);
            heard.extend(out.left);
        }
        (heard.iter().fold(0.0, |a, b| a.max(*b)), heard.iter().fold(0.0, |a, b| a.min(*b)))
    }

    #[test]
    fn starting_pushes_the_air_and_stopping_pulls_it() {
        // PRP-M23: 6.6 Pa at 60 m for a start of 0.4 s.
        let (most, least) = push(0.4);
        assert!((most - 6.6).abs() < 0.2 && (least + 3.3).abs() < 0.1, "{most} Pa, {least} Pa");
    }
}
