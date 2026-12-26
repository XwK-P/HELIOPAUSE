//! PRP-M1: combustion of liquid oxygen with 75% ethyl alcohol, from a table built offline.
//! `tables/make_lox_alcohol.py` builds it with the equilibrium solver of check_02_propulsion.py.

use helio_math::{clamp, floor, log};

const RATIOS: usize = 37;
const PRESSURES: usize = 7;
const AREAS: usize = 6;
/// Lowest and highest value on each axis: mixture ratio, chamber pressure in bar, area ratio.
pub const RATIO_RANGE: [f64; 2] = [0.5, 2.3];
const PRESSURE_RANGE: [f64; 2] = [1.0, 60.0];
const AREA_RANGE: [f64; 2] = [1.5, 6.0];

const CHAMBER: usize = 5;
const NOZZLE: usize = 7;
static DATA: &[u8; 8 * RATIOS * PRESSURES * (CHAMBER + AREAS * NOZZLE)] = include_bytes!("../tables/lox_alcohol.bin");

/// Burned gas in the chamber, SI.
#[derive(Clone, Copy, Debug)]
pub struct ChamberGas {
    pub temperature: f64,
    /// kg/mol.
    pub molar_mass: f64,
    /// Heat capacity of the unchanging mixture, J/(kg K).
    pub frozen_heat_capacity: f64,
    /// Characteristic velocity, m/s.
    pub cstar: f64,
    /// Isentropic exponent.
    pub gamma: f64,
}

/// An ideal nozzle at one area ratio.
#[derive(Clone, Copy, Debug)]
pub struct IdealNozzle {
    pub vacuum_thrust_coefficient: f64,
    /// Specific impulse without recombination over that with it.
    pub frozen_share: f64,
    /// Exit over chamber pressure.
    pub pressure_ratio: f64,
    pub mach: f64,
    /// Exit over chamber temperature.
    pub temperature_ratio: f64,
    pub molar_mass: f64,
    pub gamma: f64,
}

fn value(index: usize) -> f64 {
    let at = 8 * index;
    let mut b = [0u8; 8];
    b.copy_from_slice(&DATA[at..at + 8]);
    f64::from_le_bytes(b)
}

/// First of the four nearest nodes and their weights: the cubic of PRP-M1.
pub(crate) fn cubic(x: f64, range: [f64; 2], nodes: usize) -> (usize, [f64; 4]) {
    let u = (clamp(x, range[0], range[1]) - range[0]) / (range[1] - range[0]) * (nodes - 1) as f64;
    let i = clamp(floor(u), 1.0, nodes as f64 - 3.0);
    let t = u - i;
    let w = [
        -t * (t - 1.0) * (t - 2.0) / 6.0,
        (t + 1.0) * (t - 1.0) * (t - 2.0) / 2.0,
        -(t + 1.0) * t * (t - 2.0) / 2.0,
        (t + 1.0) * t * (t - 1.0) / 6.0,
    ];
    (i as usize - 1, w)
}

fn log_range(r: [f64; 2]) -> [f64; 2] {
    [log(r[0]), log(r[1])]
}

/// Outside the table the nearest edge is used. Pressure in Pa.
pub fn chamber_gas(mixture_ratio: f64, pressure: f64) -> ChamberGas {
    let (i, wi) = cubic(mixture_ratio, RATIO_RANGE, RATIOS);
    let (j, wj) = cubic(log(pressure / 1e5), log_range(PRESSURE_RANGE), PRESSURES);
    let mut v = [0.0; CHAMBER];
    for (a, wa) in wi.iter().enumerate() {
        for (b, wb) in wj.iter().enumerate() {
            let node = ((i + a) * PRESSURES + j + b) * CHAMBER;
            for (k, x) in v.iter_mut().enumerate() {
                *x += wa * wb * value(node + k);
            }
        }
    }
    ChamberGas { temperature: v[0], molar_mass: v[1], frozen_heat_capacity: v[2], cstar: v[3], gamma: v[4] }
}

pub fn ideal_nozzle(mixture_ratio: f64, pressure: f64, area_ratio: f64) -> IdealNozzle {
    let (i, wi) = cubic(mixture_ratio, RATIO_RANGE, RATIOS);
    let (j, wj) = cubic(log(pressure / 1e5), log_range(PRESSURE_RANGE), PRESSURES);
    let (k, wk) = cubic(log(area_ratio), log_range(AREA_RANGE), AREAS);
    let start = RATIOS * PRESSURES * CHAMBER;
    let mut v = [0.0; NOZZLE];
    for (a, wa) in wi.iter().enumerate() {
        for (b, wb) in wj.iter().enumerate() {
            for (c, wc) in wk.iter().enumerate() {
                let node = start + (((i + a) * PRESSURES + j + b) * AREAS + k + c) * NOZZLE;
                for (n, x) in v.iter_mut().enumerate() {
                    *x += wa * wb * wc * value(node + n);
                }
            }
        }
    }
    IdealNozzle {
        vacuum_thrust_coefficient: v[0],
        frozen_share: v[1],
        pressure_ratio: helio_math::exp(v[2]),
        mach: v[3],
        temperature_ratio: v[4],
        molar_mass: v[5],
        gamma: v[6],
    }
}
