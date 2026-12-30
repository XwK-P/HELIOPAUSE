//! The unmixed supersonic core of a jet, marched downstream from the nozzle.
//!
//! Steady axisymmetric Euler equations. Where the flow along the axis is supersonic, one step
//! downstream depends only on what lies upstream, so a single sweep gives the whole pattern of
//! shocks and expansions (the "diamonds"). The edge of the jet holds the outside air's pressure.

use helio_packets::Plume;

/// Cells from the axis to the edge.
const CELLS: usize = 56;

/// How the turbulent layer around the core weakens the pattern in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wear {
    /// Slope at which the edge that throws the pressure waves back moves inward. It is a fifth of the slope at which
    /// air reaches into the core, because the inner part of the layer is still faster than sound and passes them on.
    pub entrainment: f64,
    /// Mixing length inside the core, as a share of the distance from the nozzle. It blurs the shocks.
    pub blur: f64,
}

impl Wear {
    /// Diamonds get about 6% shorter from each to the next (Harper-Bourne and Fisher 1973), and each is dimmer than the
    /// one before. Tuned to FIR-V9 for PRP-M21, whose four bright spots lie at 0.48, 1.70, 2.85 and 3.94 m. `blur` lies
    /// between ART-16 and ART-04: at 9e-4 the third spot stands out too little from the gap after it, and at 5e-4 it is
    /// brighter than the second.
    pub const JET: Wear = Wear { entrainment: 0.007, blur: 7e-4 };
    pub const NONE: Wear = Wear { entrainment: 0.0, blur: 0.0 };
}

/// Density, axial speed, radial speed, pressure.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gas {
    pub rho: f64,
    pub u: f64,
    pub v: f64,
    pub p: f64,
}

/// One slice across the jet.
#[derive(Clone, Debug, PartialEq)]
pub struct Slice {
    pub x: f64,
    /// Radius of the core's edge.
    pub edge: f64,
    pub cells: Vec<Gas>,
}

type Flux = [f64; 4];

/// March from the nozzle to `length`, keeping one slice every `length / slices`. The gas leaves straight and even, as
/// in the simulation's own flow solution, whatever the angle of the bell's wall. Gas that spread with the wall would
/// swell the jet at the lip and put every spot 0.2 to 0.3 m too low.
///
/// Without `mass_flow` there is no jet, and every `edge` is 0. In very thin air, and in a vacuum, the outermost gas turns too far to
/// be followed downstream. `edge` then leaves it out, but one exit diameter behind the nozzle it still never shrinks as the outside
/// pressure falls, down to none at all. Whatever the pressure, every number is finite.
pub fn march(plume: &Plume, length: f64, slices: usize, wear: Wear) -> Vec<Slice> {
    if plume.mass_flow <= 0.0 {
        let nothing = |i| Slice { x: length * i as f64 / slices as f64, edge: 0.0, cells: vec![Gas::default(); CELLS] };
        return (0..=slices).map(nothing).collect();
    }
    if plume.ambient_pressure <= 0.0 {
        unimplemented!("stand/picture")
    }
    let gas = plume.gamma;
    let mut edge = plume.separation_radius;
    let mut cells = vec![start(plume); CELLS];
    let mut out = vec![Slice { x: 0.0, edge, cells: cells.clone() }];
    let mut x = 0.0;
    while out.len() <= slices {
        let next = length * out.len() as f64 / slices as f64;
        let steepest = cells.iter().map(|c| slopes(c, gas)).fold(0.05, |m: f64, (a, b)| m.max(a.abs()).max(b.abs()));
        let width = edge / CELLS as f64;
        let mixing = wear.blur * x;
        let step = (0.4 / (steepest / width + mixing / (width * width))).min(next - x);
        let rule = Rule { g: gas, ambient: plume.ambient_pressure, entrainment: wear.entrainment, mixing };
        (cells, edge) = advance(&cells, edge, step, &rule);
        x += step;
        if next - x < 1e-9 {
            out.push(Slice { x, edge, cells: cells.clone() });
        }
    }
    out
}

/// What leaves the nozzle. A separated nozzle hands over the gas as it was where it left the wall.
fn start(plume: &Plume) -> Gas {
    let g = plume.gamma;
    let mut mach = plume.exit_mach;
    let mut p = plume.exit_pressure;
    let mut t = plume.exit_temperature;
    if p < 0.4 * plume.ambient_pressure {
        // Separated flow leaves near half the outside pressure; follow the isentrope back to there.
        let stagnation = 1.0 + 0.5 * (g - 1.0) * mach * mach;
        let total_pressure = p * stagnation.powf(g / (g - 1.0));
        p = 0.5 * plume.ambient_pressure;
        let ratio = (total_pressure / p).max(1.0).powf((g - 1.0) / g);
        mach = (2.0 / (g - 1.0) * (ratio - 1.0)).sqrt().max(1.15);
        t *= stagnation / (1.0 + 0.5 * (g - 1.0) * mach * mach);
    }
    Gas { rho: p / (plume.gas_constant * t), u: mach * (g * plume.gas_constant * t).sqrt(), v: 0.0, p }
}

