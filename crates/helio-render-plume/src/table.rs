//! The jet between the nozzle and the deflector as a table the renderer can look up:
//! distance down the axis, distance from the axis, chamber pressure.

use helio_packets::Plume;

use crate::glow::{Parcel, Rgb, emission, extinction, lines_open, sodium_column, soot_share};
use crate::inviscid::{Slice, Wear, march};

pub const ALONG: usize = 320;
pub const ACROSS: usize = 64;
pub const LEVELS: usize = 16;
/// Pieces the light of the free jet is summed over, one per emitter.
pub const PIECES: usize = 8;

/// Mean temperature of exhaust mixed with air and burning in it, by exhaust share in tenths, K (PRP-M22).
const MIXED: [f64; 11] = [288.0, 999.0, 1536.0, 1938.0, 2195.0, 2330.0, 2363.0, 2396.0, 2435.0, 2396.0, 2278.0];
/// Below this share of rated pressure the nozzle no longer runs supersonic and a slow flame comes out.
const SLOW_FLAME: f64 = 0.14;
/// A smoky flame gives off heat fast and burns this much colder, K, with this many times the soot. The two
/// leave its light alone and turn it orange. Tuned by judgment.
const SMOKY_COLDER: f64 = 900.0;
const SMOKY_THICKER: f64 = 25.0;
/// How much colder still a rich jet burns, and a slow flame while it is nearly a jet, K. With these the light grows step
/// by step where one turns into the other, and not in one leap. Tuned to FIR-V11 for PRP-M22, by the column light_jet_cd
/// of docs/simulation/reference/first-static-firing.csv.
const RICH_COLDER: f64 = 150.0;
const NEARLY_JET_COLDER: f64 = 70.0;
/// Ratio of heat capacities once the gas is in the open. It crosses a diamond in 0.1 ms, too fast for all of
/// its chemistry to keep up, so it heats and cools a little more than it did in the nozzle.
const FROZEN_GAMMA: f64 = 1.20;
const AIR_GAS_CONSTANT: f64 = 287.0;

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

/// Chamber pressure over rated at the end of the table, and the power that packs its levels toward low pressures. A look
/// between two levels blends them and smears the spots, which lie farther apart the higher the pressure. So full
/// pressure falls on the middle of a level, the 15th, and so does the brightest moment of the shutdown, on the 5th.
const TOP_PRESSURE: f64 = 1.228;
const LEVEL_POWER: f64 = 2.087;

/// Chamber pressure over rated for a level, and back.
pub fn level_pressure(level: usize) -> f64 {
    TOP_PRESSURE * ((level as f64 + 0.5) / LEVELS as f64).powf(LEVEL_POWER)
}
pub fn pressure_level(chamber: f64) -> f64 {
    (chamber.max(0.0) / TOP_PRESSURE).powf(1.0 / LEVEL_POWER)
}

impl JetTable {
    /// Works out the jet of the engine whose exhaust at rated pressure is `rated`.
    pub fn new(rated: &Plume, length: f64) -> JetTable {
        let radius = [1.5 * rated.exit_radius, 0.145];
        let mut table = JetTable { texels: Vec::with_capacity(ALONG * ACROSS * LEVELS), pieces: vec![], length, radius };
        for level in 0..LEVELS {
            let chamber = level_pressure(level);
            if chamber < SLOW_FLAME {
                table.add_level(|_, x, r| slow_flame(rated, chamber, x, r));
            } else {
                let field = Field::new(rated, chamber, length);
                table.add_level(|i, _, r| field.at(i, r));
            }
        }
        table
    }

    fn add_level(&mut self, gas: impl Fn(usize, f64, f64) -> Parcel) {
        let mut pieces = [[0.0; 3]; PIECES];
        let mut texels = vec![[0.0; 4]; ALONG * ACROSS];
        let dx = self.length / ALONG as f64;
        for i in 0..ALONG {
            let x = (i as f64 + 0.5) * dx;
            let dr = (self.radius[0] + self.radius[1] * x) / ACROSS as f64;
            let across: Vec<Parcel> = (0..ACROSS).map(|j| gas(i, x, (j as f64 + 0.5) * dr)).collect();
            // A look straight through the jet fills the sodium lines this far.
            let column = 1.6 * dr * across.iter().map(|p| p.density).sum::<f64>();
            let open = lines_open(sodium_column(column), 1.0);
            for (j, parcel) in across.into_iter().enumerate() {
                let parcel = Parcel { open, ..parcel };
                let glow = emission(&parcel);
                texels[j * ALONG + i] = [glow[0] as f32, glow[1] as f32, glow[2] as f32, extinction(&parcel) as f32];
                let volume = 2.0 * std::f64::consts::PI * (j as f64 + 0.5) * dr * dr * dx;
                for (sum, g) in pieces[i * PIECES / ALONG].iter_mut().zip(glow) {
                    *sum += g * volume;
                }
            }
        }
        self.texels.extend(texels);
        self.pieces.push(pieces);
    }
}

