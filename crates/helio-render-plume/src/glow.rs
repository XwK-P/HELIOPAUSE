//! Light given off by hot exhaust, in linear Rec. 709 and photometric units.

/// Color and strength, candela per square meter for each meter of gas looked through.
pub type Rgb = [f64; 3];

/// Boltzmann temperature of sodium's yellow line, K.
const SODIUM: f64 = 24_400.0;
/// The line as Rec. 709 at a luminance of 1. Its blue is slightly negative and is dropped.
const SODIUM_COLOR: Rgb = [2.68, 0.614, 0.0];
/// Luminance per meter of the traces of sodium at 2,000 K, in exhaust at the nozzle's density.
/// Set so that the jet outshines a sunlit white rocket, as it does in daylight films of the V-2.
const SODIUM_AT_2000: f64 = 2.0e5;
/// Absorption per meter of everything that glows like a solid, mostly fine soot.
const GRAY_CORE: f64 = 0.010;
/// Most the burning edge adds to that.
const GRAY_FLAME: f64 = 0.060;

/// A small volume of exhaust mixed with air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parcel {
    pub temperature: f64,
    /// Density over the density at the nozzle exit.
    pub density: f64,
    /// Share of the mass that came out of the nozzle.
    pub exhaust: f64,
    /// 0 to 1, how far the unburned part is meeting just the air it needs.
    pub flame: f64,
}

/// Emission of a parcel. Alcohol and oxygen burn almost without soot, and nearly all the visible light is
/// sodium present as an impurity (Ballistic Research Laboratories Report 708, 1949, on the V-2).
pub fn emission(p: &Parcel) -> Rgb {
    if p.temperature < 900.0 || p.exhaust <= 0.0 {
        return [0.0; 3];
    }
    let amount = p.density * p.exhaust;
    // With air to spare, sodium turns into compounds that don't shine.
    let rich = ((p.exhaust - 0.45) / 0.4).clamp(0.0, 1.0);
    let line = SODIUM_AT_2000 * amount * rich * rich * (SODIUM / 2000.0 - SODIUM / p.temperature).exp();
    let gray = (GRAY_CORE + GRAY_FLAME * p.flame) * amount;
    let body = black_body(p.temperature);
    std::array::from_fn(|k| line * SODIUM_COLOR[k] + gray * body[k])
}

/// Share of light lost per meter.
pub fn extinction(p: &Parcel) -> f64 {
    (GRAY_CORE + GRAY_FLAME * p.flame) * p.density * p.exhaust * 3.0
}

/// Luminance of a black body, candela per square meter, as linear Rec. 709.
pub fn black_body(kelvin: f64) -> Rgb {
    const STEP: f64 = 50.0;
    const FIRST: f64 = 800.0;
    const COUNT: usize = 130;
    static TABLE: std::sync::OnceLock<Vec<Rgb>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| (0..COUNT).map(|i| integrate(FIRST + STEP * i as f64)).collect());
    let at = ((kelvin - FIRST) / STEP).clamp(0.0, COUNT as f64 - 1.001);
    let (i, f) = (at as usize, at.fract());
    // Brightness is close to exponential in temperature, so blend logarithms.
    std::array::from_fn(|k| (table[i][k].ln() * (1.0 - f) + table[i + 1][k].ln() * f).exp())
}

/// Color of a black body with a luminance of 1.
pub fn black_body_color(kelvin: f64) -> Rgb {
    let c = black_body(kelvin);
    let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    c.map(|v| v / y)
}

fn integrate(kelvin: f64) -> Rgb {
    let lobe = |x: f64, mean: f64, below: f64, above: f64| {
        let t = (x - mean) / if x < mean { below } else { above };
        (-0.5 * t * t).exp()
    };
    let mut xyz = [0.0f64; 3];
    // The eye's response as a sum of lobes (Wyman, Sloan and Shirley 2013).
    for nm in (380..=780).step_by(5) {
        let x = f64::from(nm);
        let meters = x * 1e-9;
        let radiance = 1.191_042_97e-16 / (meters.powi(5) * ((0.014_387_77 / (meters * kelvin)).exp() - 1.0));
        let scale = radiance * 683.0 * 5e-9;
        xyz[0] += scale * (1.056 * lobe(x, 599.8, 37.9, 31.0) + 0.362 * lobe(x, 442.0, 16.0, 26.7) - 0.065 * lobe(x, 501.1, 20.4, 26.2));
        xyz[1] += scale * (0.821 * lobe(x, 568.8, 46.9, 40.5) + 0.286 * lobe(x, 530.9, 16.3, 31.1));
        xyz[2] += scale * (1.217 * lobe(x, 437.0, 11.8, 36.0) + 0.681 * lobe(x, 459.0, 26.0, 13.8));
    }
    let [x, y, z] = xyz;
    let floor = 1e-3 * y;
    [
        (3.2406 * x - 1.5372 * y - 0.4986 * z).max(floor),
        (-0.9689 * x + 1.8758 * y + 0.0415 * z).max(floor),
        (0.0557 * x - 0.2040 * y + 1.0570 * z).max(floor),
    ]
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

    #[test]
    fn sodium_grows_by_the_measured_rate() {
        let at = |t| emission(&Parcel { temperature: t, density: 1.0, exhaust: 1.0, flame: 0.0 })[0];
        let growth = at(2050.0) / at(1950.0);
        assert!((1.7..2.0).contains(&growth), "{growth}");
    }
}