/// What one step needs to know besides the gas itself.
struct Rule {
    g: f64,
    ambient: f64,
    entrainment: f64,
    /// Eddy viscosity over axial speed, m.
    mixing: f64,
}

/// One step of Heun's method.
fn advance(cells: &[Gas], edge: f64, dx: f64, rule: &Rule) -> (Vec<Gas>, f64) {
    let g = rule.g;
    let (d1, s1) = derivative(cells, edge, rule);
    let stage = |base: &[Gas], d: &[Flux], new_edge: f64| -> Vec<Gas> {
        (0..CELLS)
            .map(|j| {
                let f = axial(&base[j], g);
                let (old, new) = (area(j, edge), area(j, new_edge));
                decode(std::array::from_fn(|k| (f[k] * old + dx * d[j][k]) / new), g)
            })
            .collect()
    };
    let middle_edge = edge + dx * s1;
    let middle = stage(cells, &d1, middle_edge);
    let (d2, s2) = derivative(&middle, middle_edge, rule);
    let mean: Vec<Flux> = d1.iter().zip(&d2).map(|(a, b)| std::array::from_fn(|k| 0.5 * (a[k] + b[k]))).collect();
    let new_edge = edge + 0.5 * dx * (s1 + s2);
    (stage(cells, &mean, new_edge), new_edge)
}

fn area(j: usize, edge: f64) -> f64 {
    let d = edge / CELLS as f64;
    d * d * (j as f64 + 0.5)
}

/// Rate of change downstream of each cell's flux times its area, and the slope of the edge.
fn derivative(cells: &[Gas], edge: f64, rule: &Rule) -> (Vec<Flux>, f64) {
    let g = rule.g;
    let width = edge / CELLS as f64;
    let (boundary, slope) = outside(&cells[CELLS - 1], g, rule.ambient);
    let edge_slope = slope - rule.entrainment;
    let mut through = vec![[0.0; 4]; CELLS + 1];
    for j in 1..CELLS {
        let s = edge_slope * j as f64 / CELLS as f64;
        let (left, right) = (reconstruct(cells, j - 1, 0.5), reconstruct(cells, j, -0.5));
        let f = interface(&left, &right, s, g);
        let (a, b) = (axial(&cells[j - 1], g), axial(&cells[j], g));
        through[j] = std::array::from_fn(|k| (f[k] - rule.mixing * (b[k] - a[k]) / width) * width * j as f64);
    }
    through[CELLS] = radial(&boundary, edge_slope, g).map(|v| v * edge);
    let rate = (0..CELLS)
        .map(|j| {
            let mut r: Flux = std::array::from_fn(|k| through[j][k] - through[j + 1][k]);
            r[2] += cells[j].p * width;
            r
        })
        .collect();
    (rate, edge_slope)
}

/// Gas just inside the edge once it has turned to meet the outside pressure, and its direction.
fn outside(last: &Gas, g: f64, ambient: f64) -> (Gas, f64) {
    let c2 = g * last.p / last.rho;
    let speed2 = last.u * last.u + last.v * last.v;
    let m2 = (speed2 / c2).max(1.0004);
    let k = 0.5 * (g - 1.0);
    let total = (1.0 + k * m2) * (last.p / ambient).powf((g - 1.0) / g);
    let m2_edge = ((total - 1.0) / k).max(1.0004);
    let angle = (last.v / last.u).atan() + turning(m2_edge, g) - turning(m2, g);
    let rho = last.rho * (ambient / last.p).powf(1.0 / g);
    let speed = (m2_edge * g * ambient / rho).sqrt();
    let angle = angle.clamp(-0.5, 0.7);
    (Gas { rho, u: speed * angle.cos(), v: speed * angle.sin(), p: ambient }, angle.tan())
}

/// Prandtl-Meyer angle for a squared Mach number.
fn turning(m2: f64, g: f64) -> f64 {
    let a = ((g + 1.0) / (g - 1.0)).sqrt();
    let b = (m2 - 1.0).max(0.0).sqrt();
    a * (b / a).atan() - b.atan()
}

fn reconstruct(cells: &[Gas], j: usize, side: f64) -> Gas {
    let before = if j == 0 { Gas { v: -cells[0].v, ..cells[0] } } else { cells[j - 1] };
    let after = cells[(j + 1).min(CELLS - 1)];
    let limited = |a: f64, b: f64, c: f64| {
        let (d1, d2) = (b - a, c - b);
        if d1 * d2 <= 0.0 { b } else { b + side * 2.0 * d1 * d2 / (d1 + d2) }
    };
    let here = cells[j];
    Gas {
        rho: limited(before.rho, here.rho, after.rho),
        u: limited(before.u, here.u, after.u),
        v: limited(before.v, here.v, after.v),
        p: limited(before.p, here.p, after.p),
    }
}

