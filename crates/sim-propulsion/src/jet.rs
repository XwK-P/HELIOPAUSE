//! The engine map of PRP-M4: what leaves the nozzle at any chamber pressure and mixture ratio.

use helio_math::{ATM, clamp, exp, floor, lerp, log, max, min, pow, sqrt};

use crate::combustion::cubic;
use crate::design::EngineDesign;
use crate::performance::{DISCHARGE, Delivered, Losses, deliver, separation_area};

const RATIOS: usize = 7;
const PRESSURES: usize = 13;
/// The rated point sits exactly on this node, and the lowest node is 1 bar.
const RATED_NODE: usize = 11;
/// Mixture ratios that burn. What is beyond leaves the chamber unburned.
pub const BURNABLE: [f64; 2] = [0.7, 1.9];

const LOW_NODES: usize = 33;
/// Chamber over outside pressure above which the nozzle of any design here has long flowed full.
const LOW_LIMIT: f64 = 9.0;
/// Below the first of these the jet simply expands to outside pressure. Above the second, PRP-M3 holds.
const UNCHOKED: [f64; 2] = [1.9, 3.2];

/// Gas leaving the wall, at the lip or where the flow separated.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jet {
    /// Area over throat area where the gas leaves the wall.
    pub area_ratio: f64,
    pub gas: Delivered,
}

#[derive(Clone, Debug)]
pub(crate) struct JetMap {
    full: [[Delivered; PRESSURES]; RATIOS],
    /// At the rated mixture ratio, against the logarithm of chamber over outside pressure.
    low: [Jet; LOW_NODES],
    exit: f64,
    log_range: [f64; 2],
    full_above: f64,
}

impl JetMap {
    pub fn new(design: &EngineDesign, losses: &Losses) -> JetMap {
        let rated = log(design.chamber_pressure);
        let step = (rated - log(1e5)) / RATED_NODE as f64;
        let ratio = |i: usize| lerp(BURNABLE[0], BURNABLE[1], i as f64 / (RATIOS - 1) as f64);
        let full = core::array::from_fn(|i| {
            core::array::from_fn(|j| deliver(losses, ratio(i), 1e5 * exp(step * j as f64), design.area_ratio))
        });
        let low = core::array::from_fn(|k| {
            let over = exp(log(LOW_LIMIT) * k as f64 / (LOW_NODES - 1) as f64);
            low_jet(design, losses, over)
        });
        JetMap { full, low, exit: design.area_ratio, log_range: [log(1e5), rated + step], full_above: full_above(design) }
    }

    /// The nozzle flowing full.
    pub fn full(&self, mixture_ratio: f64, pressure: f64) -> Delivered {
        let (i, wi) = cubic(mixture_ratio, BURNABLE, RATIOS);
        let (j, wj) = cubic(log(pressure), self.log_range, PRESSURES);
        let mut out = Delivered::default();
        for (a, wa) in wi.iter().enumerate() {
            for (b, wb) in wj.iter().enumerate() {
                add(&mut out, &self.full[i + a][j + b], wa * wb);
            }
        }
        out
    }

    pub fn cstar(&self, mixture_ratio: f64, pressure: f64) -> f64 {
        let (i, wi) = cubic(mixture_ratio, BURNABLE, RATIOS);
        let (j, wj) = cubic(log(pressure), self.log_range, PRESSURES);
        let row = |a: usize| wj.iter().enumerate().map(|(b, w)| w * self.full[i + a][j + b].cstar).sum::<f64>();
        wi.iter().enumerate().map(|(a, w)| w * row(a)).sum()
    }

    pub fn jet(&self, mixture_ratio: f64, pressure: f64, outside: f64) -> Jet {
        let over = pressure / max(outside, 1.0);
        if over >= self.full_above {
            return Jet { area_ratio: self.exit, gas: self.full(mixture_ratio, pressure) };
        }
        let u = clamp(log(max(over, 1.0)) / log(LOW_LIMIT), 0.0, 1.0) * (LOW_NODES - 1) as f64;
        let k = min(floor(u), LOW_NODES as f64 - 2.0);
        let t = u - k;
        let (a, b) = (&self.low[k as usize], &self.low[k as usize + 1]);
        mix(a, b, t)
    }
}

fn add(out: &mut Delivered, d: &Delivered, w: f64) {
    out.cstar += w * d.cstar;
    out.thrust_coefficient += w * d.thrust_coefficient;
    out.pressure_ratio += w * d.pressure_ratio;
    out.mach += w * d.mach;
    out.temperature += w * d.temperature;
    out.gamma += w * d.gamma;
    out.gas_constant += w * d.gas_constant;
}

fn mix(a: &Jet, b: &Jet, t: f64) -> Jet {
    let mut gas = Delivered::default();
    add(&mut gas, &a.gas, 1.0 - t);
    add(&mut gas, &b.gas, t);
    Jet { area_ratio: lerp(a.area_ratio, b.area_ratio, t), gas }
}

/// Chamber over outside pressure at which the flow reaches the lip.
fn full_above(design: &EngineDesign) -> f64 {
    let (mut lo, mut hi) = (UNCHOKED[1], LOW_LIMIT);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        let at = separation_area(design.mixture_ratio, mid * ATM, ATM, design.area_ratio);
        if at < design.area_ratio { lo = mid } else { hi = mid }
    }
    hi
}

/// The share of choked flow that passes when the chamber is barely above outside pressure.
/// A smooth stand-in: a nozzle with a diverging part chokes almost at once.
pub(crate) fn flow_share(over: f64) -> f64 {
    if over <= 1.0 {
        return 0.0;
    }
    let squared = over * over;
    let eighth = squared * squared * squared * squared;
    1.0 - 1.0 / eighth
}

fn low_jet(design: &EngineDesign, losses: &Losses, over: f64) -> Jet {
    let pressure = over * ATM;
    let at = separation_area(design.mixture_ratio, pressure, ATM, design.area_ratio);
    let separated = Jet { area_ratio: at, gas: deliver(losses, design.mixture_ratio, pressure, at) };
    let t = clamp((over - UNCHOKED[0]) / (UNCHOKED[1] - UNCHOKED[0]), 0.0, 1.0);
    mix(&open_jet(losses, design.mixture_ratio, over), &separated, t)
}

/// Gas that expands to outside pressure without following the wall.
fn open_jet(losses: &Losses, mixture_ratio: f64, over: f64) -> Jet {
    let near = deliver(losses, mixture_ratio, over * ATM, 1.5);
    let g = near.gamma;
    let warm = near.temperature * (1.0 + 0.5 * (g - 1.0) * near.mach * near.mach);
    let expansion = pow(over, (g - 1.0) / g);
    let mach = sqrt(2.0 / (g - 1.0) * (expansion - 1.0));
    let mut gas = Delivered { mach, temperature: warm / expansion, pressure_ratio: 1.0 / over, ..near };
    let area_ratio = if mach > 1.0 {
        pow(2.0 / (g + 1.0) * (1.0 + 0.5 * (g - 1.0) * mach * mach), 0.5 * (g + 1.0) / (g - 1.0)) / mach
    } else {
        1.0
    };
    gas.thrust_coefficient = flow_share(over) * gas.velocity() / near.cstar + area_ratio / (over * DISCHARGE);
    Jet { area_ratio, gas }
}
