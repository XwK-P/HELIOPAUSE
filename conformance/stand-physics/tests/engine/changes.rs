//! The table of single changes in article 03, section 3.4, asked of the models without the Bench. It is read from the page, so
//! a change of the page is a change of what is wanted here. `stand/tests` measures the same table on the Bench.

use std::fmt::Write;

use conformance_register::{largest, report};
use conformance_stand_physics::table::page;
use conformance_stand_physics::{BAR, SEA_LEVEL, ask, off, question};
use helio_record::Question;

const RPM: f64 = std::f64::consts::PI / 30.0;

/// The words at the beginning of a line, the value that they change, and what one unit of the page is in SI.
const NUMBERS: [(&str, &str, f64); 13] = [
    ("Chamber pressure", "chamber_pressure", BAR),
    ("Throat", "throat_diameter", 1e-3),
    ("Area ratio", "area_ratio", 1.0),
    ("Mixture ratio", "mixture_ratio", 1.0),
    ("Contraction ratio", "contraction_ratio", 1.0),
    ("Characteristic length", "characteristic_length", 1.0),
    ("Bell length", "bell_length", 1.0),
    ("Film cooling", "film_cooling", 1.0),
    ("Wall", "wall_thickness", 1e-3),
    ("Coolant speed", "coolant_speed", 1.0),
    ("Holes", "orifice_diameter", 1e-3),
    ("Injector drop", "injector_drop", 1.0),
    ("Lowest inlet", "pump_inlet_pressure", BAR),
];

/// Lines that name a word, or a number whose unit isn't after it.
fn named(change: &str) -> Option<(&'static str, &'static str)> {
    Some(match change {
        "Wall metal `copper-chromium`" => ("wall_material", "copper-chromium"),
        "Wall metal `steel-304l`" => ("wall_material", "steel-304l"),
        "Damping baffles" => ("damping", "baffles"),
        "Damping cavities" => ("damping", "cavities"),
        "Damping baffles and cavities" => ("damping", "baffles-and-cavities"),
        "Inducers fitted" => ("inducers", "fitted"),
        "Build conventional" => ("build", "conventional"),
        "Build light" => ("build", "light"),
        _ => return None,
    })
}

/// A question about the engine of one line.
fn engine(change: &str, model: &str) -> Question {
    let asked = question(model);
    if change == "**Supplied**" {
        return asked;
    }
    if let Some((name, word)) = named(change) {
        return asked.with(name, word);
    }
    if let Some(time) = change.strip_prefix("Peroxide ") {
        return asked.with("peroxide_time", first_number(time));
    }
    let (words, name, unit) =
        NUMBERS.into_iter().find(|(words, ..)| change.starts_with(words)).unwrap_or_else(|| panic!("the test doesn't know the line {change}"));
    asked.with(name, first_number(&change[words.len()..]) * unit)
}

fn first_number(text: &str) -> f64 {
    let number = text.split_whitespace().next().unwrap_or(text);
    number.replace(',', "").parse().unwrap_or_else(|_| panic!("no number in {text}"))
}

/// The lines of the table: its first cell and its numbers. Specific impulse has two in one cell.
fn lines() -> Vec<(String, Vec<f64>)> {
    let page = page("design/articles/03-liquid-engine.md");
    let table = page.split("| Change | Thrust, kN |").nth(1).expect("article 03 has the table of single changes");
    let rows = table.lines().skip(2).take_while(|line| line.starts_with('|'));
    rows.map(|line| {
        let mut cells = line.trim_matches('|').split('|').map(str::trim);
        let change = cells.next().expect("a line has a first cell").to_owned();
        let numbers = cells.flat_map(|cell| cell.split(", ")).map(first_number).collect();
        (change, numbers)
    })
    .collect()
}

#[test]
fn one_change_at_a_time() {
    let lines = lines();
    let columns = [
        "thrust",
        "specific impulse at sea level",
        "specific impulse in vacuum",
        "mass",
        "peroxide",
        "throat wall",
        "wall needed",
        "flux over burnout",
        "lowest pressure without chug",
        "tone index",
        "pump speed",
    ];
    let mut far = vec![Vec::new(); columns.len()];
    let mut said = String::new();
    for (change, wanted) in &lines {
        let of = |model: &str| ask(&engine(change, model));
        let (thrust, drawn, wall) = (ask(&engine(change, "PRP-M2").with("outside_pressure", SEA_LEVEL)), of("PRP-M4"), of("PRP-M6"));
        let found = [
            thrust.number("thrust") / 1e3,
            thrust.number("specific_impulse"),
            thrust.number("specific_impulse_vacuum"),
            drawn.number("dry_mass"),
            of("PRP-M5").number("turbine_flow"),
            wall.number("wall_temperature"),
            wall.number("wall_needed") * 1e3,
            wall.number("heat_flux") / wall.number("burnout_flux"),
            of("PRP-M9").number("chug_limit"),
            of("PRP-M10").number("tone_index"),
            of("PRP-M8").number("pump_speed") / RPM,
        ];
        for (column, (found, wanted)) in found.into_iter().zip(wanted).enumerate() {
            far[column].push(100.0 * off(found, *wanted));
            let _ = write!(said, "{found:.4} ");
        }
        let _ = writeln!(said, "for {change}");
    }
    println!("{said}");
    report("PRP-V49", "lines of the table that were asked", lines.len() as f64);
    for (column, name) in columns.into_iter().enumerate() {
        report("PRP-V49", &format!("{name}, worst line of the table"), largest(far[column].iter().copied()));
    }
}
