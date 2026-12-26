//! Light given off by hot exhaust, in linear Rec. 709 and photometric units.

/// Color and strength, candela per square meter for each meter of gas looked through.
pub type Rgb = [f64; 3];

/// Peak wavelength of sodium's yellow pair, m, and the share of all sodium light each line absorbs.
const LINES: [(f64, f64); 2] = [(589.0e-9, 0.641), (589.6e-9, 0.320)];
/// Half width of the lines at 1 atm, Hz.
const LINE_WIDTH: f64 = 4.0e9;
/// The lines as Rec. 709 at a luminance of 1.
const SODIUM_COLOR: Rgb = [2.73, 0.60, -0.13];
/// How the eye sees 589.3 nm, lumens per watt.
const SODIUM_SEEN: f64 = 683.0 * 0.769;
/// Free sodium atoms per kilogram of exhaust. An impurity of the alcohol. Tuned by judgment in PRP-M22.
const SODIUM_ATOMS: f64 = 2.5e18;
/// Exhaust share at which the last fuel burns out.
const BURNED_OUT: f64 = 0.670;
/// Absorption of soot times wavelength, m² per kg of soot times m.
const SOOT_ABSORPTION: f64 = 2.58e-3;

/// A small volume of exhaust mixed with air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parcel {
    pub temperature: f64,
    /// Exhaust in it, kg/m³.
    pub density: f64,
    /// Share of the mass that came out of the nozzle.
    pub exhaust: f64,
    /// Share of the exhaust's mass that is soot.
    pub soot: f64,
    /// Share of the sodium light that gets out of the lines, from `lines_open`.
    pub open: f64,
}

/// Emission of a parcel of the alcohol engine's jet (PRP-M22). The gas itself is nearly dark. Most of the
/// light comes from traces of sodium and the rest from a little soot.
pub fn emission(p: &Parcel) -> Rgb {
    if p.temperature < 800.0 || p.density <= 0.0 {
        return [0.0; 3];
    }
    let line = SODIUM_ATOMS * p.density * p.open * line_strength(p.temperature) * thin_width(1.0);
    let soot = soot_density(p);
    let body = soot_light(p.temperature);
    std::array::from_fn(|k| (line * SODIUM_COLOR[k] + soot * body[k]).max(0.0))
}

/// Share of light lost per meter.
pub fn extinction(p: &Parcel) -> f64 {
    SOOT_ABSORPTION / 550e-9 * soot_density(p)
}

/// Soot, kg/m³. It burns away where air is plentiful.
fn soot_density(p: &Parcel) -> f64 {
    p.soot * p.density * (2.0 * p.exhaust / BURNED_OUT - 1.0).clamp(0.05, 1.0)
}

/// Share of the exhaust's mass that is soot, by chamber pressure over rated: a badly mixed flame is sooty.
pub fn soot_share(chamber: f64) -> f64 {
    let poor = ((0.5 - chamber) / 0.4).clamp(0.0, 1.0);
    2.0e-6 * 50.0f64.powf(poor)
}

/// Sodium atoms per square meter along a path of `exhaust` kg/m².
pub fn sodium_column(exhaust: f64) -> f64 {
    SODIUM_ATOMS * exhaust
}

/// How much of the sodium light of `column` atoms per square meter gets out, against a very thin layer's.
/// The narrow lines fill up, so twice the gas gives less than twice the light.
pub fn lines_open(column: f64, atmospheres: f64) -> f64 {
    line_width(column.max(1.0), atmospheres) / thin_width(column.max(1.0))
}

/// Width the sodium lines cover along `column` atoms per square meter, nm.
fn line_width(column: f64, atmospheres: f64) -> f64 {
    LINES
        .iter()
        .map(|(wave, f)| {
            let s = 2.654e-6 * f * column;
            1e9 * wave * wave / 2.998e8 * s / (1.0 + s / (4.0 * LINE_WIDTH * atmospheres)).sqrt()
        })
        .sum()
}

/// The same if the lines never filled up.
fn thin_width(column: f64) -> f64 {
    LINES.iter().map(|(wave, f)| 1e9 * wave * wave / 2.998e8 * 2.654e-6 * f * column).sum()
}

/// Luminance of a black body at the sodium lines, cd/m² per nm.
fn line_strength(kelvin: f64) -> f64 {
    planck(589.3e-9, kelvin) * 1e-9 * SODIUM_SEEN
}

/// Light per meter from 1 kg of soot per cubic meter, linear Rec. 709, cd/m².
pub fn soot_light(kelvin: f64) -> Rgb {
    static TABLE: std::sync::OnceLock<Vec<Rgb>> = std::sync::OnceLock::new();
    look_up(TABLE.get_or_init(|| tabulate(|wave| SOOT_ABSORPTION / wave)), kelvin)
}