/// Temperature of a mixture that is `exhaust` parts from the nozzle, whose unmixed gas is at `core` kelvin.
fn mixed(exhaust: f64, core: f64) -> f64 {
    let at = (exhaust.clamp(0.0, 1.0) * 10.0).min(9.999);
    let (i, f) = (at as usize, at.fract());
    (MIXED[i] * (1.0 - f) + MIXED[i + 1] * f + exhaust * (core - MIXED[10])).max(MIXED[0])
}

/// Above about 2,450 K half of any further heat goes into breaking molecules apart.
fn dissociated(temperature: f64) -> f64 {
    temperature.min(2450.0 + 0.5 * (temperature - 2450.0))
}

/// Exhaust in a cubic meter of the mixture, kg.
fn density(exhaust: f64, temperature: f64, pressure: f64, gas_constant: f64) -> f64 {
    exhaust * pressure / ((exhaust * gas_constant + (1.0 - exhaust) * AIR_GAS_CONSTANT) * temperature)
}

/// A rich, slow flame hanging from the nozzle while the engine starts or dies away.
fn slow_flame(jet: &Plume, chamber: f64, x: f64, r: f64) -> Parcel {
    let strength = (chamber / SLOW_FLAME).min(0.62);
    let width = 0.6 * jet.exit_radius + 0.07 * x;
    let center = 1.6 * strength.sqrt() / (1.0 + (x / (1.0 + 5.0 * strength)).powi(2));
    let exhaust = (center * (-(r / width).powi(2)).exp()).min(1.0);
    let nearly_jet = ((chamber - 0.09) / (SLOW_FLAME - 0.09)).clamp(0.0, 1.0);
    let temperature = mixed(exhaust, 2290.0 - SMOKY_COLDER - NEARLY_JET_COLDER * nearly_jet);
    Parcel {
        temperature,
        density: density(exhaust, temperature, jet.ambient_pressure, jet.gas_constant),
        exhaust,
        soot: SMOKY_THICKER * soot_share(chamber),
        open: 1.0,
    }
}

/// The jet at one chamber pressure.
struct Field {
    slices: Vec<Slice>,
    /// Where air has reached the axis, m.
    core_end: f64,
    jet: Plume,
    soot: f64,
    /// Below six tenths of full pressure the mixture runs rich, and the gas is this much colder, K.
    cooler: f64,
}

impl Field {
    fn new(rated: &Plume, chamber: f64, length: f64) -> Field {
        let mach = rated.exit_mach * (rated.gamma / FROZEN_GAMMA).sqrt();
        let jet = Plume { exit_pressure: rated.exit_pressure * chamber, exit_mach: mach, gamma: FROZEN_GAMMA, ..*rated };
        // A nozzle far below its design pressure lets go of its wall, and the jet leaves narrower.
        let hold = (jet.exit_pressure / (0.3 * jet.ambient_pressure)).min(1.0);
        let jet = Plume { separation_radius: jet.exit_radius * (0.55 + 0.45 * hold), ..jet };
        let smoky = ((0.6 - chamber) / 0.45).clamp(0.0, 1.0);
        let soot = soot_share(chamber) * SMOKY_THICKER.powf(smoky);
        let slices = march(&jet, length, ALONG, Wear::JET);
        Field { core_end: core_length(&slices[0], rated.gamma), slices, jet, soot, cooler: (RICH_COLDER + SMOKY_COLDER) * smoky }
    }

    /// Gas at the middle of table column `i`, `r` from the axis.
    fn at(&self, i: usize, r: f64) -> Parcel {
        let (s, jet) = (&self.slices[i + 1], &self.jet);
        let cell = (r / s.edge * s.cells.len() as f64) as usize;
        let core = s.cells[cell.min(s.cells.len() - 1)];
        // Air eats into the jet, and the layer where they mix and burn grows with distance. The edge that throws the
        // pressure waves back moves inward through that layer, but the gas it leaves outside still counts.
        let layer = 0.004 + 0.042 * s.x;
        let outline = s.edge + Wear::JET.entrainment * s.x;
        let whole = outline * (1.0 - s.x / self.core_end).max(0.0);
        let exhaust = (-(((r - whole) / layer).max(0.0)).powi(2)).exp2();
        let temperature = mixed(exhaust, dissociated(core.p / (core.rho * jet.gas_constant)) - self.cooler);
        let pressure = if r < s.edge { core.p } else { jet.ambient_pressure };
        Parcel { temperature, density: density(exhaust, temperature, pressure, jet.gas_constant), exhaust, soot: self.soot, open: 1.0 }
    }
}

