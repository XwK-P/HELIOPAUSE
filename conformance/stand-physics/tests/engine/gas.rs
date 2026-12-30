//! PRP-M1 against NASA's CEA program: what the propellants burn to, for all seven pairs, and what peroxide falls apart into.

use conformance_register::{largest, report};
use conformance_stand_physics::table::Table;
use conformance_stand_physics::{BAR, Reply, ask, off, question};

const PAIRS: [&str; 7] = ["lox-ethanol75", "lox-rp1", "lox-lch4", "lox-lh2", "nto-mmh", "nto-udmh", "nto-a50"];

fn hot_gas() -> Table {
    Table::read(include_str!("../../data/hot-gas.csv"))
}

fn burn(pair: &str, mixture: f64, pressure: f64, area: f64) -> Reply {
    let state = question("PRP-M1").with("propellants", pair).with("mixture_ratio", mixture);
    ask(&state.with("chamber_pressure", pressure).with("area_ratio", area))
}

/// One pair of propellants at 14 conditions of real engines: mixture ratio, bar, area ratio, and what the row is called.
#[rustfmt::skip]
const CONDITIONS: [(&str, f64, f64, f64, &str); 14] = [
    ("lox-rp1", 2.27, 67.7, 16.0, "kerosene as in the F-1"),
    ("lox-lh2", 5.5, 52.6, 27.5, "hydrogen as in the J-2"),
    ("lox-lh2", 6.03, 206.4, 69.0, "hydrogen as in the RS-25"),
    ("lox-lh2", 5.88, 43.6, 280.0, "hydrogen as in the RL10B-2"),
    ("lox-lch4", 3.6, 300.0, 34.34, "methane as in the Raptor 2"),
    ("lox-rp1", 2.72, 257.0, 36.4, "kerosene as in the RD-180"),
    ("nto-udmh", 2.67, 147.0, 26.2, "UDMH as in the RD-253"),
    ("nto-a50", 1.6, 7.1, 47.5, "Aerozine-50 as in the Apollo descent engine"),
    ("lox-rp1", 1.16, 67.7, 16.0, "the wall layer of the F-1"),
    ("lox-rp1", 1.291, 267.0, 36.87, "the wall layer of the RD-180"),
    ("lox-lch4", 1.5, 300.0, 34.34, "the wall layer of the Raptor 2"),
    ("nto-a50", 0.96, 7.6, 47.5, "the wall layer of the Apollo descent engine"),
    ("lox-ethanol75", 1.324, 21.93, 3.61, "alcohol as in the Redstone A-7"),
    ("lox-ethanol75", 0.807, 21.93, 3.61, "the wall layer of the Redstone A-7"),
];

#[test]
fn burns_as_nasa_says_at_fourteen_conditions() {
    for (pair, mixture, pressure, area, name) in CONDITIONS {
        let gas = burn(pair, mixture, pressure * BAR, area);
        report("PRP-V1", &format!("characteristic velocity of {name}"), gas.number("characteristic_velocity"));
        report("PRP-V1", &format!("ideal impulse in vacuum of {name}"), gas.number("ideal_impulse_vacuum"));
    }
}

/// How far the model is from the program at worst, in percent, in one column over all states of a set. Mole fractions come as
/// a difference and not as a share.
struct Worst {
    table: Table,
    replies: Vec<Reply>,
    rows: Vec<Vec<String>>,
}

impl Worst {
    fn of(set: &str, pair: Option<&str>) -> Worst {
        let table = hot_gas();
        let chosen = |row: &Vec<String>| table.text(row, "set") == set && pair.is_none_or(|p| table.text(row, "propellants") == p);
        let rows: Vec<_> = table.rows.iter().filter(|row| chosen(row)).cloned().collect();
        let at = |row: &[String], column: &str| table.number(row, column);
        let state = |row: &Vec<String>| {
            burn(table.text(row, "propellants"), at(row, "mixture_ratio"), at(row, "chamber_pressure"), at(row, "area_ratio"))
        };
        Worst { replies: rows.iter().map(state).collect(), rows, table }
    }

    fn percent(&self, column: &str) -> f64 {
        let pairs = self.rows.iter().zip(&self.replies);
        100.0 * largest(pairs.map(|(row, reply)| off(reply.number(column), self.table.number(row, column))))
    }

    /// The worst share by mole at the exit, of all gases that the pair makes. A gas that the model doesn't name has to be rare.
    fn share(&self) -> f64 {
        let names = ["h2o", "co2", "co", "h2", "n2", "o2", "oh", "h", "o", "no", "ch4"].map(|gas| format!("share_{gas}"));
        let pairs = self.rows.iter().zip(&self.replies);
        largest(pairs.flat_map(|(row, reply)| {
            names.each_ref().map(|name| (reply.number(name) - self.table.number(row, name)).abs())
        }))
    }
}

