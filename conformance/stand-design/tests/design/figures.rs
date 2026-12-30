//! BEN-01: twelve engines.

use conformance_register::{largest, report};
use conformance_stand_design::article::{self, Change, Set, Worked, work_out};
use conformance_stand_design::result::{COLD, figure, hours, off, part, value};
use conformance_stand_design::table::Table;
use conformance_stand_design::{BAR, KN, MM};
use helio_design::Design;
use helio_record::Unit;

pub const DESIGNS: [&[Change]; 12] = [
    &[],
    &[("chamber_pressure", Set::To(20.0 * BAR)), ("wall_thickness", Set::Auto)],
    &[("throat_diameter", Set::To(0.120))],
    &[("throat_diameter", Set::To(0.300)), ("area_ratio", Set::To(6.0)), ("wall_thickness", Set::Auto)],
    &[
        ("chamber_pressure", Set::To(30.0 * BAR)),
        ("wall_material", Set::Name("copper-chromium")),
        ("coolant_speed", Set::To(24.0)),
        ("wall_thickness", Set::Auto),
    ],
    &[("chamber_pressure", Set::To(18.0 * BAR)), ("wall_material", Set::Name("steel-304l")), ("wall_thickness", Set::Auto)],
    &[("orifice_diameter", Set::To(2.5 * MM)), ("damping", Set::Name("baffles"))],
    &[("build", Set::Name("light")), ("inducers", Set::Name("fitted"))],
    &[("build", Set::Name("conventional")), ("mixture_ratio", Set::To(1.10)), ("contraction_ratio", Set::To(2.0)), ("characteristic_length", Set::To(0.8))],
    &[("bell_length", Set::To(1.0)), ("film_cooling", Set::To(0.0)), ("injector_drop", Set::To(0.35)), ("damping", Set::Name("cavities"))],
    &[
        ("chamber_pressure", Set::To(60.0 * BAR)),
        ("wall_material", Set::Name("copper-chromium")),
        ("coolant_speed", Set::To(30.0)),
        ("wall_thickness", Set::To(6.0 * MM)),
    ],
    &[("chamber_pressure", Set::To(8.0 * BAR)), ("throat_diameter", Set::To(0.500)), ("area_ratio", Set::To(2.5))],
];

