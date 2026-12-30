//! Delivered impulse and thrust (PRP-M2) and the jet that leaves the nozzle wall (PRP-M3), against real engines.

use conformance_register::{largest, report};
use conformance_stand_physics::engines::{Engine, RATED, REDSTONE};
use conformance_stand_physics::table::Table;
use conformance_stand_physics::{BAR, G0, Reply, SEA_LEVEL, ask, off, question};

fn rated(engine: &Engine, outside: f64) -> Reply {
    ask(&engine.ask("PRP-M2").with("outside_pressure", outside))
}

/// Specific impulse of the nozzle by itself, s. The document counts engines with a peroxide turbine so.
fn of_the_nozzle(reply: &Reply) -> f64 {
    reply.number("nozzle_thrust") / G0 / (reply.number("oxygen_flow") + reply.number("fuel_flow"))
}

#[test]
fn twenty_two_engines_reach_their_impulse() {
    for engine in &RATED {
        let named = |reply: Reply| if engine.cycle == "peroxide-turbine" { of_the_nozzle(&reply) } else { reply.number("specific_impulse") };
        report("PRP-V3", &format!("specific impulse in vacuum, {}", engine.name), named(rated(engine, 0.0)));
        if engine.at_sea_level {
            report("PRP-V4", &format!("specific impulse at sea level, {}", engine.name), named(rated(engine, SEA_LEVEL)));
        }
    }
}

/// Main chamber and wall layer of all of these, read between the points of the tables.
#[test]
fn reads_the_gas_of_twenty_two_engines() {
    let table = Table::read(include_str!("../../data/hot-gas.csv"));
    let number = |row: &[String], column: &str| table.number(row, column);
    let states = table.rows.iter().filter(|row| table.text(row, "set") == "engines");
    let worst = largest(states.map(|row| {
        let state = question("PRP-M1").with("propellants", table.text(row, "propellants")).with("area_ratio", number(row, "area_ratio"));
        let state = state.with("mixture_ratio", number(row, "mixture_ratio")).with("chamber_pressure", number(row, "chamber_pressure"));
        off(ask(&state).number("ideal_impulse_vacuum"), number(row, "ideal_impulse_vacuum"))
    }));
    report("PRP-V2", "ideal impulse in both streams of 22 engines, worst", 100.0 * worst);
}

#[test]
fn throats_come_out_as_built() {
    for name in ["RL10A-3-3A", "RL10A-3-3"] {
        let engine = RATED.iter().find(|engine| engine.name == name).expect("the engine is in the table");
        report("PRP-V3", &format!("throat diameter, {name}"), rated(engine, 0.0).number("throat_diameter"));
    }
}

/// The mean of four flights at sea level.
#[test]
fn the_redstones_engine_in_flight() {
    let value = of_the_nozzle(&rated(&REDSTONE, SEA_LEVEL));
    report("PRP-V31", "specific impulse at sea level of the Redstone A-7 against four flights", value);
}

/// The V-2's engine by the figures of the first firing's page, and the exit that the Viking's two published thrusts give.
#[test]
fn relatives_of_the_first_engine() {
    let v2 = question("PRP-M2").with("mixture_ratio", 158.0 / 128.0).with("chamber_pressure", 218.0 / 14.504 * BAR).with("area_ratio", 3.42);
    let v2 = ask(&v2.with("thrust_vacuum", 290e3).with("outside_pressure", SEA_LEVEL));
    report("FIR-V1", "specific impulse at sea level of the V-2's engine", of_the_nozzle(&v2));
    report("FIR-V1", "exit diameter of the first engine against the Viking's", ask(&question("PRP-M2")).number("exit_diameter"));
}

/// Eight nozzles at sea level: mixture ratio, chamber pressure in bar, area ratio.
#[rustfmt::skip]
const NOZZLES: [(&str, &str, f64, f64, f64); 8] = [
    ("the RS-25 at 67% power", "lox-lh2", 6.03, 126.9, 69.0),
    ("the J-2 at full thrust", "lox-lh2", 5.5, 52.6, 27.5),
    ("the J-2 at 39 atm", "lox-lh2", 5.5, 39.52, 27.5),
    ("the F-1", "lox-rp1", 2.27, 67.7, 16.0),
    ("the RL10B-2", "lox-lh2", 5.88, 43.6, 280.0),
    ("the RD-180 at 47% power", "lox-rp1", 2.72, 125.5, 36.87),
    ("the Merlin 1D at 57% power", "lox-rp1", 2.34, 55.3, 16.0),
    ("the Merlin with its vacuum nozzle", "lox-rp1", 2.34, 97.0, 165.0),
];

#[test]
fn the_jet_stays_on_the_wall_or_leaves_it() {
    for (name, propellants, mixture, pressure, area) in NOZZLES {
        let nozzle = question("PRP-M3").with("propellants", propellants).with("mixture_ratio", mixture);
        let nozzle = nozzle.with("chamber_pressure", pressure * BAR).with("area_ratio", area).with("outside_pressure", SEA_LEVEL);
        report("PRP-V5", &format!("{name} flows full at sea level"), ask(&nozzle).says("flows_full", "yes"));
    }
}

/// Thrust of the first engine's nozzle by PRP-M2: what the chamber gives in vacuum, less the outside pressure on the exit.
#[test]
fn thrust_follows_the_outside_pressure() {
    let at = |outside: f64| ask(&question("PRP-M2").with("outside_pressure", outside));
    let vacuum = at(0.0);
    let area = std::f64::consts::PI / 4.0 * vacuum.number("exit_diameter").powi(2);
    for (outside, name) in [(SEA_LEVEL, "at sea level"), (0.5 * SEA_LEVEL, "at half an atmosphere"), (0.1 * SEA_LEVEL, "at a tenth of an atmosphere")] {
        let wanted = vacuum.number("nozzle_thrust") - outside * area;
        report("PRP-V37", &format!("thrust {name} over that in vacuum less pressure times exit area"), at(outside).number("nozzle_thrust") / wanted);
    }
    report("PRP-V37", "thrust of the nozzle in vacuum", vacuum.number("nozzle_thrust") / 1e3);
    report("PRP-V37", "flow at sea level over flow in vacuum", at(SEA_LEVEL).number("total_flow") / vacuum.number("total_flow"));
    let margin = |outside: f64| ask(&question("PRP-M3").with("outside_pressure", outside)).number("separation_margin");
    report("PRP-V37", "hold on the nozzle's wall at half an atmosphere over that at sea level", margin(0.5 * SEA_LEVEL) / margin(SEA_LEVEL));
    let low = |outside: f64| ask(&question("PRP-M3").with("throttle", 0.17).with("mixture_ratio", 1.22).with("outside_pressure", outside));
    report("PRP-V37", "at 17% of its pressure the nozzle flows full in vacuum", low(0.0).says("flows_full", "yes"));
    report("PRP-V37", "at 17% of its pressure the jet leaves the wall at sea level", low(SEA_LEVEL).says("flows_full", "no"));
}
