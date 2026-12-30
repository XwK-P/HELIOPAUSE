//! Pumps, turbine and the pressures between them (PRP-M5), against engines that ran, and the slow oscillation of PRP-M9.

use conformance_register::{largest, report};
use conformance_stand_physics::contour::{along, contour};
use conformance_stand_physics::{ask, off, question};
use helio_record::Question;

const PSI: f64 = 6_894.757;
const HORSEPOWER: f64 = 745.7;
const POUND: f64 = 0.453_592_37;
/// Gallons per minute in m³/s.
const GPM: f64 = 6.309_02e-5;

/// One pump of NASA SP-8107, tables II and III: gallons per minute, pressure at outlet and inlet in psi, efficiency.
struct Pump(f64, f64, f64, f64);

fn with_pumps(oxygen: Pump, fuel: Pump, fuel_density: f64) -> Question {
    let oxygen_density = 1_141.0;
    question("PRP-M5")
        .with("oxygen_flow", oxygen.0 * GPM * oxygen_density)
        .with("oxygen_density", oxygen_density)
        .with("oxygen_pump_pressure", oxygen.1 * PSI)
        .with("oxygen_inlet", oxygen.2 * PSI)
        .with("oxygen_pump_efficiency", oxygen.3)
        .with("fuel_flow", fuel.0 * GPM * fuel_density)
        .with("fuel_density", fuel_density)
        .with("fuel_pump_pressure", fuel.1 * PSI)
        .with("fuel_inlet", fuel.2 * PSI)
        .with("fuel_pump_efficiency", fuel.3)
}

/// Turbine efficiency, heat capacity, temperature, isentropic exponent, pressure ratio.
fn with_turbine(asked: Question, gas: [f64; 5]) -> Question {
    let names = ["turbine_efficiency", "turbine_heat_capacity", "turbine_temp", "turbine_gamma", "turbine_pressure_ratio"];
    names.into_iter().zip(gas).fold(asked, |asked, (name, value)| asked.with(name, value))
}

#[test]
fn pumps_take_the_power_they_took() {
    let f1 = with_pumps(Pump(25_200.0, 1_600.0, 65.0, 0.746), Pump(15_250.0, 1_856.0, 45.0, 0.726), 810.0).with("cycle", "gas-generator");
    let f1 = ask(&with_turbine(f1, [0.605, 2_734.0, 1_061.0, 1.124, 16.4]));
    report("PRP-V6", "pump power of the F-1", f1.number("pump_power") / HORSEPOWER);
    report("PRP-V6", "turbine flow of the F-1", f1.number("turbine_flow") / POUND);
    let j2 = ask(&with_pumps(Pump(2_920.0, 1_114.0, 39.0, 0.80), Pump(8_530.0, 1_238.0, 30.0, 0.73), 71.0));
    report("PRP-V6", "power of the J-2's fuel pump", j2.number("fuel_pump_power") / HORSEPOWER);
    report("PRP-V6", "power of the J-2's oxygen pump", j2.number("oxygen_pump_power") / HORSEPOWER);
    let a7 = ask(&with_pumps(Pump(1_290.0, 356.0, 49.8, 0.72), Pump(1_190.0, 464.0, 42.5, 0.70), 856.0));
    report("PRP-V6", "pump power of the Redstone A-7", a7.number("pump_power") / HORSEPOWER);
    // What one kilogram a second of its peroxide gives, set against the published power.
    let gas = ask(&with_turbine(question("PRP-M5"), [0.372, 1_700.0, 666.5, 1.297, 21.2]).with("turbine_flow", 1.0));
    report("PRP-V6", "turbine flow of the Redstone A-7 at its published power", 758.0 * HORSEPOWER / gas.number("turbine_power") / POUND);
}

/// The pumps of PRP-V6 leave 10% of room. These leave none: every value is given, so the power follows from the formula.
/// The densities are not those of oxygen and alcohol, so a model that takes its own shows.
#[test]
fn a_pump_works_against_what_it_adds() {
    let asked = with_pumps(Pump(1_000.0, 700.0, 100.0, 0.7), Pump(900.0, 900.0, 300.0, 0.6), 700.0).with("oxygen_density", 1_000.0);
    let pumps = ask(&asked);
    let wanted = |volume: f64, rise: f64, efficiency: f64| volume * GPM * rise * PSI / efficiency;
    let (oxygen, fuel) = (wanted(1_141.0, 600.0, 0.7), wanted(900.0, 600.0, 0.6));
    report("PRP-V37", "power of an oxygen pump over flow by pressure rise by efficiency", pumps.number("oxygen_pump_power") / oxygen);
    report("PRP-V37", "power of a fuel pump over flow by pressure rise by efficiency", pumps.number("fuel_pump_power") / fuel);
}

#[test]
fn the_rd_180_balances() {
    let asked = question("PRP-M5").with("cycle", "oxygen-rich-staged").with("oxygen_inlet", 0.0).with("fuel_inlet", 0.0);
    let asked = asked.with("oxygen_flow", 914.0).with("oxygen_density", 1_141.0).with("oxygen_pump_pressure", 60.2e6);
    let asked = asked.with("oxygen_pump_efficiency", 0.67).with("fuel_flow", 336.0).with("fuel_density", 810.0);
    let asked = asked.with("fuel_pump_pressure", 50.6e6).with("fuel_pump_efficiency", 0.74).with("turbine_flow", 930.0);
    let power = ask(&with_turbine(asked, [0.79, 1_100.0, 772.0, 1.313, 1.94]));
    report("PRP-V6", "turbine power over pump power of the RD-180", power.number("turbine_power") / power.number("pump_power"));
}

