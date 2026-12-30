//! Real engines by their published figures, for the checks PRP-V3 and PRP-V4. The sources stand in document 02, section 8.

use helio_record::Question;

use crate::{BAR, question};

pub struct Engine {
    pub name: &'static str,
    pub propellants: &'static str,
    pub cycle: &'static str,
    pub build: &'static str,
    pub mixture_ratio: f64,
    /// Chamber pressure in bar.
    pub pressure: f64,
    pub area_ratio: f64,
    /// Thrust in vacuum, N.
    pub thrust: f64,
    pub film: f64,
    /// Whether a published value at sea level exists.
    pub at_sea_level: bool,
}

/// The characteristic length that PRP-M4 takes for these propellants, m. With it a chamber neither gains nor loses.
fn usual_length(propellants: &str) -> f64 {
    match propellants {
        "lox-rp1" => 1.15,
        "lox-lh2" => 0.65,
        "lox-ethanol75" | "lox-lch4" => 1.0,
        _ => 0.85,
    }
}

impl Engine {
    /// A question about this engine. Its injector, bell and holes are the first engine's: in PRP-M2 they only change
    /// what the pumps of an open cycle take, which is little. The contraction ratio follows the thrust as in PRP-M4.
    pub fn ask(&self, model: &str) -> Question {
        question(model)
            .with("propellants", self.propellants)
            .with("cycle", self.cycle)
            .with("build", self.build)
            .with("mixture_ratio", self.mixture_ratio)
            .with("chamber_pressure", self.pressure * BAR)
            .with("area_ratio", self.area_ratio)
            .with("thrust_vacuum", self.thrust)
            .with("film_cooling", self.film)
            .with("characteristic_length", usual_length(self.propellants))
            .with("contraction_ratio", usual_contraction(self.thrust))
    }
}

/// 4 up to 50 kN, 2 from 100 kN to 5 MN, 1.3 from 7 MN, and straight lines in the logarithm of the thrust between.
fn usual_contraction(thrust: f64) -> f64 {
    let corners = [(50e3, 4.0), (100e3, 2.0), (5e6, 2.0), (7e6, 1.3)];
    // not a limit: finds the stretch of the curve
    let Some(next) = corners.iter().position(|&(at, _)| thrust <= at) else { return 1.3 };
    let Some(&(from, low)) = next.checked_sub(1).and_then(|n| corners.get(n)) else { return 4.0 };
    let (to, high): (f64, f64) = corners[next];
    low + (high - low) * (thrust / from).ln() / (to / from).ln()
}

const fn engine(name: &'static str, propellants: &'static str, cycle: &'static str, numbers: [f64; 5], at_sea_level: bool) -> Engine {
    let [mixture_ratio, pressure, area_ratio, thrust, film] = numbers;
    Engine { name, propellants, cycle, build: "conventional", mixture_ratio, pressure, area_ratio, thrust, film, at_sea_level }
}

/// The numbers are mixture ratio, chamber pressure in bar, area ratio, thrust in vacuum in N and film cooling.
pub const RATED: [Engine; 22] = [
    engine("RL10A-3-3A", "lox-lh2", "expander", [5.0, 32.785, 61.0, 73.00e3, 0.0], false),
    engine("RL10B-2", "lox-lh2", "expander", [5.88, 43.6, 280.0, 110.1e3, 0.0], false),
    engine("Vinci", "lox-lh2", "expander", [6.1, 60.0, 240.0, 180e3, 0.0], false),
    engine("HM7B", "lox-lh2", "gas-generator", [5.0, 37.0, 83.1, 62.2e3, 0.0], false),
    engine("J-2", "lox-lh2", "gas-generator", [5.5, 52.6, 27.5, 1.033e6, 0.0], false),
    engine("Vulcain 1", "lox-lh2", "gas-generator", [5.3, 100.0, 45.1, 1.14e6, 0.0], false),
    engine("Vulcain 2", "lox-lh2", "gas-generator", [6.1, 117.3, 58.2, 1.359e6, 0.0], false),
    engine("RD-0120", "lox-lh2", "fuel-rich-staged", [6.0, 219.0, 85.7, 1.9613e6, 0.0], true),
    engine("LE-7", "lox-lh2", "fuel-rich-staged", [5.9, 127.0, 52.0, 1.078e6, 0.0], true),
    engine("LE-7A", "lox-lh2", "fuel-rich-staged", [5.9, 120.0, 51.9, 1.098e6, 0.0], true),
    REDSTONE,
    engine("RL10A-3-3", "lox-lh2", "expander", [5.0, 26.56, 57.1, 66.72e3, 0.0], false),
    engine("RS-25", "lox-lh2", "fuel-rich-staged", [6.03, 206.4, 69.0, 2.279e6, 0.0], true),
    engine("F-1", "lox-rp1", "gas-generator", [2.27, 67.7, 16.0, 7.77e6, 0.1], true),
    engine("H-1", "lox-rp1", "gas-generator", [2.23, 48.6, 8.0, 1.02e6, 0.1], true),
    engine("Merlin 1D", "lox-rp1", "gas-generator", [2.34, 97.0, 16.0, 0.981e6, 0.1], true),
    engine("NK-33", "lox-rp1", "oxygen-rich-staged", [2.60, 145.7, 27.7, 1.687e6, 0.1], true),
    engine("RD-180", "lox-rp1", "oxygen-rich-staged", [2.72, 267.0, 36.87, 2.075e6, 0.1], true),
    engine("Raptor 2", "lox-lch4", "full-flow", [3.6, 300.0, 34.34, 2.53e6, 0.1], true),
    engine("RD-253", "nto-udmh", "oxygen-rich-staged", [2.67, 147.0, 26.2, 1.63e6, 0.1], true),
    engine("Apollo descent engine", "nto-a50", "pressure-fed", [1.6, 7.6, 47.5, 45.0e3, 0.15], false),
    engine("Apollo service engine", "nto-a50", "pressure-fed", [1.6, 6.7, 62.5, 91.2e3, 0.15], false),
];

/// The Redstone's engine, the nearest relative of the first one.
pub const REDSTONE: Engine = Engine {
    name: "Redstone A-7",
    propellants: "lox-ethanol75",
    cycle: "peroxide-turbine",
    build: "sturdy",
    mixture_ratio: 1.324,
    pressure: 21.93,
    area_ratio: 3.61,
    thrust: 416.2e3,
    film: 0.1,
    at_sea_level: true,
};