/// How far from the nozzle air has eaten through to the axis, m (PRP-M21, "Core and mixing").
fn core_length(lip: &Slice, gamma: f64) -> f64 {
    let gas = lip.cells[0];
    let mach = gas.u / (gamma * gas.p / gas.rho).sqrt();
    3.45 * 2.0 * lip.edge * (1.0 + 0.38 * mach).powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ATMOSPHERE: f64 = 101_325.0;

    /// The engine worked in docs/simulation/missions/first-static-firing.md.
    fn rated() -> Plume {
        Plume {
            exit_radius: 0.240,
            separation_radius: 0.240,
            exit_pressure: 0.767 * 101_325.0,
            exit_temperature: 2196.0,
            exit_angle: 0.0,
            exit_mach: 2.51,
            gamma: 1.171,
            gas_constant: 345.0,
            mass_flow: 44.9,
            ambient_pressure: 101_325.0,
            ..Default::default()
        }
    }

    fn candela(pieces: &[Rgb; PIECES]) -> f64 {
        pieces.iter().map(|c| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]).sum()
    }

    /// FIR-V11: 11,300 cd from the jet and its impact, of which the free jet gives 6,900, both within a fifth.
    #[test]
    fn the_free_jet_gives_the_light_the_simulation_expects() {
        let t = JetTable::new(&rated(), 4.32);
        let light = candela(&t.pieces[14]);
        assert!((5_500.0..8_300.0).contains(&light), "{light}");
    }

    /// Light while the engine starts and stops: columns pc_bar and light_jet_cd of
    /// docs/simulation/reference/first-static-firing.csv after cutoff. The model there is good to a factor of three.
    #[test]
    fn a_dying_flame_flares() {
        let t = JetTable::new(&rated(), 4.32);
        let light = |chamber: f64| {
            let at = pressure_level(chamber) * LEVELS as f64 - 0.5;
            let (i, f) = (at as usize, at.fract());
            candela(&t.pieces[i]) * (1.0 - f) + candela(&t.pieces[i + 1]) * f
        };
        for (chamber, expected) in [(0.44, 7_700.0), (0.31, 14_900.0), (0.17, 39_100.0), (0.10, 66_100.0), (0.083, 82_800.0), (0.05, 58_300.0)] {
            let ratio = light(chamber) / expected;
            assert!((0.33..3.0).contains(&ratio), "{chamber}: {:.0} cd against {expected}", light(chamber));
        }
        let flare = (4..20).map(|i| light(f64::from(i) * 0.01)).fold(0.0, f64::max);
        assert!((6.5..9.7).contains(&((flare + 90.0) / 11_300.0)), "flare {flare:.0} cd");
    }

    #[test]
    fn every_level_is_finite() {
        let t = JetTable::new(&rated(), 4.32);
        assert!(t.texels.iter().flatten().all(|v| v.is_finite() && *v >= 0.0));
    }

    /// FIR-V9: bright spots at 0.48 and 1.70 m, pressure and temperature on the axis within a tenth.
    #[test]
    fn the_axis_follows_the_simulations_flow() {
        let field = Field::new(&rated(), 1.0, 4.32);
        // The bright spots themselves are left out: a flow without mixing is sharper there than the table.
        for (x, atm, kelvin) in [(0.5, 0.77, 2197.0), (1.5, 1.16, 2337.0), (2.0, 0.94, 2267.0), (2.5, 0.69, 2168.0), (3.5, 1.26, 2369.0), (4.0, 1.17, 2342.0)] {
            let i = (x * 0.48 / 4.32 * ALONG as f64) as usize;
            let g = field.slices[i].cells[0];
            let (p, t) = (g.p / ATMOSPHERE, g.p / (g.rho * 345.0));
            assert!((p / atm - 1.0).abs() < 0.1 && (t / kelvin - 1.0).abs() < 0.1, "{x}: {p:.2} atm against {atm}, {t:.0} K against {kelvin}");
        }
    }
}
