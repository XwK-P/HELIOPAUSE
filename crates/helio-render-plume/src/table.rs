//! The jet between the nozzle and the deflector as a table the renderer can look up:
//! distance down the axis, distance from the axis, chamber pressure.

use helio_packets::Plume;

use crate::glow::{Parcel, Rgb, emission, extinction};
use crate::inviscid::{Slice, Wear, march};

pub const ALONG: usize = 320;
pub const ACROSS: usize = 64;
pub const LEVELS: usize = 16;
/// Pieces the light of the free jet is summed over, one per emitter.
pub const PIECES: usize = 8;

/// Heat the unburned part of the exhaust releases in air, J per kg of exhaust, and the air it takes, kg.
/// From 80% of the oxygen that 75% alcohol needs.
const AFTERBURN_HEAT: f64 = 1.79e6;
const AFTERBURN_AIR: f64 = 0.60;
/// Share of that heat found in the average flame. Turbulence keeps fuel and air apart for a while.
const AFTERBURN_SHARE: f64 = 0.4;
/// Part of the heat of slowing down that the hot layer has already lost by mixing and radiating.
const RECOVERY_LOSS: f64 = 0.25;
/// Below this share of rated pressure the nozzle no longer runs supersonic and a slow flame comes out.
const SLOW_FLAME: f64 = 0.14;
/// Ratio of heat capacities once the gas is in the open. It crosses a diamond too fast for its chemistry
/// to keep up, so it heats and cools more than it did in the nozzle.
const FROZEN_GAMMA: f64 = 1.21;
const AIR_HEAT_CAPACITY: f64 = 1150.0;

pub struct JetTable {
    /// Emission as Rec. 709 (cd/m² per meter) and extinction (per meter), distance fastest, then radius, then level.
    pub texels: Vec<[f32; 4]>,
    /// Luminous intensity of each piece of the free jet, candela, per level.
    pub pieces: Vec<[Rgb; PIECES]>,
    /// Distance covered, m.
    pub length: f64,
    /// Radius covered at the nozzle and its growth per meter.
    pub radius: [f64; 2],
}

/// Chamber pressure over rated for a level, and back. Low pressures get more levels.
pub fn level_pressure(level: usize) -> f64 {
    let t = (level as f64 + 0.5) / LEVELS as f64;
    1.1 * t * t
}
pub fn pressure_level(chamber: f64) -> f64 {
    (chamber.max(0.0) / 1.1).sqrt()
}

impl JetTable {
    /// Works out the jet of the engine whose exhaust at rated pressure is `rated`.
    pub fn new(rated: &Plume, length: f64) -> JetTable {
        let radius = [1.5 * rated.exit_radius, 0.145];
        let mut table = JetTable { texels: Vec::with_capacity(ALONG * ACROSS * LEVELS), pieces: vec![], length, radius };
        for level in 0..LEVELS {
            let chamber = level_pressure(level);
            if chamber < SLOW_FLAME {
                let strength = chamber / SLOW_FLAME;
                table.add_level(|_, x, r| slow_flame(rated, strength, x, r));
            } else {
                let field = Field::new(rated, chamber, length);
                table.add_level(|i, _, r| field.at(i, r));
            }
        }
        table
    }

    fn add_level(&mut self, gas: impl Fn(usize, f64, f64) -> Parcel) {
        let mut pieces = [[0.0; 3]; PIECES];
        let dx = self.length / ALONG as f64;
        for j in 0..ACROSS {
            for i in 0..ALONG {
                let x = (i as f64 + 0.5) * dx;
                let dr = (self.radius[0] + self.radius[1] * x) / ACROSS as f64;
                let r = (j as f64 + 0.5) * dr;
                let parcel = gas(i, x, r);
                let glow = emission(&parcel);
                self.texels.push([glow[0] as f32, glow[1] as f32, glow[2] as f32, extinction(&parcel) as f32]);
                let volume = 2.0 * std::f64::consts::PI * r * dr * dx;
                for (sum, g) in pieces[i * PIECES / ALONG].iter_mut().zip(glow) {
                    *sum += g * volume;
                }
            }
        }
        self.pieces.push(pieces);
    }
}

/// A rich, slow flame hanging from the nozzle while the engine starts or dies away.
fn slow_flame(jet: &Plume, strength: f64, x: f64, r: f64) -> Parcel {
    let width = 0.8 * jet.exit_radius + 0.10 * x;
    let center = (1.6 * strength + 0.4) / (1.0 + (x / (2.0 + 3.0 * strength)).powi(2));
    let exhaust = (center * (-(r / width).powi(2)).exp()).min(1.0);
    let burning = 4.0 * exhaust * (1.0 - exhaust);
    Parcel { temperature: 700.0 + 1150.0 * burning.sqrt(), density: 1.0, exhaust, flame: 2.0 * burning * strength.min(1.0) }
}

