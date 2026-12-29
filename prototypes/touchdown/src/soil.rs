//! What the ground bears (SRF-M2).

use helio_math::{PI, max, pow, sqrt, tan};

pub struct Soil {
    pub name: &'static str,
    pub kc: f64,
    pub k_phi: f64,
    pub n: f64,
    pub c: f64,
    /// Friction angle, degrees.
    pub phi: f64,
    pub mu: f64,
    pub rho: f64,
    /// Shear length, m.
    pub k: f64,
}

#[rustfmt::skip]
pub const SOILS: [Soil; 8] = [
    Soil { name: "lunar soil", kc: 1400.0, k_phi: 820_000.0, n: 1.0, c: 170.0, phi: 35.0, mu: 0.4, rho: 1600.0, k: 0.018 },
    Soil { name: "a soft spot", kc: 0.0, k_phi: 300_000.0, n: 1.0, c: 50.0, phi: 31.0, mu: 0.4, rho: 1350.0, k: 0.025 },
    Soil { name: "martian sand", kc: 1400.0, k_phi: 820_000.0, n: 1.0, c: 300.0, phi: 30.0, mu: 0.4, rho: 1400.0, k: 0.018 },
    Soil { name: "martian crust", kc: 1400.0, k_phi: 2_000_000.0, n: 1.0, c: 1000.0, phi: 35.0, mu: 0.5, rho: 1600.0, k: 0.018 },
    Soil { name: "dry sand", kc: 990.0, k_phi: 1_528_000.0, n: 1.1, c: 1000.0, phi: 28.0, mu: 0.5, rho: 1600.0, k: 0.025 },
    Soil { name: "bare soil", kc: 5270.0, k_phi: 1_515_000.0, n: 0.7, c: 1700.0, phi: 29.0, mu: 0.5, rho: 1500.0, k: 0.025 },
    Soil { name: "grass", kc: 5270.0, k_phi: 1_515_000.0, n: 0.7, c: 5000.0, phi: 29.0, mu: 0.5, rho: 1500.0, k: 0.025 },
    Soil { name: "wet clay", kc: 13_190.0, k_phi: 692_200.0, n: 0.5, c: 4100.0, phi: 13.0, mu: 0.3, rho: 1700.0, k: 0.025 },
];

/// Half the width of a pad of the lunar module, m.
pub const HALF: f64 = 0.47;

impl Soil {
    pub fn angle(&self) -> f64 {
        self.phi * PI / 180.0
    }

    /// The most that it bears under a pad that sank to `z` and goes down at `speed`, and how that grows with depth.
    pub fn bearing(&self, z: f64, speed: f64) -> (f64, f64) {
        let area = PI * HALF * HALF;
        let k = self.kc / HALF + self.k_phi;
        let down = max(speed, 0.0);
        (area * (k * pow(z, self.n) + self.rho * down * down), area * k * self.n * pow(max(z, 1e-3), self.n - 1.0))
    }

    /// The most that it bears sideways.
    pub fn grip(&self, z: f64, load: f64, gravity: f64) -> f64 {
        let root = tan(PI / 4.0 + self.angle() / 2.0);
        let passive = root * root;
        let pushed = 2.0 * self.c * 2.0 * HALF * sqrt(passive) + 0.5 * self.rho * gravity * passive * 2.0 * HALF * z;
        self.mu * load + if load > 0.0 { pushed * z } else { 0.0 }
    }
}
