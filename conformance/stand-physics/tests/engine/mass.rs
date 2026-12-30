//! What an engine weighs (PRP-M4): turbopumps that were built, and the prices of a drawing.

use conformance_register::{largest, report, smallest};
use conformance_stand_physics::random::Random;
use conformance_stand_physics::{BAR, Reply, ask, question};

const HORSEPOWER: f64 = 745.7;
const POUND: f64 = 0.453_592_37;

/// Power in hp and speed in rpm.
type Pump = (f64, f64);

/// Turbopumps of NASA SP-8107, tables I to III: weight in lb, and their pumps. For the LR87-AJ-3, the LR91-AJ-3 and the Agena
/// the tables give one power for both pumps. It is shared out here by flow times head.
#[rustfmt::skip]
const TURBOPUMPS: [(&str, f64, &[Pump]); 13] = [
    ("A-7", 332.0, &[(320.0, 4718.0), (418.0, 4718.0)]),
    ("MB-3", 562.0, &[(1830.0, 6303.0), (1210.0, 6303.0)]),
    ("LR87-AJ-3", 720.0, &[(1991.0, 7949.0), (1688.0, 8780.0)]),
    ("LR91-AJ-3", 204.0, &[(825.0, 8945.0), (654.0, 25_207.0)]),
    ("H-1", 520.0, &[(2340.0, 6680.0), (1670.0, 6680.0)]),
    ("MA-5 sustainer", 229.0, &[(1018.0, 10_160.0), (620.0, 10_160.0)]),
    ("F-1", 3150.0, &[(30_200.0, 5488.0), (22_100.0, 5488.0)]),
    ("Agena", 60.5, &[(219.0, 25_389.0), (133.0, 14_410.0)]),
    ("LR87-AJ-7", 484.0, &[(2560.0, 8382.0), (2480.0, 9209.0)]),
    ("LR91-AJ-7", 256.0, &[(960.0, 8405.0), (1090.0, 23_685.0)]),
    ("RL10A-3-3", 76.1, &[(94.0, 12_100.0), (592.0, 30_250.0)]),
    ("J-2 oxygen", 305.0, &[(2358.0, 8753.0)]),
    ("J-2 hydrogen", 369.0, &[(7977.0, 27_130.0)]),
];

fn turbopump(pumps: &[Pump]) -> f64 {
    let torque: f64 = pumps.iter().map(|&(power, speed)| power * HORSEPOWER / (speed * std::f64::consts::PI / 30.0)).sum();
    ask(&question("PRP-M4").with("turbopump_torque", torque)).number("turbopump_mass")
}

#[test]
fn turbopumps_weigh_what_they_weighed() {
    let squares: f64 = TURBOPUMPS.iter().map(|&(_, pounds, pumps)| (turbopump(pumps) / (pounds * POUND)).ln().powi(2)).sum();
    let spread = 100.0 * (squares / TURBOPUMPS.len() as f64).sqrt();
    report("PRP-V35", "mass of 13 turbopumps from their torque, root mean square of the difference", spread);
    let oxygen = turbopump(&[(27_400.0, 31_000.0)]);
    let hydrogen = turbopump(&[(76_400.0, 37_400.0)]);
    report("PRP-V35", "mass of the RS-25's oxygen turbopump", oxygen / POUND);
    report("PRP-V35", "mass of the RS-25's hydrogen turbopump", hydrogen / POUND);
}

/// Turbopumps and whole engines, both in kg. The RS-25 and the J-2 have two turbopumps each. The H-1 weighed 881 kg as an inboard
/// engine and 909 as an outboard one.
#[test]
fn turbopumps_are_a_fifth_of_the_engine() {
    let share = ask(&question("PRP-M4")).number("turbopump_share");
    let engines = [
        (3150.0 * POUND, 8444.0),
        (520.0 * POUND, 895.0),
        (674.0 * POUND, 1788.0),
        (76.1 * POUND, 135.0),
        (1256.0 * POUND, 3177.0),
        (332.0 * POUND, 1479.0 * POUND),
    ];
    let worst = largest(engines.map(|(pumps, engine)| (pumps / engine - share).abs()));
    report("PRP-V35", "share of the turbopumps in the mass of six engines, worst difference", worst);
}

