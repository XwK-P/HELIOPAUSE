//! Sound in the open air: distance, direction, absorption and the ground.

use crate::cue::Cue;
use crate::dsp::{Block, OnePole, from_db, smoothstep};

pub type V3 = [f32; 3];

/// Where things are on the stand. The same numbers as `StandLayout` in helio-shape.
pub mod site {
    use super::V3;
    pub const NOZZLE: V3 = [0.0, 6.32, 0.0];
    pub const BUCKET_EXIT: V3 = [2.6, 0.9, 0.0];
    pub const PUMPS: V3 = [0.3, 8.6, 0.4];
    pub const VENT: V3 = [1.2, 17.0, 0.6];
}

/// The listener and the air around them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub position: V3,
    pub right: V3,
    pub indoors: f32,
    pub sound_speed: f32,
    /// Air pressure in atmospheres. All sound fades with it, and vacuum is silent.
    pub pressure: f32,
    pub temperature: f32,
    pub humidity: f32,
    pub wind: f32,
}

/// How one source reaches the listener.
#[derive(Clone, Copy, Debug, Default)]
pub struct Path {
    /// Pressure at each ear for 1 Pa at 1 m.
    pub left: f32,
    pub right: f32,
}

/// Half the distance between the two microphones, m. Wide, as film sound recordists place them.
const HALF_SPACING: f32 = 0.55;
/// Ratio by which pressure speeds a wave up: 1 + (1.4 - 1) / 2.
pub const STEEPENING: f32 = 1.2;
/// The most that one microphone may lag the middle, m, so that the two still add up in mono.
const MOST_LAG: f32 = 0.15;

impl Place {
    pub fn new(cue: &Cue) -> Self {
        let kelvin = cue.temperature.max(150.0);
        Place {
            position: [cue.x, cue.y, cue.z],
            right: [cue.right_x, cue.right_y, cue.right_z],
            indoors: cue.indoors,
            sound_speed: 20.047 * kelvin.sqrt(),
            pressure: cue.pressure,
            temperature: kelvin,
            humidity: cue.humidity,
            wind: cue.wind,
        }
    }

    pub fn path(&self, source: V3) -> Path {
        let away = subtract(source, self.position);
        let distance = length(away).max(1.5);
        let (left, right) = self.balance(source);
        Path { left: left / distance, right: right / distance }
    }

    /// Loudness at the left and right ear for a source's direction.
    pub fn balance(&self, source: V3) -> (f32, f32) {
        let away = subtract(source, self.position);
        let side = 0.55 * (dot(away, self.right) / length(away).max(1.5)).clamp(-1.0, 1.0);
        ((1.0 - side).sqrt(), (1.0 + side).sqrt())
    }

    /// Part of a small source's pressure that is left once steel, earth walls and the ground have
    /// hidden it. Far away, valves and pumps fade faster than open air alone would have it.
    pub fn shelter(&self, source: V3) -> f32 {
        const HIDDEN_BEYOND: f32 = 300.0;
        1.0 / (1.0 + (self.distance(source) / HIDDEN_BEYOND).powi(2))
    }

    pub fn distance(&self, source: V3) -> f32 {
        length(subtract(source, self.position))
    }

    pub fn delay(&self, source: V3) -> f32 {
        self.distance(source) / self.sound_speed
    }

    /// Extra distance to the left and right microphone, m, compared with the point between them.
    pub fn ear_offsets(&self, source: V3) -> [f32; 2] {
        let from = |half: f32| {
            let ear = std::array::from_fn(|i| self.position[i] + half * self.right[i]);
            MOST_LAG * ((length(subtract(source, ear)) - self.distance(source)) / MOST_LAG).tanh()
        };
        [from(-HALF_SPACING), from(HALF_SPACING)]
    }

    /// How much longer the way over the ground is, m.
    pub fn ground_detour(&self, source: V3) -> f32 {
        self.distance([source[0], -source[1], source[2]]) - self.distance(source)
    }

    /// Level of a sound power at 1 m in open air, Pa rms.
    pub fn pressure_at_1m(&self, watts: f32) -> f32 {
        // Impedance of air, 415 at 15 °C and one atmosphere, falls with its density.
        (watts * 415.0 * self.pressure / (4.0 * std::f32::consts::PI)).sqrt()
    }

    /// Angle between the exhaust's direction, +x, and the way to the listener, degrees.
    pub fn angle_from_jet(&self, source: V3) -> f32 {
        let toward = subtract(self.position, source);
        (toward[0] / length(toward).max(0.1)).clamp(-1.0, 1.0).acos().to_degrees()
    }

    /// Absorption of still air, dB per meter (ISO 9613-1).
    pub fn absorption(&self, hz: f32) -> f32 {
        let (t, p) = (self.temperature / 293.15, self.pressure.max(0.01));
        let saturation = 10f32.powf(4.6151 - 6.8346 * (273.16 / self.temperature).powf(1.261));
        let water = 100.0 * self.humidity * saturation / p;
        let oxygen = p * (24.0 + 4.04e4 * water * (0.02 + water) / (0.391 + water));
        let nitrogen = p / t.sqrt() * (9.0 + 280.0 * water * (-4.170 * (t.powf(-1.0 / 3.0) - 1.0)).exp());
        let square = hz * hz;
        let oxygen = 0.01275 * (-2239.1 / self.temperature).exp() / (oxygen + square / oxygen);
        let nitrogen = 0.1068 * (-3352.0 / self.temperature).exp() / (nitrogen + square / nitrogen);
        8.686 * square * (1.84e-11 / p * t.sqrt() + t.powf(-2.5) * (oxygen + nitrogen))
    }

