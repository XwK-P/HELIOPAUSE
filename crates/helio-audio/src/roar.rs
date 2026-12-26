//! How loud the roar is in each band, for a listener at a distance and an angle.
//!
//! PRP-M23 of docs/simulation/02-propulsion.md, band by band. Levels are for third octaves, in dB
//! over 20 µPa. The waveform that has these levels is made in `jet`.

use crate::acoustics::{Air, Place};
use crate::dsp::{from_db, smoothstep};

/// The jet when a sound left it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sent {
    /// Sound power before the deflector takes its part, W.
    pub power: f32,
    /// Speed of the exhaust once it has reached the outside pressure, m/s. While the last of the roar fades,
    /// the speed that its gas would have if the throat were just sonic.
    pub speed: f32,
    /// Diameter of the flow where it leaves the nozzle, m.
    pub diameter: f32,
    /// 1 when the flow has left the nozzle's wall.
    pub separated: f32,
}

/// Bands whose levels steer the synthesis, an octave apart.
pub const NODES: usize = 10;

pub fn node_hz(node: usize) -> f32 {
    20.0 * (1u32 << node) as f32
}

/// Share of the sound power per unit of Strouhal number (NASA SP-8072).
const SHARE: [(f32, f32); 11] =
    [(0.002, 0.95), (0.005, 3.8), (0.01, 9.5), (0.02, 13.4), (0.05, 7.5), (0.1, 3.0), (0.2, 0.85), (0.5, 0.11), (1.0, 0.034), (2.0, 0.0095), (5.0, 0.0019)];

const ANGLES: [f32; 9] = [0.0, 30.0, 45.0, 60.0, 75.0, 90.0, 120.0, 150.0, 180.0];
/// Favor for each angle, dB, at three Strouhal numbers.
const FAVOR: [(f32, [f32; 9]); 3] = [
    (0.015, [-6.0, 0.0, 4.0, 6.0, 1.0, -5.0, -9.0, -13.0, -13.0]),
    (0.15, [-12.0, -6.0, -1.0, 4.0, 4.0, 0.0, -3.0, -10.0, -11.0]),
    (1.5, [-12.0, -6.0, -1.0, 4.0, 2.0, 1.0, -2.0, -5.0, -6.0]),
];

/// What the stand's 45° deflector takes, dB. The page counts no gain from the water.
const DEFLECTOR_DB: f32 = 3.4;
/// What the ground adds by reflection, dB.
const GROUND_DB: f32 = 3.0;
/// What unsteady separation adds to the lowest notes, dB.
const SEPARATION_DB: f32 = 5.0;
/// A third octave as a fraction of its middle frequency.
const BAND: f32 = 0.231;

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Share of the power per unit of Strouhal number, a straight line between logarithms.
fn share(strouhal: f32) -> f32 {
    let above = SHARE[1..SHARE.len() - 1].iter().position(|entry| strouhal < entry.0).unwrap_or(SHARE.len() - 2);
    let ((x0, y0), (x1, y1)) = (SHARE[above], SHARE[above + 1]);
    y0 * (y1 / y0).powf((strouhal / x0).ln() / (x1 / x0).ln())
}

/// How the jet favors a direction, dB. `angle` is in degrees from where the exhaust finally flows.
fn favor(strouhal: f32, angle: f32) -> f32 {
    let above = ANGLES[1..ANGLES.len() - 1].iter().position(|a| angle < *a).unwrap_or(ANGLES.len() - 2);
    let t = ((angle - ANGLES[above]) / (ANGLES[above + 1] - ANGLES[above])).clamp(0.0, 1.0);
    let row = |i: usize| mix(FAVOR[i].1[above], FAVOR[i].1[above + 1], t);
    let decades = (strouhal / FAVOR[0].0).log10().clamp(0.0, 2.0);
    if decades < 1.0 { mix(row(0), row(1), decades) } else { mix(row(1), row(2), decades - 1.0) }
}

/// Favor of the loudest notes, less what the deflector takes, as a factor on pressure.
pub fn overall_favor(angle: f32) -> f32 {
    from_db(favor(0.03, angle) - DEFLECTOR_DB)
}

/// The same for sound that has left in every direction.
pub fn spread_favor() -> f32 {
    from_db(-DEFLECTOR_DB)
}