/// One drawing for the propellants of the Stand. Every value the Bench offers but the two that decide whether it closes.
#[derive(Clone)]
struct Drawing {
    build: &'static str,
    values: Vec<(&'static str, f64)>,
}

impl Drawing {
    fn draw(random: &mut Random) -> Drawing {
        let build = ["sturdy", "conventional", "light"][random.below(3)];
        let pressure = random.between(10.0, 40.0) * BAR;
        let values = vec![
            ("chamber_pressure", pressure),
            ("throat_diameter", random.between(0.1f64.ln(), 0.9f64.ln()).exp()),
            ("area_ratio", random.between(3.0, 40.0)),
            ("contraction_ratio", random.between(1.3, 5.0)),
            ("characteristic_length", random.between(0.6, 1.5)),
            ("bell_length", random.between(0.6, 1.0)),
            ("injector_drop", random.between(0.1, 0.4)),
            ("coolant_speed", random.between(6.0, 20.0)),
            ("wall_thickness", random.between(1.0e-3, 6.0e-3)),
            // not a limit: the Bench offers no more than half of the chamber pressure
            ("pump_inlet_pressure", f64::min(pressure / 2.0, random.between(1.3, 6.0) * BAR)),
        ];
        Drawing { build, values }
    }

    fn weigh(&self) -> Reply {
        let asked = question("PRP-M4").with("build", self.build);
        ask(&self.values.iter().fold(asked, |asked, &(name, value)| asked.with(name, value)))
    }

    fn with(&self, name: &str, factor: f64) -> Drawing {
        let mut changed = self.clone();
        for value in &mut changed.values {
            if value.0 == name {
                value.1 *= factor;
            }
        }
        changed
    }
}

/// Engines drawn at random stay near the fit, and no step toward a price makes one lighter. The document draws its 600 with a
/// shorter calculation. These are the engines that the game itself can build, so a drawing that doesn't close is drawn again.
#[test]
fn no_drawing_is_a_bargain() {
    let mut random = Random::new(1);
    let (mut lightest, mut heaviest, mut saved) = (Vec::new(), [Vec::new(), Vec::new()], Vec::new());
    let mut weighed = 0;
    // not a limit: stops drawing when nothing closes
    for _ in 0..2_000 {
        // not a limit: as many engines as the document draws
        if weighed == 300 {
            break;
        }
        let drawing = Drawing::draw(&mut random);
        let engine = drawing.weigh();
        if engine.refused() {
            continue;
        }
        weighed += 1;
        let mass = engine.number("dry_mass");
        let over = mass / engine.number("mass_of_fit");
        lightest.push(over);
        heaviest[usize::from(drawing.build != "sturdy")].push(over);
        for (name, factor) in [("bell_length", 1.05), ("injector_drop", 1.05), ("coolant_speed", 1.05), ("wall_thickness", 1.05), ("pump_inlet_pressure", 0.95)]
        {
            let changed = drawing.with(name, factor).weigh();
            if !changed.refused() {
                saved.push(100.0 * (1.0 - changed.number("dry_mass") / mass));
            }
        }
    }
    report("PRP-V39", "engines drawn at random that close and give a mass", f64::from(weighed));
    report("PRP-V39", "lightest engine over its fit", smallest(lightest));
    let [sturdy, plain] = heaviest;
    report("PRP-V39", "heaviest sturdy engine over its fit", largest(sturdy));
    report("PRP-V39", "heaviest engine of another build over its fit", largest(plain));
    report("PRP-V39", "most that one step toward a price takes off an engine", largest(saved));
}

/// The document's PRP-V35 has the rule against the script. Here are its three builds at the size and pressure of the first engine.
#[test]
fn the_fit_gives_the_masses_of_three_builds() {
    for build in ["sturdy", "conventional", "light"] {
        let fit = ask(&question("PRP-M4").with("build", build).with("thrust_vacuum", 111e3)).number("mass_of_fit");
        report("PRP-V39", &format!("mass by the fit at 111 kN, 16 bar and an area ratio of 4, {build}"), fit);
    }
}
