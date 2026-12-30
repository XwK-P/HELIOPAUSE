//! The liquids of PRP-M17 against measurements and surveys that their files were not made from (PRP-V33).

use conformance_register::{largest, report};
use conformance_stand_physics::{Reply, ask, off, question};

fn liquid(name: &str, temperature: f64) -> Reply {
    ask(&question("PRP-M17").with("part", "liquid").with("liquid", name).with("temperature", temperature))
}

#[test]
fn kerosene() {
    report("PRP-V33", "density of RP-1 at 296 K", liquid("rp1", 296.47).number("density"));
    let warm = liquid("rp1", 313.15);
    let kinematic = 1e6 * warm.number("viscosity") / warm.number("density");
    for sample in ["the sample of the file", "a second sample", "a sample with little sulfur", "the sample TS-5"] {
        report("PRP-V33", &format!("kinematic viscosity of RP-1 at 313 K, {sample}"), kinematic);
    }
    report("PRP-V33", "conductivity of RP-1 at 289 K", liquid("rp1", 288.7).number("conductivity"));
    report("PRP-V33", "heat capacity of RP-1 at 293 K", liquid("rp1", 293.15).number("heat_capacity"));
}

#[test]
fn peroxide() {
    for (name, strength) in [("peroxide98", "98%"), ("peroxide90", "90%"), ("peroxide76", "76%")] {
        let (cool, warm) = (liquid(name, 293.15), liquid(name, 298.15));
        report("PRP-V33", &format!("density of {strength} peroxide at 293 K"), cool.number("density"));
        report("PRP-V33", &format!("viscosity of {strength} peroxide at 293 K"), 1e3 * cool.number("viscosity"));
        report("PRP-V33", &format!("heat capacity of {strength} peroxide at 298 K"), warm.number("heat_capacity"));
        report("PRP-V33", &format!("latent heat of {strength} peroxide at 298 K"), warm.number("latent_heat") / 1e6);
    }
    report("PRP-V33", "vapor pressure of 90% peroxide at 448 K", liquid("peroxide90", 448.15).number("vapor_pressure") / 1e3);
}

#[test]
fn alcohol() {
    for temperature in [283.15, 293.15, 303.15, 313.15] {
        report("PRP-V33", &format!("density of 75% alcohol at {temperature} K"), liquid("ethanol75", temperature).number("density"));
    }
    for temperature in [299.4, 338.4] {
        let value = liquid("ethanol75", temperature).number("conductivity");
        report("PRP-V33", &format!("conductivity of 75% alcohol at {temperature} K"), value);
    }
    for temperature in [316.2, 381.4, 423.7] {
        let value = liquid("ethanol75", temperature).number("vapor_pressure") / 1e3;
        report("PRP-V33", &format!("vapor pressure of 75% alcohol at {temperature} K"), value);
    }
    report("PRP-V33", "viscosity of 75% alcohol at 343 K", 1e3 * liquid("ethanol75", 343.15).number("viscosity"));
    report("PRP-V33", "latent heat of 75% alcohol at 298 K", liquid("ethanol75", 298.15).number("latent_heat") / 1e6);
}

/// Temperature in K, density, vapor pressure, latent heat, heat capacity, conductivity and viscosity, in SI units.
type Measured = (f64, [f64; 6]);

/// Saturated liquid in the surveys by NASA and the National Bureau of Standards.
#[rustfmt::skip]
const SURVEYS: [(&str, &[Measured]); 4] = [
    ("oxygen", &[
        (70.0, [1236.7, 6180.8, 230.53e3, 1666.9, 0.17671, 363.68e-6]),
        (90.0, [1141.9, 99_400.0, 213.07e3, 1695.7, 0.15171, 196.83e-6]),
        (110.0, [1035.4, 543_410.0, 189.30e3, 1796.0, 0.12440, 119.02e-6]),
    ]),
    ("hydrogen", &[
        (16.0, [75.103, 21_600.0, 453.0e3, 7360.0, 0.08886, 19.415e-6]),
        (20.268, [70.786, 101_300.0, 445.5e3, 9660.0, 0.09892, 13.198e-6]),
        (26.0, [62.834, 403_500.0, 389.0e3, 14_800.0, 0.09843, 8.803e-6]),
    ]),
    ("methane", &[
        (100.0, [439.0, 34_500.0, 530.56e3, 3369.1, 0.206, 156.3e-6]),
        (120.0, [410.17, 191_900.0, 495.09e3, 3570.4, 0.173, 98.4e-6]),
        (150.0, [358.14, 1_041_400.0, 412.07e3, 4101.5, 0.129, 55.8e-6]),
    ]),
    ("nitrogen", &[
        (80.0, [796.15, 137_000.0, 195.20e3, 2072.5, 0.1299, 137.7e-6]),
        (100.0, [688.67, 779_110.0, 160.66e3, 2311.1, 0.0981, 72.6e-6]),
    ]),
];

#[test]
fn cold_liquids() {
    let columns = ["density", "vapor_pressure", "latent_heat", "heat_capacity", "conductivity", "viscosity"];
    for (name, rows) in SURVEYS {
        for (n, column) in columns.into_iter().enumerate() {
            let worst = largest(rows.iter().map(|&(t, values)| off(liquid(name, t).number(column), values[n])));
            let words = column.replace('_', " ");
            report("PRP-V33", &format!("{words} of {name} against the survey, worst temperature"), 100.0 * worst);
        }
    }
}

/// Past the end of a file the edge holds, and the answer says so.
#[test]
fn says_where_a_file_ends() {
    let (inside, beyond, end) = (liquid("ethanol75", 400.0), liquid("ethanol75", 520.0), liquid("ethanol75", 480.0));
    report("PRP-V38", "a temperature inside the alcohol's file is told as inside", inside.says("outside_table", "no"));
    report("PRP-V38", "a temperature past the alcohol's file is told as outside", beyond.says("outside_table", "yes"));
    let held = beyond.number("density") / end.number("density");
    report("PRP-V38", "density of the alcohol past the end of its file over that at the end", held);
}
