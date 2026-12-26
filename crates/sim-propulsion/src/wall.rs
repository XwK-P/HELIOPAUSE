//! PRP-M6: heat into the chamber wall at the throat and at the nozzle lip.

use helio_math::{R_U, cbrt, lerp, log, max, pow, sqrt};

use crate::combustion::{chamber_gas, ideal_nozzle};
use crate::design::EngineDesign;
use crate::performance::streams;

/// First-static-firing, section 2.
const WALL_THICKNESS: f64 = 0.0025;
/// The coolant gap is 2 mm wide at the throat. All of the alcohol passes it at 15 m/s. At the lip it is slower
/// (unconfirmed).
const COOLANT_SPEED: [f64; 2] = [15.0, 5.0];
/// Hydraulic diameter, twice the gap, m.
const PASSAGE: [f64; 2] = [0.004, 0.008];
/// Nickel at about 800 K: conductivity, density, heat capacity.
const NICKEL: (f64, f64, f64) = (60.0, 8900.0, 520.0);
/// 75% alcohol in the jacket: density, conductivity, viscosity, heat capacity.
const COOLANT: (f64, f64, f64, f64) = (856.0, 0.25, 9e-4, 3200.0);
/// Pressure in the jacket at rated chamber pressure, and boiling point of 75% alcohol over pressure (PRP-M17),
/// in bar and K. Alcohol that boils at the wall holds it 5 K above that.
const JACKET: f64 = 26.0;
const BOILS: [(f64, f64); 6] = [(1.013, 352.9), (10.0, 426.3), (16.0, 446.2), (20.0, 456.4), (26.0, 469.2), (30.0, 476.5)];
const ABOVE_BOILING: f64 = 5.0;
/// Heat flux at which vapor cuts the wall off from the liquid, W/m², at a coolant speed of 20 m/s.
const BURNOUT: f64 = 15.0e6;
/// How much the alcohol has warmed on reaching the throat and the lip, K. It enters at the lip.
const COOLANT_RISE: [f64; 2] = [25.0, 3.0];
/// Vapor and draining alcohol in the jacket after cutoff still take this much, W/(m² K) (unconfirmed).
const STANDING_COOLANT: f64 = 250.0;
/// Nickel alloy or steel (PRP-M6).
pub const WALL_LIMIT: f64 = 1100.0;

/// One wall node at rated conditions.
#[derive(Clone, Copy, Debug)]
struct Node {
    /// Gas side coefficient, W/(m² K), and the temperature that drives it, K.
    gas_side: f64,
    drive: f64,
    coolant_side: f64,
    coolant_rise: f64,
    burnout: f64,
}

/// Throat, then lip.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Walls {
    nodes: [Node; 2],
}

impl Walls {
    pub fn new(design: &EngineDesign, throat_radius: f64, cstar: f64) -> Walls {
        let exit = ideal_nozzle(design.mixture_ratio, design.chamber_pressure, design.area_ratio).mach;
        let node = |i: usize, area: f64, mach: f64| {
            let (gas_side, drive) = bartz(design, throat_radius, cstar, area, mach);
            let speed = COOLANT_SPEED[i];
            Node { gas_side, drive, coolant_side: coolant(speed, PASSAGE[i]), coolant_rise: COOLANT_RISE[i], burnout: BURNOUT * sqrt(speed / 20.0) }
        };
        Walls { nodes: [node(0, 1.0, 1.0), node(1, design.area_ratio, exit)] }
    }

    /// One implicit step. `burning` is chamber pressure and `cooling` alcohol flow, both over rated.
    pub fn step(&self, wall: &mut [f64; 2], burning: f64, cooling: f64, alcohol: f64, dt: f64) {
        let (k, rho, c) = NICKEL;
        let boiling = boiling_point(JACKET * burning) + ABOVE_BOILING;
        for (t, n) in wall.iter_mut().zip(&self.nodes) {
            let gas = n.gas_side * pow(burning, 0.8);
            let film = n.coolant_side * pow(cooling, 0.8) + STANDING_COOLANT;
            let through = k / WALL_THICKNESS;
            let (mut out, mut sink) = (1.0 / (1.0 / through + 1.0 / film), alcohol + n.coolant_rise * burning);
            let cold_side = *t - out * (*t - sink) / through;
            if cold_side > boiling {
                let holds = through * (*t - boiling) < n.burnout * sqrt(cooling);
                (out, sink) = if holds { (through, boiling) } else { (1.0 / (1.0 / through + 1.0 / STANDING_COOLANT), sink) };
            }
            let store = rho * c * WALL_THICKNESS / dt;
            *t = (store * *t + gas * n.drive + out * sink) / (store + gas + out);
        }
    }

    /// Heat flux at the throat in steady running, W/m².
    pub fn throat_flux(&self, wall: f64) -> f64 {
        self.nodes[0].gas_side * (self.nodes[0].drive - wall)
    }
}

/// Of 75% alcohol at a pressure in bar, K. The jacket never falls below the pressure of the air.
fn boiling_point(bar: f64) -> f64 {
    let bar = max(bar, BOILS[0].0);
    let last = BOILS.len() - 2;
    let i = BOILS.iter().skip(1).position(|(p, _)| bar < *p).unwrap_or(last);
    let ((p0, t0), (p1, t1)) = (BOILS[i], BOILS[i + 1]);
    lerp(t0, t1, log(bar / p0) / log(p1 / p0))
}

/// Bartz's equation with the wall near 900 K, and the driving temperature behind the film.
fn bartz(design: &EngineDesign, throat_radius: f64, cstar: f64, area: f64, mach: f64) -> (f64, f64) {
    // The core of the jet, which the film does not reach.
    let core = streams(design.mixture_ratio, design.film)[0].0;
    let gas = chamber_gas(core, design.chamber_pressure);
    let cp = gas.frozen_heat_capacity;
    let g = cp / (cp - R_U / gas.molar_mass);
    let prandtl = 4.0 * g / (9.0 * g - 5.0);
    let viscosity = 1.184e-7 * sqrt(1000.0 * gas.molar_mass) * pow(gas.temperature, 0.6);
    let psi = 1.0 + 0.5 * (g - 1.0) * mach * mach;
    let sigma = pow(0.5 * 900.0 / gas.temperature * psi + 0.5, -0.68) * pow(psi, -0.12);
    let h = 0.026 / pow(2.0 * throat_radius, 0.2) * pow(viscosity, 0.2) * cp / pow(prandtl, 0.6)
        * pow(design.chamber_pressure / cstar, 0.8)
        * pow(1.0 / 0.95, 0.1)
        * pow(area, -0.9)
        * sigma;
    let recovery = (1.0 + cbrt(prandtl) * 0.5 * (g - 1.0) * mach * mach) / psi;
    (h, gas.temperature * recovery * (1.0 - 0.7 * design.film))
}

fn coolant(speed: f64, passage: f64) -> f64 {
    let (rho, k, mu, cp) = COOLANT;
    0.023 * k / passage * pow(rho * speed * passage / mu, 0.8) * pow(mu * cp / k, 0.4)
}