/// Luminance of a black body, candela per square meter, as linear Rec. 709.
pub fn black_body(kelvin: f64) -> Rgb {
    static TABLE: std::sync::OnceLock<Vec<Rgb>> = std::sync::OnceLock::new();
    look_up(TABLE.get_or_init(|| tabulate(|_| 1.0)), kelvin)
}

const TABLE_STEP: f64 = 50.0;
const TABLE_FIRST: f64 = 800.0;
const TABLE_COUNT: usize = 130;

fn tabulate(emissivity: impl Fn(f64) -> f64) -> Vec<Rgb> {
    (0..TABLE_COUNT).map(|i| integrate(TABLE_FIRST + TABLE_STEP * i as f64, &emissivity)).collect()
}

fn look_up(table: &[Rgb], kelvin: f64) -> Rgb {
    let at = ((kelvin - TABLE_FIRST) / TABLE_STEP).clamp(0.0, TABLE_COUNT as f64 - 1.001);
    let (i, f) = (at as usize, at.fract());
    // Brightness is close to exponential in temperature, so blend logarithms.
    std::array::from_fn(|k| (table[i][k].ln() * (1.0 - f) + table[i + 1][k].ln() * f).exp())
}

/// Radiance of a black body, W/(m² sr) per meter of wavelength.
fn planck(meters: f64, kelvin: f64) -> f64 {
    1.191_042_97e-16 / (meters.powi(5) * ((0.014_387_77 / (meters * kelvin)).exp() - 1.0))
}

/// Color of a black body with a luminance of 1.
pub fn black_body_color(kelvin: f64) -> Rgb {
    let c = black_body(kelvin);
    let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    c.map(|v| v / y)
}

fn integrate(kelvin: f64, emissivity: &impl Fn(f64) -> f64) -> Rgb {
    let lobe = |x: f64, mean: f64, below: f64, above: f64| {
        let t = (x - mean) / if x < mean { below } else { above };
        (-0.5 * t * t).exp()
    };
    let mut xyz = [0.0f64; 3];
    // The eye's response as a sum of lobes (Wyman, Sloan and Shirley 2013).
    for nm in (380..=780).step_by(5) {
        let x = f64::from(nm);
        let scale = planck(x * 1e-9, kelvin) * emissivity(x * 1e-9) * 683.0 * 5e-9;
        xyz[0] += scale * (1.056 * lobe(x, 599.8, 37.9, 31.0) + 0.362 * lobe(x, 442.0, 16.0, 26.7) - 0.065 * lobe(x, 501.1, 20.4, 26.2));
        xyz[1] += scale * (0.821 * lobe(x, 568.8, 46.9, 40.5) + 0.286 * lobe(x, 530.9, 16.3, 31.1));
        xyz[2] += scale * (1.217 * lobe(x, 437.0, 11.8, 36.0) + 0.681 * lobe(x, 459.0, 26.0, 13.8));
    }
    let [x, y, z] = xyz;
    let floor = 1e-3 * y;
    [(3.2406 * x - 1.5372 * y - 0.4986 * z).max(floor), (-0.9689 * x + 1.8758 * y + 0.0415 * z).max(floor), (0.0557 * x - 0.2040 * y + 1.0570 * z).max(floor)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_bodies_have_their_known_luminance() {
        // Platinum at its freezing point, 2,042 K, was the old standard of light: 600,000 cd/m².
        let c = black_body(2042.0);
        let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        assert!((y / 6.0e5 - 1.0).abs() < 0.03, "{y}");
    }

    #[test]
    fn hot_bodies_run_from_orange_to_white() {
        let (warm, white) = (black_body_color(2000.0), black_body_color(6500.0));
        assert!(warm[0] > 2.0 * warm[1] && warm[1] > 4.0 * warm[2], "{warm:?}");
        assert!(white.iter().all(|v| (v - 1.0).abs() < 0.08), "{white:?}");
    }

    /// Light from the local gas, table in docs/simulation/missions/first-static-firing.md, section 4.
    #[test]
    fn soot_and_sodium_match_the_simulation_teams_table() {
        for (kelvin, soot, line) in [(1600.0, 9.4e4, 208.0), (2000.0, 2.1e6, 4410.0), (2400.0, 16.7e6, 33_700.0), (3000.0, 137e6, 258_000.0)] {
            let c = soot_light(kelvin).map(|v| v * 1e-3);
            let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            assert!((y / soot - 1.0).abs() < 0.05, "{kelvin} K: soot {y}");
            assert!((line_strength(kelvin) / line - 1.0).abs() < 0.03, "{kelvin} K: sodium {}", line_strength(kelvin));
        }
        for (column, nm) in [(1e15, 0.0028), (1e16, 0.022), (1e17, 0.097), (1e18, 0.32)] {
            assert!((line_width(column, 1.0) / nm - 1.0).abs() < 0.03, "{column}: {}", line_width(column, 1.0));
        }
    }
}
