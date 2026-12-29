//! A rover's wheels (SRF-M8) and the springs of a docking (SRF-M11).

use helio_math::digest::Digest;
use helio_math::{DVec3, PI, cos, exp, pow, sin, sqrt, tan};

use crate::soil::{SOILS, Soil};
use crate::{Sheet, list};

/// The Apollo rover on the Moon: load of a wheel on level ground in N, radius and width in m.
const LOAD: f64 = 707.0 * 1.62 / 4.0;
const RADIUS: f64 = 0.409;
const WIDTH: f64 = 0.23;

struct Wheel<'a> {
    soil: &'a Soil,
    load: f64,
    sinkage: f64,
    resistance: f64,
    contact: f64,
}

impl Wheel<'_> {
    fn new(soil: &Soil, load: f64) -> Wheel<'_> {
        let k = soil.kc + WIDTH * soil.k_phi;
        let sinkage = pow(3.0 * load / ((3.0 - soil.n) * k * sqrt(2.0 * RADIUS)), 2.0 / (2.0 * soil.n + 1.0));
        Wheel { soil, load, sinkage, resistance: k * pow(sinkage, soil.n + 1.0) / (soil.n + 1.0), contact: sqrt(2.0 * RADIUS * sinkage) }
    }

    fn thrust(&self, slip: f64) -> f64 {
        let part = slip * self.contact / self.soil.k;
        (WIDTH * self.contact * self.soil.c + self.load * tan(self.soil.angle())) * (1.0 - (1.0 - exp(-part)) / part)
    }

    /// Where the soil can't give so much thrust, the wheel digs in: this ends just below 1, and the energy has no meaning.
    fn slip(&self, need: f64) -> f64 {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..40 {
            let middle = 0.5 * (low + high);
            if self.thrust(middle) < need { low = middle } else { high = middle }
        }
        0.5 * (low + high)
    }
}

pub fn wheels(sheet: &mut Sheet) {
    for soil in &SOILS {
        for slope in [0.0, 5.0, 10.0, 15.0, 20.0, 25.0] {
            let angle = slope * PI / 180.0;
            let wheel = Wheel::new(soil, LOAD * cos(angle));
            let need = wheel.resistance + LOAD * sin(angle);
            let slip = wheel.slip(need);
            let energy = 4.0 * need / (0.6 * (1.0 - slip));
            sheet.numbers(
                "a rover's wheels",
                soil.name,
                &format!("sinkage, resistance, slip and energy on {slope} degrees"),
                &[wheel.sinkage, wheel.resistance, slip, energy],
            );
        }
    }
}

/// Mass of the one that arrives, kg, with its inertia as a ball of 2 m radius. The other is a station of 350 t.
const MASSES: [f64; 3] = [5e3, 15e3, 25e3];

pub fn dockings(sheet: &mut Sheet) {
    for mass in MASSES {
        let name = format!("a docking with {mass} kg");
        let station = (350e3, 350e3 * 100.0);
        let (own, arm) = (0.4 * mass * 4.0, DVec3::new(0.1, -0.05, 2.0));
        let axes = [DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 1.0, 0.0), DVec3::new(0.0, 0.0, 1.0)];
        // Of each axis: stiffness, and the mass or the inertia that it moves.
        let slides = axes
            .map(|u| (20e3, 1.0 / (1.0 / mass + 1.0 / station.0 + arm.cross(u).length_squared() / own + (arm * 6.0).cross(u).length_squared() / station.1)));
        let turns = [7e3, 7e3, 4e3].map(|k| (k, 1.0 / (1.0 / own + 1.0 / station.1)));
        let springs: Vec<(f64, f64, f64)> = slides.into_iter().chain(turns).map(|(k, moved)| (k, moved, 1.4 * sqrt(k * moved))).collect();
        let mut at = [0.03, -0.05, 0.0, 0.02, -0.03, 0.05];
        let mut speed = [0.01, 0.02, 0.10, 0.002, -0.001, 0.003];
        for step in 0..6000 {
            for (n, (k, moved, c)) in springs.iter().enumerate() {
                speed[n] -= (k * at[n] + c * speed[n]) / moved * 1e-3;
                at[n] += speed[n] * 1e-3;
            }
            // Made up, and not in the document: it mixes the axes, which its springs leave apart.
            let turned = DVec3::new(at[0], at[1], at[2]) + DVec3::new(at[3], at[4], at[5]).cross(DVec3::new(at[0], at[1], at[2])) * 1e-3;
            [at[0], at[1], at[2]] = turned.to_array();
            let mut digest = Digest::default();
            digest.numbers(&at);
            digest.numbers(&speed);
            sheet.hash(&name, &format!("ms {step}"), digest);
        }
        sheet.numbers(&name, "ms 5999", "place and turn", &list(&[DVec3::new(at[0], at[1], at[2]), DVec3::new(at[3], at[4], at[5])]));
    }
}