/// What stands in a row of the table.
enum Asks {
    /// A figure, and the printed unit in SI.
    Figure(&'static str, f64),
    /// A temperature, which counts from 293 K.
    Rise(&'static str),
    Ratio(&'static str, &'static str),
    /// A settled value.
    Value(&'static str, f64),
    Hours,
}

const ROWS: [(&str, Asks); 40] = [
    ("Thrust at sea level, kN", Asks::Figure("thrust", KN)),
    ("Thrust in vacuum, kN", Asks::Figure("thrust_vacuum", KN)),
    ("Specific impulse at sea level, s", Asks::Figure("specific_impulse", 1.0)),
    ("Specific impulse in vacuum, s", Asks::Figure("specific_impulse_vacuum", 1.0)),
    ("Oxygen, kg/s", Asks::Figure("oxygen_flow", 1.0)),
    ("Alcohol, kg/s", Asks::Figure("fuel_flow", 1.0)),
    ("Peroxide, kg/s", Asks::Figure("turbine_flow", 1.0)),
    ("All propellant, kg/s", Asks::Figure("total_flow", 1.0)),
    ("Peroxide aboard, kg", Asks::Figure("peroxide_mass", 1.0)),
    ("Dry mass, kg", Asks::Figure("dry_mass", 1.0)),
    ("Length, m", Asks::Figure("length", 1.0)),
    ("Chamber length, m", Asks::Figure("chamber_length", 1.0)),
    ("Exit diameter, m", Asks::Figure("exit_diameter", 1.0)),
    ("Chamber diameter, m", Asks::Figure("chamber_diameter", 1.0)),
    ("Hot wall above the throat, m²", Asks::Figure("chamber_area", 1.0)),
    ("Hot wall below the throat, m²", Asks::Figure("nozzle_area", 1.0)),
    ("Coolant passage, mm", Asks::Figure("coolant_gap", MM)),
    ("Wall, mm", Asks::Value("wall_thickness", MM)),
    ("Wall needed, mm", Asks::Figure("wall_needed", MM)),
    ("Coolant pushes on the wall with, bar", Asks::Figure("wall_load", BAR)),
    ("This wall holds, bar", Asks::Figure("wall_holds", BAR)),
    ("Outer wall, mm", Asks::Figure("outer_wall", MM)),
    ("Throat wall, K", Asks::Rise("wall_temperature")),
    ("Heat flux, MW/m²", Asks::Figure("heat_flux", 1e6)),
    ("Flux over burnout", Asks::Ratio("heat_flux", "burnout_flux")),
    ("Coolant out, K", Asks::Rise("coolant_temperature")),
    ("Coolant boils at, K", Asks::Rise("coolant_boiling")),
    ("Oxygen pump outlet, bar", Asks::Figure("oxygen_pump_pressure", BAR)),
    ("Alcohol pump outlet, bar", Asks::Figure("fuel_pump_pressure", BAR)),
    ("Pump power, kW", Asks::Figure("pump_power", 1e3)),
    ("Pump speed, rpm", Asks::Figure("pump_speed", core::f64::consts::TAU / 60.0)),
    ("Oxygen inlet needs, bar", Asks::Figure("oxygen_inlet_needed", BAR)),
    ("Alcohol inlet needs, bar", Asks::Figure("fuel_inlet_needed", BAR)),
    ("Chugs below, share of rated pressure", Asks::Figure("chug_limit", 1.0)),
    ("First tone, Hz", Asks::Figure("tone_frequency", 1.0)),
    ("Tone index", Asks::Figure("tone_index", 1.0)),
    ("Separation margin", Asks::Figure("separation_margin", 1.0)),
    ("Injector holes", Asks::Figure("injector_holes", 1.0)),
    ("Work to build, h", Asks::Hours),
    ("Sensors", Asks::Figure("sensor_count", 1.0)),
];

impl Asks {
    fn off(&self, worked: &Worked, printed: f64) -> f64 {
        let its = |id: &str| figure(&worked.design, "", id);
        match self {
            Asks::Figure(id, unit) => off(its(id) / unit, printed),
            Asks::Rise(id) => off(its(id) - COLD, printed - COLD),
            Asks::Ratio(top, bottom) => off(its(top) / its(bottom), printed),
            Asks::Value(name, unit) => off(worked.values.part("").map_or(f64::NAN, |block| value(block, name)) / unit, printed),
            Asks::Hours => off(hours(&worked.design, "", "build"), printed),
        }
    }
}

/// The figures of docs/design/articles/03, section 3.5, with their units. Areas have none yet in `helio_record::Unit`.
const FIGURES: [(&str, Option<Unit>); 37] = [
    ("thrust", Some(Unit::Newton)),
    ("thrust_vacuum", Some(Unit::Newton)),
    ("specific_impulse", Some(Unit::Second)),
    ("specific_impulse_vacuum", Some(Unit::Second)),
    ("total_flow", Some(Unit::KilogramPerSecond)),
    ("oxygen_flow", Some(Unit::KilogramPerSecond)),
    ("fuel_flow", Some(Unit::KilogramPerSecond)),
    ("turbine_flow", Some(Unit::KilogramPerSecond)),
    ("dry_mass", Some(Unit::Kilogram)),
    ("peroxide_mass", Some(Unit::Kilogram)),
    ("length", Some(Unit::Meter)),
    ("chamber_length", Some(Unit::Meter)),
    ("chamber_diameter", Some(Unit::Meter)),
    ("exit_diameter", Some(Unit::Meter)),
    ("chamber_area", None),
    ("nozzle_area", None),
    ("coolant_gap", Some(Unit::Meter)),
    ("wall_temperature", Some(Unit::Kelvin)),
    ("wall_needed", Some(Unit::Meter)),
    ("wall_load", Some(Unit::Pascal)),
    ("wall_holds", Some(Unit::Pascal)),
    ("outer_wall", Some(Unit::Meter)),
    ("heat_flux", Some(Unit::WattPerSquareMeter)),
    ("burnout_flux", Some(Unit::WattPerSquareMeter)),
    ("coolant_temperature", Some(Unit::Kelvin)),
    ("coolant_boiling", Some(Unit::Kelvin)),
    ("oxygen_pump_pressure", Some(Unit::Pascal)),
    ("fuel_pump_pressure", Some(Unit::Pascal)),
    ("pump_power", Some(Unit::Watt)),
    ("pump_speed", Some(Unit::RadianPerSecond)),
    ("oxygen_inlet_needed", Some(Unit::Pascal)),
    ("fuel_inlet_needed", Some(Unit::Pascal)),
    ("chug_limit", Some(Unit::Fraction)),
    ("tone_frequency", Some(Unit::Hertz)),
    ("tone_index", Some(Unit::Number)),
    ("separation_margin", Some(Unit::Number)),
    ("injector_holes", Some(Unit::Number)),
];

/// The figures that a part has too few or too many, or in another unit.
pub fn misnamed(design: &Design, name: &str, wanted: &[(&str, Option<Unit>)]) -> usize {
    let figures = &part(design, name).expect("the design has the part").figures;
    let wrong = |(id, unit): &&(&str, Option<Unit>)| {
        let its: Vec<Unit> = figures.iter().filter(|figure| figure.id == *id).map(|figure| figure.unit).collect();
        !matches!(its[..], [only] if unit.is_none_or(|unit| unit == only))
    };
    let missing: Vec<_> = wanted.iter().filter(wrong).collect();
    let unknown: Vec<_> = figures.iter().filter(|figure| !wanted.iter().any(|(id, _)| figure.id == *id)).map(|figure| &figure.id).collect();
    println!("missing, twice or in another unit: {missing:?}; in no table: {unknown:?}");
    missing.len() + unknown.len()
}

#[test]
fn twelve_engines_have_the_figures_of_the_table() {
    let mut table = Table::read(include_str!("../../tables/designs.txt"));
    // Section 3.5 has the number of sensors, which no value of the twelve changes.
    table.rows.push(conformance_stand_design::table::Row { name: "Sensors".into(), cells: vec!["21".into(); DESIGNS.len()] });
    table.has_rows(ROWS.iter().map(|(name, _)| *name));
    let designs = DESIGNS.map(|changes| work_out(&article::engine(changes), None));
    for (letter, design) in ('A'..).zip(&designs) {
        design.as_ref().inspect_err(|reasons| println!("design {letter} doesn't close: {reasons:?}")).ok();
    }
    for (row, asks) in &ROWS {
        let off = designs.iter().zip(table.row(row).numbers()).map(|(design, printed)| design.as_ref().map_or(f64::NAN, |worked| asks.off(worked, printed)));
        let all: Vec<f64> = off.collect();
        println!("{row}: {all:.2?}");
        report("BEN-01", &format!("largest difference from the table in designs A to L: {row}"), largest(all));
    }
}

#[test]
fn an_engine_has_exactly_the_figures_that_the_document_names() {
    let worked = work_out(&article::engine(&[]), None).expect("the supplied engine closes");
    let wanted: Vec<_> = FIGURES.into_iter().chain([("sensor_count", Some(Unit::Number))]).collect();
    report(
        "BEN-01",
        "figures of the supplied engine that are missing, stand twice, have another unit or are in no table",
        misnamed(&worked.design, "", &wanted) as f64,
    );
}

/// Section 3.10. Their sum stands in the table above.
#[test]
fn the_work_on_an_engine_is_split_as_the_document_says() {
    let printed = [("chamber", 874.0), ("nozzle", 400.0), ("cooling", 868.0), ("pumps", 1647.0), ("valves", 536.0), ("assembly", 568.0)];
    let worked = work_out(&article::engine(&[]), None).expect("the supplied engine closes");
    let build: Vec<_> = part(&worked.design, "").iter().flat_map(|part| &part.hours).filter(|entry| entry.table == "build").collect();
    println!("{build:?}");
    let its = |name: &str| build.iter().find(|entry| entry.entry == name).map_or(f64::NAN, |entry| entry.hours);
    report("BEN-01", "largest difference of an entry of the work to build the supplied engine", largest(printed.map(|(name, hours)| off(its(name), hours))));
    let unknown = build.iter().filter(|entry| !printed.iter().any(|(name, _)| entry.entry == *name)).count();
    report("BEN-01", "entries of the work to build the supplied engine that the document doesn't have", unknown as f64);
}
