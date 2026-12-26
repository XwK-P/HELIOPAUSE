//! PRP-M2 and PRP-M3: what a real nozzle delivers, and where its flow leaves the wall.

use helio_math::{G0, R_U, clamp, exp, log, pow, sqrt};

use crate::combustion::{ChamberGas, IdealNozzle, chamber_gas, ideal_nozzle};

/// Throat discharge coefficient (PRP-M2).
pub const DISCHARGE: f64 = 0.975;
/// PRP-M3 looks for separation from this area ratio on.
pub const FIRST_STATION: f64 = 1.5;
/// Kilograms of core gas that mix into each kilogram of film (PRP-M2).
const ENTRAINED: f64 = 3.0;

/// The choices PRP-M2 needs about one chamber.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Losses {
    /// Delivered over ideal characteristic velocity.
    pub combustion_efficiency: f64,
    /// Share of the fuel injected along the wall.
    pub film: f64,
    pub throat_radius: f64,
}

/// Gas at one station of the nozzle, both streams together, and the thrust it gives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Delivered {
    /// Delivered characteristic velocity, m/s.
    pub cstar: f64,
    /// Vacuum thrust over chamber pressure times throat area times the discharge coefficient.
    pub thrust_coefficient: f64,
    /// Static pressure at the station over chamber pressure.
    pub pressure_ratio: f64,
    pub mach: f64,
    pub temperature: f64,
    pub gamma: f64,
    pub gas_constant: f64,
}

impl Delivered {
    /// Vacuum specific impulse of the main chamber, s.
    pub fn vacuum_impulse(&self) -> f64 {
        self.cstar * self.thrust_coefficient / G0
    }

    pub fn velocity(&self) -> f64 {
        self.mach * sqrt(self.gamma * self.gas_constant * self.temperature)
    }
}

/// Mixture ratio and share of the flow of the core and of the cooler layer along the wall.
pub fn streams(mixture_ratio: f64, film: f64) -> [(f64, f64); 2] {
    let x = film / (1.0 + mixture_ratio);
    let core = mixture_ratio / (1.0 - film);
    let o = core / (1.0 + core);
    let wall = ENTRAINED * o / (1.0 + ENTRAINED * (1.0 - o));
    let share = x * (1.0 + ENTRAINED);
    [(core, 1.0 - share), (wall, share)]
}

/// Share kept after incomplete recombination. Constants for liquid oxygen with a hydrocarbon.
fn kinetic(pressure_bar: f64, throat_radius: f64, area_ratio: f64, frozen_share: f64) -> f64 {
    let reached = 0.330 * pow(pressure_bar, 0.862) * pow(throat_radius / 0.1, 0.508) * pow(area_ratio / 40.0, -0.265);
    1.0 - (1.0 - frozen_share) / (1.0 + reached)
}

fn boundary_layer(pressure_bar: f64, throat_radius: f64, area_ratio: f64) -> f64 {
    let x = 571.0 * pressure_bar * 2.0 * throat_radius;
    let turbulent = (-1.529 + 1.887 * log(1.228 + 1.1165 * area_ratio)) / (0.1396 + 0.4840 * log(x));
    1.0 - 0.01 * (0.0887 * area_ratio / x + turbulent)
}

/// An 80% bell.
fn divergence(area_ratio: f64) -> f64 {
    0.9942 - 0.0640 / area_ratio
}

/// PRP-M2 at any station: pressure in Pa.
pub fn deliver(losses: &Losses, mixture_ratio: f64, pressure: f64, area_ratio: f64) -> Delivered {
    let bar = pressure / 1e5;
    let (mut cstar, mut impulse, mut frozen) = (0.0, 0.0, 0.0);
    let mut out = Delivered::default();
    for (ratio, share) in streams(mixture_ratio, losses.film) {
        let gas: ChamberGas = chamber_gas(ratio, pressure);
        let ideal: IdealNozzle = ideal_nozzle(ratio, pressure, area_ratio);
        let i = gas.cstar * ideal.vacuum_thrust_coefficient;
        cstar += share * gas.cstar;
        impulse += share * i;
        frozen += share * i * ideal.frozen_share;
        out.pressure_ratio += share * ideal.pressure_ratio;
        out.mach += share * ideal.mach;
        out.temperature += share * ideal.temperature_ratio * gas.temperature;
        out.gamma += share * ideal.gamma;
        out.gas_constant += share * R_U / ideal.molar_mass;
    }
    let kept =
        kinetic(bar, losses.throat_radius, area_ratio, frozen / impulse) * boundary_layer(bar, losses.throat_radius, area_ratio) * divergence(area_ratio);
    out.cstar = cstar * losses.combustion_efficiency;
    out.thrust_coefficient = impulse / cstar * kept;
    // Heat that combustion did not release makes the gas colder and slower alike.
    out.temperature *= losses.combustion_efficiency * losses.combustion_efficiency;
    out
}

/// Schmucker's criterion: wall pressure over outside pressure at which the flow separates.
pub fn separation_ratio(mach: f64) -> f64 {
    pow(1.88 * mach - 1.0, -0.64)
}

/// Pressure on the wall over the average across the nozzle at area ratio `at`, for a bell ending at `exit`.
fn wall_factor(at: f64, exit: f64) -> f64 {
    1.0 + 0.8 * at / exit
}

/// Wall pressure over separation pressure at one station: the flow holds where this is 1 or more.
pub fn separation_margin(mixture_ratio: f64, pressure: f64, outside: f64, at: f64, exit: f64) -> f64 {
    let n = ideal_nozzle(mixture_ratio, pressure, at);
    pressure * n.pressure_ratio * wall_factor(at, exit) / (outside * separation_ratio(n.mach))
}

/// Area ratio at which the flow leaves the wall, `exit` when the nozzle flows full.
pub fn separation_area(mixture_ratio: f64, pressure: f64, outside: f64, exit: f64) -> f64 {
    if separation_margin(mixture_ratio, pressure, outside, exit, exit) >= 1.0 {
        return exit;
    }
    let (mut lo, mut hi) = (log(FIRST_STATION), log(exit));
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if separation_margin(mixture_ratio, pressure, outside, exp(mid), exit) >= 1.0 { lo = mid } else { hi = mid }
    }
    clamp(exp(hi), FIRST_STATION, exit)
}