    /// Air's stiffness against steepening, density times sound speed cubed, Pa/s.
    pub fn stiffness(&self) -> f32 {
        self.pressure.max(0.01) * 353.0 / self.temperature * self.sound_speed.powi(3)
    }

    /// What a length of air takes from a frequency, dB, for a wave of `push` Pa rms at 1 m.
    ///
    /// Shocks refill the high notes that air absorbs. Close by they do so faster than it can
    /// take them, and from `refilled` meters on, where the wave has thinned out, air wins.
    fn loss(&self, hz: f32, distance: f32, push: f32) -> f32 {
        let absorption = self.absorption(hz).max(1.0e-9);
        let refilled = STEEPENING * std::f32::consts::TAU * hz * push / self.stiffness() * 8.686 / absorption;
        let refilled = refilled.max(1.0e-5 * distance);
        absorption * (distance - refilled * (distance / refilled).ln_1p()).max(0.0)
    }

    /// The frequency that loses `loss` dB over a distance.
    fn frequency_losing(&self, loss: f32, distance: f32, push: f32) -> f32 {
        let (mut low, mut high) = (40.0f32, 40_000.0f32);
        for _ in 0..12 {
            let middle = (low * high).sqrt();
            if self.loss(middle, distance, push) < loss { low = middle } else { high = middle }
        }
        (low * high).sqrt()
    }
}

/// How the exhaust favors some directions, as a factor on pressure. Low notes leave closest to
/// the exhaust's own direction, high notes farther out, and little goes backward.
pub fn directivity(degrees: f32, favorite: f32) -> f32 {
    let off = (degrees - favorite) / 32.0;
    let lobe = 5.0 * (-off * off).exp();
    let behind = 6.0 * smoothstep(90.0, 175.0, degrees);
    from_db(lobe - behind - 1.0)
}

/// What a length of air takes from a stereo sound.
#[derive(Clone, Copy, Debug)]
pub struct AirFilter {
    left: [OnePole; 3],
    right: [OnePole; 3],
    distance: f32,
    push: f32,
    rate: f32,
}

impl AirFilter {
    pub fn new(rate: f32) -> Self {
        let open = OnePole::new(0.4 * rate, rate);
        AirFilter { left: [open; 3], right: [open; 3], distance: -1.0, push: 0.0, rate }
    }

    /// `push` is the pressure at 1 m of a sound loud enough to form shocks, Pa rms, or 0.
    pub fn tune(&mut self, place: &Place, distance: f32, push: f32) {
        if (distance - self.distance).abs() < 0.01 * distance && (push - self.push).abs() <= 0.01 * push {
            return;
        }
        self.distance = distance;
        self.push = push;
        // Three gentle filters that lose 3 dB each where the air has taken 9 dB.
        let hz = place.frequency_losing(9.0, distance, push).min(0.45 * self.rate);
        for pole in self.left.iter_mut().chain(&mut self.right) {
            pole.tune(hz, self.rate);
        }
    }

    pub fn apply(&mut self, left: &mut Block, right: &mut Block) {
        for (block, poles) in [(left, &mut self.left), (right, &mut self.right)] {
            for sample in block {
                *sample = poles.iter_mut().fold(*sample, |x, pole| pole.low(x));
            }
        }
    }
}

fn subtract(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standard_air() -> Place {
        Place { temperature: 293.15, humidity: 0.5, pressure: 1.0, sound_speed: 343.2, right: [1.0, 0.0, 0.0], ..Place::default() }
    }

    #[test]
    fn absorption_matches_iso_9613_table() {
        // 20 °C, 50% humidity, dB per km.
        for (hz, expected) in [(250.0, 1.3), (1_000.0, 4.7), (4_000.0, 29.5), (8_000.0, 105.0)] {
            let db = 1_000.0 * standard_air().absorption(hz);
            assert!((db / expected - 1.0).abs() < 0.08, "{hz} Hz: {db} dB/km");
        }
    }

    #[test]
    fn half_a_megawatt_is_131_db_at_60_m() {
        // L_W 177 dB less 46.6 dB of spreading. The ground adds its 3 dB later.
        let pressure = standard_air().pressure_at_1m(5.0e5) / 60.0;
        let level = 20.0 * (pressure / 2.0e-5).log10();
        assert!((level - 130.6).abs() < 0.3, "{level}");
    }

    #[test]
    fn sources_on_the_right_sound_from_the_right() {
        let path = standard_air().path([30.0, 0.0, 0.0]);
        assert!(path.right > 1.5 * path.left);
        let [left, right] = standard_air().ear_offsets([30.0, 0.0, 0.0]);
        assert!(left > 0.14 && right < -0.14);
    }
}
