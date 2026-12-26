//! The engine map of PRP-M4: what leaves the nozzle at any chamber pressure and mixture ratio.

use helio_math::{ATM, R_U, clamp, exp, floor, lerp, log, max, min, pow, sqrt};

use crate::combustion::{chamber_gas, cubic, ideal_nozzle};
use crate::design::EngineDesign;
use crate::performance::{DISCHARGE, Delivered, Losses, deliver, separation_area};

/// The rated mixture ratio sits on one of these.
const RATIOS: usize = 11;
const PRESSURES: usize = 13;
/// The rated point sits exactly on this node, and the lowest node is 1 bar.
const RATED_NODE: usize = 11;
/// Mixture ratios the map covers. The engine keeps within them.
pub const BURNABLE: [f64; 2] = [0.75, 1.85];

const LOW_NODES: usize = 33;
/// Chamber over outside pressure above which the nozzle of any design here has long flowed full.
const LOW_LIMIT: f64 = 9.0;
/// Below the first of these the jet pushes only by its speed at outside pressure. Above the second, all of the
/// nozzle up to where the flow leaves the wall counts.
const UNCHOKED: [f64; 2] = [1.7, 2.2];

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
    /// Against the logarithm of chamber over outside pressure.
    low: [[Jet; LOW_NODES]; RATIOS],
    exit: f64,
    log_range: [f64; 2],
    full_above: f64,
}

impl JetMap {
    pub fn new(design: &EngineDesign, losses: &Losses) -> JetMap {
        let rated = log(design.chamber_pressure);
        let step = (rated - log(1e5)) / RATED_NODE as f64;
        let ratio = |i: usize| lerp(BURNABLE[0], BURNABLE[1], i as f64 / (RATIOS - 1) as f64);
        let full = core::array::from_fn(|i| core::array::from_fn(|j| station(losses, ratio(i), 1e5 * exp(step * j as f64), design.area_ratio)));
        let over = |k: usize| exp(log(LOW_LIMIT) * k as f64 / (LOW_NODES - 1) as f64);
        let low = core::array::from_fn(|i| core::array::from_fn(|k| low_jet(design, losses, ratio(i), over(k))));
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
        let (i, w) = linear(mixture_ratio);
        let at = |i: usize| mix(&self.low[i][k as usize], &self.low[i][k as usize + 1], t);
        mix(&at(i), &at(i + 1), w)
    }
}

/// What the nozzle delivers, with the gas state that PLUME carries: the whole flow at one mixture ratio, burned
/// completely (PRP-M21). Losses and the cooler layer along the wall count only in thrust and flow.
pub(crate) fn station(losses: &Losses, mixture_ratio: f64, pressure: f64, area_ratio: f64) -> Delivered {
    let gas = ideal_nozzle(mixture_ratio, pressure, area_ratio);
    Delivered {
        pressure_ratio: gas.pressure_ratio,
        mach: gas.mach,
        temperature: gas.temperature_ratio * chamber_gas(mixture_ratio, pressure).temperature,
        gamma: gas.gamma,
        gas_constant: R_U / gas.molar_mass,
        ..deliver(losses, mixture_ratio, pressure, area_ratio)
    }
}

/// Lower node and weight of the upper one along the mixture ratios.
fn linear(mixture_ratio: f64) -> (usize, f64) {
    let u = clamp((mixture_ratio - BURNABLE[0]) / (BURNABLE[1] - BURNABLE[0]), 0.0, 1.0) * (RATIOS - 1) as f64;
    let i = min(floor(u), RATIOS as f64 - 2.0);
    (i as usize, u - i)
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

/// Chamber over outside pressure at which the flow reaches the lip, for every mixture ratio.
fn full_above(design: &EngineDesign) -> f64 {
    let (mut lo, mut hi) = (UNCHOKED[1], LOW_LIMIT);
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        let at = |ratio: f64| separation_area(ratio, mid * ATM, ATM, design.area_ratio);
        let full = at(BURNABLE[0]) >= design.area_ratio && at(BURNABLE[1]) >= design.area_ratio;
        if full { hi = mid } else { lo = mid }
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

/// Chamber over outside pressure at which the flow is choked to one part in a hundred million.
const CHOKED_FULLY: f64 = 10.0;

/// Absolute chamber pressure when `made` is what choked flow through the same throat would need, both in Pa.
/// The two differ only close to outside pressure, below which an open chamber cannot fall.
pub(crate) fn open_chamber(made: f64, outside: f64) -> f64 {
    if made >= CHOKED_FULLY * outside {
        return made;
    }
    let wanted = made / outside;
    let mut over = max(1.0, wanted);
    for _ in 0..6 {
        let steep = pow(over, -8.0);
        over += (wanted - over * (1.0 - steep)) / (1.0 + 7.0 * steep);
    }
    outside * max(1.0, over)
}

fn low_jet(design: &EngineDesign, losses: &Losses, mixture_ratio: f64, over: f64) -> Jet {
    let pressure = over * ATM;
    let area_ratio = separation_area(mixture_ratio, pressure, ATM, design.area_ratio);
    let mut gas = station(losses, mixture_ratio, pressure, area_ratio);
    let t = clamp((over - UNCHOKED[0]) / (UNCHOKED[1] - UNCHOKED[0]), 0.0, 1.0);
    // Close to outside pressure the thrust is only the flow times the speed it has once it reaches that pressure.
    let speed = expanded_speed(mixture_ratio, over);
    let open = flow_share(over) * speed / gas.cstar + area_ratio / (over * DISCHARGE);
    gas.thrust_coefficient = lerp(open, gas.thrust_coefficient, t);
    Jet { area_ratio, gas }
}

/// Speed of chamber gas that expands to outside pressure.
fn expanded_speed(mixture_ratio: f64, over: f64) -> f64 {
    let gas = chamber_gas(mixture_ratio, over * ATM);
    let g = gas.gamma;
    sqrt(2.0 * g / (g - 1.0) * R_U / gas.molar_mass * gas.temperature * (1.0 - pow(over, -(g - 1.0) / g)))
}