#[test]
fn reads_between_the_points_of_its_tables() {
    for pair in PAIRS {
        let worst = Worst::of("anywhere", Some(pair));
        let (speed, impulse) = (worst.percent("characteristic_velocity"), worst.percent("ideal_impulse_vacuum"));
        report("PRP-V32", &format!("characteristic velocity, worst of 60 states of {pair}"), speed);
        report("PRP-V32", &format!("ideal impulse in vacuum, worst of 60 states of {pair}"), impulse);
        report("PRP-V32", &format!("share of a gas at the exit, worst of 60 states of {pair}"), worst.share());
    }
}

#[test]
fn reads_between_the_points_where_the_gas_changes_fastest() {
    let worst = Worst::of("hard", None);
    for (column, name) in [
        ("chamber_temperature", "chamber temperature"),
        ("chamber_molar_mass", "molar mass in the chamber"),
        ("chamber_gamma_s", "isentropic exponent in the chamber"),
        ("chamber_sound_speed", "sound speed in the chamber"),
        ("chamber_heat_capacity_frozen", "frozen heat capacity in the chamber"),
        ("chamber_heat_capacity", "equilibrium heat capacity in the chamber"),
        ("characteristic_velocity", "characteristic velocity"),
        ("ideal_impulse_vacuum", "ideal impulse in vacuum"),
        ("frozen_over_shifting", "frozen over shifting impulse"),
        ("exit_molar_mass", "molar mass at the exit"),
        ("exit_pressure", "exit pressure"),
        ("exit_temperature", "exit temperature"),
        ("exit_mach", "exit Mach number"),
        ("gamma_s_exit", "isentropic exponent at the exit"),
        ("chamber_viscosity", "viscosity in the chamber against kinetic theory"),
    ] {
        report("PRP-V32", &format!("{name}, worst of 2,100 hard states"), worst.percent(column));
    }
    report("PRP-V32", "share of a gas at the exit, worst of 2,100 hard states", worst.share());
}

#[test]
fn reads_the_two_worst_places() {
    let worst = Worst::of("worst", None);
    let value = largest([worst.percent("characteristic_velocity"), worst.percent("ideal_impulse_vacuum")]);
    report("PRP-V2", "worse of characteristic velocity and impulse in the two worst places", value);
}

/// The thrust coefficient belongs to the other two, and the edge of the table is told and held.
#[test]
fn stays_consistent_and_says_where_its_table_ends() {
    let gas = burn("lox-ethanol75", 1.3, 16.0 * BAR, 4.0);
    let made = gas.number("characteristic_velocity") * gas.number("thrust_coefficient_vacuum") / conformance_stand_physics::G0;
    report("PRP-V38", "impulse from characteristic velocity and thrust coefficient over the ideal one", made / gas.number("ideal_impulse_vacuum"));
    report("PRP-V38", "a mixture inside the table is told as inside", gas.says("outside_table", "no"));
    let beyond = burn("lox-ethanol75", 2.4, 16.0 * BAR, 4.0);
    report("PRP-V38", "a mixture past the table is told as outside", beyond.says("outside_table", "yes"));
    let edge = burn("lox-ethanol75", 2.0, 16.0 * BAR, 4.0);
    let held = beyond.number("characteristic_velocity") / edge.number("characteristic_velocity");
    report("PRP-V38", "characteristic velocity past the edge of the table over that at the edge", held);
}

fn decompose(strength: f64) -> Reply {
    ask(&question("PRP-M1").with("propellants", "peroxide").with("peroxide_strength", strength))
}

#[test]
fn peroxide_drives_the_turbine() {
    // 750 °F at the turbine of the Redstone's engine.
    report("PRP-V34", "gas from 76% peroxide, as at the Redstone's turbine", decompose(0.76).number("chamber_temperature"));
    let table = Table::read(include_str!("../../data/peroxide.csv"));
    let replies: Vec<_> = table.rows.iter().map(|row| (row, decompose(table.number(row, "peroxide_strength")))).collect();
    let worst = |column: &str| 100.0 * largest(replies.iter().map(|(row, gas)| off(gas.number(column), table.number(row, column))));
    for (column, name) in [
        ("chamber_temperature", "temperature"),
        ("chamber_molar_mass", "molar mass"),
        ("chamber_gamma_s", "isentropic exponent"),
        ("chamber_heat_capacity", "heat capacity"),
        ("chamber_sound_speed", "sound speed"),
        ("steam_share", "share of steam"),
        ("chamber_viscosity", "viscosity against kinetic theory"),
    ] {
        report("PRP-V34", &format!("{name} of decomposed peroxide, worst of 16 strengths"), worst(column));
    }
    // A gas that keeps its composition, so its characteristic velocity follows from three of its values.
    let speed = |row: &[String]| {
        let (t, m, g) = (table.number(row, "chamber_temperature"), table.number(row, "chamber_molar_mass"), table.number(row, "chamber_gamma_s"));
        (8.314_462_618 * t / m / g).sqrt() * (g / 2.0 + 0.5).powf((g + 1.0) / 2.0 / (g - 1.0))
    };
    let value = 100.0 * largest(replies.iter().map(|(row, gas)| off(gas.number("characteristic_velocity"), speed(row))));
    report("PRP-V34", "characteristic velocity of decomposed peroxide, worst of 16 strengths", value);
}