/// The jet at one chamber pressure.
struct Field {
    slices: Vec<Slice>,
    jet: Plume,
    length: f64,
}

impl Field {
    fn new(rated: &Plume, chamber: f64, length: f64) -> Field {
        let mach = rated.exit_mach * (rated.gamma / FROZEN_GAMMA).sqrt();
        let jet = Plume { exit_pressure: rated.exit_pressure * chamber, exit_mach: mach, gamma: FROZEN_GAMMA, ..*rated };
        // A nozzle far below its design pressure lets go of its wall, and the jet leaves narrower.
        let hold = (jet.exit_pressure / (0.4 * jet.ambient_pressure)).min(1.0);
        let jet = Plume { separation_radius: jet.exit_radius * (0.55 + 0.45 * hold), ..jet };
        Field { slices: march(&jet, length, ALONG, Wear::JET), jet, length }
    }

    /// Gas at the middle of table column `i`, `r` from the axis.
    fn at(&self, i: usize, r: f64) -> Parcel {
        let s = &self.slices[i + 1];
        let cell = (r / s.edge * s.cells.len() as f64) as usize;
        let core = s.cells[cell.min(s.cells.len() - 1)];
        let spread = 0.004 + 0.042 * s.x;
        let exhaust = 0.5 * libm::erfc((r - s.edge) / spread);
        let lean = (1.0 - exhaust) / AFTERBURN_AIR;
        let lit = AFTERBURN_SHARE * (1.0 - (-s.x / 1.5).exp());
        let burned = exhaust.min(lean) * lit;

        let jet = &self.jet;
        let capacity = jet.gamma * jet.gas_constant / (jet.gamma - 1.0);
        let core_t = core.p / (core.rho * jet.gas_constant);
        let speed = core.u * exhaust;
        let heat = exhaust * (capacity * core_t + 0.5 * core.u * core.u) + (1.0 - exhaust) * AIR_HEAT_CAPACITY * 285.0
            + AFTERBURN_HEAT * burned - 0.5 * speed * speed
            - RECOVERY_LOSS * exhaust * (1.0 - exhaust) * core.u * core.u;
        let mixed = heat / (exhaust * capacity + (1.0 - exhaust) * AIR_HEAT_CAPACITY);
        // Above about 2,400 K heat goes into breaking molecules apart instead.
        let temperature = if mixed > 2400.0 { 2400.0 + 0.7 * (mixed - 2400.0) } else { mixed };
        let pressure = if r < s.edge { core.p } else { jet.ambient_pressure };
        let reference = 101_325.0 / 1900.0;
        // The last of the free jet piles up in front of the deflector.
        let near = ((s.x - self.length) / 0.25 + 1.0).clamp(0.0, 1.0);
        Parcel {
            temperature: temperature + 350.0 * near * near * exhaust,
            density: pressure / temperature / reference * (1.0 + 2.0 * near * near),
            exhaust,
            flame: if exhaust > 1e-4 { lit * 4.0 * exhaust * (1.0 - exhaust) } else { 0.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn rated() -> Plume {
        Plume {
            exit_radius: 0.205, separation_radius: 0.205, exit_pressure: 0.8e5, exit_temperature: 1800.0, exit_angle: 0.19, exit_mach: 2.5,
            gamma: 1.2, gas_constant: 360.0, ambient_pressure: 101_325.0, ..Default::default()
        }
    }

    #[test]
    fn every_level_is_finite_and_brightness_grows_with_pressure() {
        let t = JetTable::new(&rated(), 4.6);
        assert!(t.texels.iter().flatten().all(|v| v.is_finite() && *v >= 0.0));
        let last: Vec<f64> = t.pieces.iter().map(|p| p.iter().map(|c| c[1]).sum()).collect();
        assert!(last[LEVELS - 1] > last[LEVELS / 2] && last[LEVELS / 2] > last[0], "{last:?}");
    }

    #[test]
    fn gaps_between_diamonds_are_dim() {
        let t = JetTable::new(&rated(), 4.6);
        let level = 14;
        let axis: Vec<f32> = (0..ALONG * 3 / 4).map(|i| t.texels[level * ALONG * ACROSS + i][1]).collect();
        let (low, high) = axis[20..].iter().fold((f32::MAX, 0.0f32), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(high > 15.0 * low, "{low} {high}");
    }
}