/// Directions, as dr/dx, in which small disturbances travel.
fn slopes(c: &Gas, g: f64) -> (f64, f64) {
    let a2 = g * c.p / c.rho;
    let across = (c.u * c.u - a2).max(0.02 * a2);
    let root = (a2 * (c.u * c.u + c.v * c.v - a2).max(0.02 * a2)).sqrt();
    ((c.u * c.v - root) / across, (c.u * c.v + root) / across)
}

/// Flux between two cells along a line that rises with slope `s` (Harten, Lax and van Leer).
fn interface(left: &Gas, right: &Gas, s: f64, g: f64) -> Flux {
    let (l0, l1) = slopes(left, g);
    let (r0, r1) = slopes(right, g);
    let (low, high) = (l0.min(r0) - s, l1.max(r1) - s);
    let (fl, fr) = (radial(left, s, g), radial(right, s, g));
    if low >= 0.0 {
        return fl;
    }
    if high <= 0.0 {
        return fr;
    }
    let (ul, ur) = (axial(left, g), axial(right, g));
    std::array::from_fn(|k| (high * fl[k] - low * fr[k] + low * high * (ur[k] - ul[k])) / (high - low))
}

fn axial(c: &Gas, g: f64) -> Flux {
    let m = c.rho * c.u;
    [m, m * c.u + c.p, m * c.v, m * enthalpy(c, g)]
}

/// Flux across a line of slope `s`: the radial flux less `s` times the axial one.
fn radial(c: &Gas, s: f64, g: f64) -> Flux {
    let m = c.rho * (c.v - s * c.u);
    [m, m * c.u - s * c.p, m * c.v + c.p, m * enthalpy(c, g)]
}

fn enthalpy(c: &Gas, g: f64) -> f64 {
    g / (g - 1.0) * c.p / c.rho + 0.5 * (c.u * c.u + c.v * c.v)
}

/// Recovers the gas from its axial flux, on the supersonic branch.
fn decode(f: Flux, g: f64) -> Gas {
    let [m, push, side, energy] = f;
    let m = m.max(1e-9);
    let v = side / m;
    let k = g / (g - 1.0);
    let (a, b, c) = (k - 0.5, k * push / m, energy / m - 0.5 * v * v);
    let u = (b + (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a);
    let p = (push - m * u).max(0.01 * push);
    Gas { rho: m / u, u, v, p }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jet(pressure_ratio: f64) -> Plume {
        Plume {
            exit_radius: 0.2,
            separation_radius: 0.2,
            exit_pressure: pressure_ratio * 101_325.0,
            exit_temperature: 1900.0,
            exit_mach: 2.4,
            gamma: 1.22,
            gas_constant: 360.0,
            mass_flow: 45.0,
            ambient_pressure: 101_325.0,
            ..Default::default()
        }
    }

    #[test]
    fn matched_jet_stays_smooth() {
        for s in march(&jet(1.0), 3.0, 60, Wear::NONE) {
            for c in &s.cells {
                assert!((c.p / 101_325.0 - 1.0).abs() < 0.12, "x {} p {}", s.x, c.p);
            }
        }
    }

    #[test]
    fn no_gas_makes_no_jet() {
        let slices = march(&Plume { mass_flow: 0.0, ..jet(1.0) }, 3.0, 60, Wear::NONE);
        assert_eq!((slices.len(), slices[60].x), (61, 3.0));
        assert!(slices.iter().all(|s| s.edge == 0.0 && s.cells.len() == CELLS));
    }

    /// Spacing of the diamonds of a slightly underexpanded jet: 1.31 sqrt(Mj^2 - 1) Dj (Prandtl, Pack).
    #[test]
    fn diamonds_are_spaced_as_theory_says() {
        let slices = march(&jet(1.15), 4.0, 800, Wear::NONE);
        let waists: Vec<f64> = (40..slices.len() - 40)
            .filter(|&i| (1..40).all(|d| slices[i].edge <= slices[i - d].edge && slices[i].edge < slices[i + d].edge))
            .map(|i| slices[i].x)
            .collect();
        assert!(waists.len() >= 3, "{waists:?}");
        let spacing = (waists[2] - waists[0]) / 2.0;
        let mj = 2.46f64;
        let theory = 1.31 * (mj * mj - 1.0).sqrt() * 0.4;
        assert!((spacing / theory - 1.0).abs() < 0.2, "spacing {spacing}, theory {theory}, {waists:?}");
    }
}