/// Level at 1 m of the band around `hz`, dB, before air absorbs any of it.
fn source_level(jet: &Sent, hz: f32, angle: f32) -> f32 {
    let strouhal = (hz * jet.diameter / jet.speed).clamp(1.0e-5, 1.0e3);
    let power = jet.power.max(1.0e-12) * BAND * strouhal * share(strouhal) * 1.0e12;
    let torn = SEPARATION_DB * jet.separated * (1.0 - smoothstep(0.017, 0.024, strouhal));
    10.0 * power.log10() + favor(strouhal, angle) + torn + GROUND_DB - DEFLECTOR_DB - 10.992
}

/// Level of each node's band at the listener, dB.
pub fn levels(jet: &Sent, place: &Place, distance: f32, angle: f32) -> [f32; NODES] {
    let air = Air::new(place);
    let nearer = 10.0 * (place.pressure.max(1.0e-20) / (distance * distance)).log10();
    let full: [f32; NODES] = std::array::from_fn(|i| source_level(jet, node_hz(i), angle) + nearer);
    let absorbed: [f32; NODES] = std::array::from_fn(|i| full[i] - air.absorption(node_hz(i)) * distance);
    let (peak, top) = loudest(&absorbed);
    // Loud waves steepen and refill the high notes that air absorbs, down to a floor.
    std::array::from_fn(|i| {
        let above = (i as f32 - peak).max(0.0);
        let floor = top - 3.01 * above - 6.0;
        if above > 0.0 { absorbed[i].max(floor).min(full[i]) } else { absorbed[i] }
    })
}

/// Place, counted in nodes, and level of the loudest band: the top of a parabola through the
/// three highest nodes, so that it moves without jumps.
fn loudest(levels: &[f32; NODES]) -> (f32, f32) {
    let highest = (1..NODES - 1).max_by(|a, b| levels[*a].total_cmp(&levels[*b])).unwrap_or(1);
    let [left, middle, right] = [levels[highest - 1], levels[highest], levels[highest + 1]];
    let bend = (left - 2.0 * middle + right).min(-1.0e-3);
    let shift = (0.5 * (left - right) / bend).clamp(-0.5, 0.5);
    (highest as f32 + shift, middle - 0.25 * (left - right) * shift)
}

/// Skewness of the pressure's rate of change that the crackle should have: 3 is continuous
/// crackle, 9 is intense. `angle` is in degrees from the exhaust's direction.
pub fn crackle(speed: f32, sound_speed: f32, angle: f32) -> f32 {
    let toward = (-((angle - 65.0) / 25.0).powi(2)).exp();
    10.0 * toward * (0.5 * (0.7 * speed / sound_speed - 1.0)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rated() -> Sent {
        Sent { power: 0.0025 * 93.0e3 * 2_275.0, speed: 2_275.0, diameter: 0.48, separated: 0.0 }
    }

    fn air() -> Place {
        Place { temperature: 288.15, humidity: 0.6, pressure: 1.0, sound_speed: 340.3, ..Place::default() }
    }

    /// The page's tables at the nodes (first-static-firing.md, section 4).
    #[test]
    fn levels_match_the_pages_tables() {
        let table = [
            (60.0, 60.0, [111.0, 118.0, 123.0, 124.0, 124.0, 121.0, 118.0, 114.0, 110.0, 101.0]),
            (150.0, 120.0, [88.0, 95.0, 100.0, 104.0, 106.0, 106.0, 103.0, 99.0, 92.0, 87.0]),
            (1_000.0, 75.0, [82.0, 89.0, 94.0, 96.0, 96.0, 94.0, 88.0, 81.0, 78.0, 75.0]),
        ];
        for (distance, angle, expected) in table {
            let levels = levels(&rated(), &air(), distance, angle);
            for (i, (level, expected)) in levels.iter().zip(expected).enumerate() {
                assert!((level - expected).abs() < 1.1, "{distance} m, {} Hz: {level:.1} dB, page {expected}", node_hz(i));
            }
        }
    }

    #[test]
    fn crackle_matches_the_page() {
        let at = |speed, angle| crackle(speed, 340.3, angle);
        assert!((at(2_275.0, 60.0) - 9.6).abs() < 0.05);
        assert!((at(2_275.0, 75.0) - 8.5).abs() < 0.05);
        assert!((at(2_275.0, 120.0) - 0.1).abs() < 0.05);
        assert_eq!(at(480.0, 60.0), 0.0);
    }
}