/// A gas that is heated while it moves loses pressure: from rest at the injector to the Mach number that the contraction ratio
/// sets, in a chamber of one width.
fn heated_flow(gamma: f64, contraction: f64) -> f64 {
    let room = |mach: f64| 1.0 + (gamma - 1.0) / 2.0 * mach * mach;
    let area = |mach: f64| (2.0 / (gamma + 1.0) * room(mach)).powf((gamma + 1.0) / 2.0 / (gamma - 1.0)) / mach;
    let (mut slow, mut fast) = (1e-3, 1.0);
    for _ in 0..60 {
        let mach = f64::midpoint(slow, fast);
        // not a limit: halves the stretch that holds the root
        (slow, fast) = if area(mach) < contraction { (slow, mach) } else { (mach, fast) };
    }
    (1.0 + gamma * slow * slow) / room(slow).powf(gamma / (gamma - 1.0)) - 1.0
}

#[test]
fn a_narrow_chamber_loses_pressure() {
    let widths = (0..15).map(|k| 1.5 + 0.25 * f64::from(k));
    let worst = widths.flat_map(|contraction| {
        let lost = ask(&question("PRP-M5").with("contraction_ratio", contraction)).number("gas_loss");
        [1.10, 1.15, 1.20, 1.25].map(|gamma| (lost - heated_flow(gamma, contraction)).abs())
    });
    report("PRP-V35", "pressure lost by heated gas against heated flow, worst of 60 cases", largest(worst));
}

/// Friction in the cooling jacket, summed along the wall with the formula of Swamee and Jain for rough pipes.
fn friction(size: &Size, coolant: (f64, f64), speed: f64) -> f64 {
    let (density, viscosity) = coolant;
    let (wall, rough, pi) = (2.5e-3, 5e-6, std::f64::consts::PI);
    let gap = size.flow / (density * pi * (size.throat + 2.0 * wall) * speed);
    let line = contour(size.throat, size.area, size.contraction, size.length, 0.8);
    along(&line, |radius| {
        let there = size.flow / (density * pi * (2.0 * radius + 2.0 * wall) * gap);
        let reynolds = density * there * 2.0 * gap / viscosity;
        let factor = 0.25 / (rough / 3.7 / (2.0 * gap) + 5.74 / reynolds.powf(0.9)).log10().powi(2);
        factor / (2.0 * gap) * 0.5 * density * there * there
    })
}

struct Size {
    throat: f64,
    area: f64,
    contraction: f64,
    length: f64,
    flow: f64,
}

#[test]
fn a_jacket_rubs_as_a_pipe_does() {
    let sizes = [(0.12, 4.0, 4.0, 1.0, 5.0), (0.2405, 4.0, 3.0, 1.0, 19.53), (0.30, 8.0, 2.0, 1.2, 60.0), (0.45, 10.0, 1.6, 1.0, 200.0)];
    let slow = [8.0, 14.0, 20.0];
    // Density, viscosity, the share of the flow that the lighter fuels have, and three speeds at the throat.
    let coolants = [
        ("75% alcohol", 856.0, 9e-4, 1.0, slow),
        ("RP-1", 810.0, 1.6e-3, 1.0, slow),
        ("storables", 900.0, 8e-4, 1.0, slow),
        ("methane", 400.0, 1e-4, 0.47, [15.0, 30.0, 60.0]),
        ("hydrogen", 70.0, 1.3e-5, 0.24, [50.0, 150.0, 300.0]),
    ];
    for (name, density, viscosity, share, speeds) in coolants {
        let cases = sizes.into_iter().flat_map(|size| speeds.map(|speed| (size, speed)));
        let worst = largest(cases.map(|((throat, area, contraction, length, flow), speed)| {
            let size = Size { throat, area, contraction, length, flow: flow * share };
            let asked = question("PRP-M6").with("throat_diameter", throat).with("area_ratio", area).with("contraction_ratio", contraction);
            let asked = asked.with("characteristic_length", length).with("coolant_speed", speed).with("coolant_flow", size.flow);
            let asked = asked.with("coolant_density", density).with("coolant_viscosity", viscosity);
            off(ask(&asked).number("jacket_friction"), friction(&size, (density, viscosity), speed))
        }));
        report("PRP-V35", &format!("friction in the cooling jacket with {name} against a sum along the wall, worst of 12 cases"), 100.0 * worst);
    }
}

/// The least injector drop against the separate curve fit of RocketIsp, by filling time over combustion delay.
#[test]
fn chugging_starts_where_it_should() {
    for (ratio, name) in [(0.5, "0.5"), (1.0, "1"), (2.0, "2"), (4.0, "4")] {
        let need = ask(&question("PRP-M9").with("filling_time", ratio * 1e-3).with("combustion_delay", 1e-3)).number("injector_drop_needed");
        let y: f64 = 1.0 / ratio;
        let fit = 1.0 / (1.0 / (0.4961 + 0.4031 / y) + 1.0 / (0.25 + 0.009_649 * y) / y);
        report("PRP-V15", &format!("least injector drop at a filling time of {name} combustion delays, over the curve fit"), need / fit);
    }
}
