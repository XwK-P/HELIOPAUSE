//! BEN-02: one change at a time.

use conformance_register::{largest, report};
use conformance_stand_design::article::{self, ALCOHOL, Change, OXYGEN, Set, Worked, firing, supplied, work_out};
use conformance_stand_design::result::{COLD, figure, hours, off, value};
use conformance_stand_design::table::Table;
use conformance_stand_design::{BAR, KN, MM};
use helio_content::Draft;
use helio_record::Unit;

use crate::figures::misnamed;

/// The rows of docs/design/articles/03, section 3.4.
const ENGINES: [(&str, &[Change]); 41] = [
    ("Supplied", &[]),
    ("Chamber pressure 13 bar", &[("chamber_pressure", Set::To(13.0 * BAR))]),
    ("Chamber pressure 20 bar", &[("chamber_pressure", Set::To(20.0 * BAR))]),
    ("Chamber pressure 25 bar", &[("chamber_pressure", Set::To(25.0 * BAR))]),
    ("Chamber pressure 30 bar", &[("chamber_pressure", Set::To(30.0 * BAR))]),
    ("Throat 120 mm", &[("throat_diameter", Set::To(0.120))]),
    ("Throat 200 mm", &[("throat_diameter", Set::To(0.200))]),
    ("Throat 300 mm", &[("throat_diameter", Set::To(0.300))]),
    ("Area ratio 3", &[("area_ratio", Set::To(3.0))]),
    ("Area ratio 6", &[("area_ratio", Set::To(6.0))]),
    ("Area ratio 10", &[("area_ratio", Set::To(10.0))]),
    ("Mixture ratio 1.1", &[("mixture_ratio", Set::To(1.1))]),
    ("Mixture ratio 1.5", &[("mixture_ratio", Set::To(1.5))]),
    ("Contraction ratio 2", &[("contraction_ratio", Set::To(2.0))]),
    ("Contraction ratio 4", &[("contraction_ratio", Set::To(4.0))]),
    ("Characteristic length 0.8 m", &[("characteristic_length", Set::To(0.8))]),
    ("Characteristic length 1.4 m", &[("characteristic_length", Set::To(1.4))]),
    ("Bell length 0.6", &[("bell_length", Set::To(0.6))]),
    ("Bell length 1.0", &[("bell_length", Set::To(1.0))]),
    ("Film cooling 0", &[("film_cooling", Set::To(0.0))]),
    ("Film cooling 0.18", &[("film_cooling", Set::To(0.18))]),
    ("Wall 1.5 mm", &[("wall_thickness", Set::To(1.5 * MM))]),
    ("Wall 4 mm", &[("wall_thickness", Set::To(4.0 * MM))]),
    ("Coolant speed 8 m/s", &[("coolant_speed", Set::To(8.0))]),
    ("Coolant speed 20 m/s", &[("coolant_speed", Set::To(20.0))]),
    ("Holes 2.5 mm", &[("orifice_diameter", Set::To(2.5 * MM))]),
    ("Holes 8 mm", &[("orifice_diameter", Set::To(8.0 * MM))]),
    ("Injector drop 0.18", &[("injector_drop", Set::To(0.18))]),
    ("Injector drop 0.35", &[("injector_drop", Set::To(0.35))]),
    ("Lowest inlet 1.3 bar", &[("pump_inlet_pressure", Set::To(1.3 * BAR))]),
    ("Lowest inlet 2.4 bar", &[("pump_inlet_pressure", Set::To(2.4 * BAR))]),
    ("Peroxide 30 s", &[("peroxide_time", Set::To(30.0))]),
    ("Peroxide 150 s", &[("peroxide_time", Set::To(150.0))]),
    ("Wall metal copper-chromium", &[("wall_material", Set::Name("copper-chromium"))]),
    ("Wall metal steel-304l", &[("wall_material", Set::Name("steel-304l"))]),
    ("Damping baffles", &[("damping", Set::Name("baffles"))]),
    ("Damping cavities", &[("damping", Set::Name("cavities"))]),
    ("Damping baffles and cavities", &[("damping", Set::Name("baffles-and-cavities"))]),
    ("Inducers fitted", &[("inducers", Set::Name("fitted"))]),
    ("Build conventional", &[("build", Set::Name("conventional"))]),
    ("Build light", &[("build", Set::Name("light"))]),
];

/// The rows of docs/design/articles/04, section 4.4, for the oxygen tank.
const TANKS: [(&str, &[Change]); 13] = [
    ("Supplied", &[]),
    ("Barrel 1.62 m", &[("barrel_length", Set::To(1.62))]),
    ("Diameter 1.50 m, barrel 0.18 m", &[("diameter", Set::To(1.50)), ("barrel_length", Set::To(0.18))]),
    ("Relief at 5 bar", &[("relief_pressure", Set::To(5.0 * BAR))]),
    ("Relief at 12 bar", &[("relief_pressure", Set::To(12.0 * BAR))]),
    ("Barrel skin 3.0 mm", &[("barrel_skin", Set::To(3.0 * MM))]),
    ("steel-304l", &[("material", Set::Name("steel-304l"))]),
    ("foam", &[("insulation", Set::Name("foam"))]),
    ("Outlet 70 mm", &[("outlet_diameter", Set::To(0.070))]),
    ("Outlet 150 mm", &[("outlet_diameter", Set::To(0.150))]),
    ("Line 6.0 m", &[("line_length", Set::To(6.0))]),
    ("No barrel", &[("barrel_length", Set::To(0.0))]),
    ("Diameter 1.50 m, barrel 0.18 m, foam", &[("diameter", Set::To(1.50)), ("barrel_length", Set::To(0.18)), ("insulation", Set::Name("foam"))]),
];

/// What a row of the first table prints, in its order.
fn engine_row(worked: &Worked) -> [f64; 12] {
    let its = |id: &str| figure(&worked.design, "", id);
    [
        its("thrust") / KN,
        its("specific_impulse"),
        its("specific_impulse_vacuum"),
        its("dry_mass"),
        its("turbine_flow"),
        its("wall_temperature") - COLD,
        its("wall_needed") / MM,
        its("heat_flux") / its("burnout_flux"),
        its("chug_limit"),
        its("tone_index"),
        its("pump_speed") * 60.0 / core::f64::consts::TAU,
        hours(&worked.design, "", "build"),
    ]
}

/// The same for the second.
fn tank_row(worked: &Worked) -> [f64; 9] {
    let its = |id: &str| figure(&worked.design, "", id);
    let skin = |name: &str| worked.values.part("").map_or(f64::NAN, |block| value(block, name)) / MM;
    [
        its("capacity"),
        skin("barrel_skin"),
        skin("dome_skin"),
        its("dry_mass"),
        its("burst_pressure") / BAR,
        its("crush_pressure") / BAR,
        its("rated_cycles"),
        its("boil_off") * 1e3,
        hours(&worked.design, "", "build"),
    ]
}

/// The largest difference of a row from the printed one, in percent, and not a number if nothing closes.
fn worst<const N: usize>(draft: &Draft, measured: fn(&Worked) -> [f64; N], printed: &[f64]) -> f64 {
    let worked = match work_out(draft, None) {
        Ok(worked) => worked,
        Err(reasons) => panic!("it doesn't close: {reasons:?}"),
    };
    if printed.len() != N {
        panic!("the row has {} numbers and not {N}", printed.len());
    }
    let all: Vec<f64> = measured(&worked).iter().zip(printed).map(|(measured, printed)| off(*measured, *printed)).collect();
    println!("{all:.2?}");
    largest(all)
}

#[test]
fn an_engine_with_one_change_has_the_figures_of_its_row() {
    let table = Table::read(include_str!("../../tables/changes.txt"));
    table.has_rows(ENGINES.iter().map(|(name, _)| *name));
    for (name, changes) in ENGINES {
        let mut printed = table.row(name).numbers();
        printed[5] -= COLD;
        let worst = worst(&article::engine(changes), engine_row, &printed);
        report("BEN-02", &format!("engine, {name}: largest difference from the printed row"), worst);
    }
}

/// The peroxide aboard and what its tank adds, as the text below the table of section 3.4 has them.
#[test]
fn the_peroxide_aboard_goes_with_its_time() {
    let mass = |time: f64| {
        let worked = work_out(&article::engine(&[("peroxide_time", Set::To(time))]), None).expect("the engine closes");
        ["peroxide_mass", "dry_mass"].map(|id| figure(&worked.design, "", id))
    };
    let ([short, light], [_, dry], [long, heavy]) = (mass(30.0), mass(75.0), mass(150.0));
    report("BEN-02", "peroxide aboard for 30 s", short);
    report("BEN-02", "peroxide aboard for 150 s", long);
    report("BEN-02", "dry mass with peroxide for 30 s, less that of the supplied engine", light - dry);
    report("BEN-02", "dry mass with peroxide for 150 s, less that of the supplied engine", heavy - dry);
}

#[test]
fn an_oxygen_tank_with_one_change_has_the_figures_of_its_row() {
    let table = Table::read(include_str!("../../tables/tank-changes.txt"));
    table.has_rows(TANKS.iter().map(|(name, _)| *name));
    for (name, changes) in TANKS {
        let mut printed = table.row(name).numbers();
        let draft = article::tank(&OXYGEN, changes);
        let mut measured: fn(&Worked) -> [f64; 9] = tank_row;
        if table.row(name).cells[5].starts_with("over") {
            // Any larger number will do.
            measured = |worked| {
                let mut row = tank_row(worked);
                row[6] = conformance_register::largest([0.0, 1.0 - row[6] / 1e8]);
                row
            };
            printed[6] = 0.0;
        }
        report("BEN-02", &format!("oxygen tank, {name}: largest difference from the printed row"), worst(&draft, measured, &printed));
    }
}

/// The figures of docs/design/articles/04, section 4.5, in its order. The dry masses are those of the sheet in 05, section 5.5, which
/// have a digit more.
fn all_of_a_tank(worked: &Worked) -> [f64; 11] {
    let its = |id: &str| figure(&worked.design, "", id);
    [
        its("volume"),
        its("capacity"),
        its("surface_area"),
        its("length"),
        its("dry_mass"),
        its("skin_needed") / MM,
        its("burst_pressure") / BAR,
        its("crush_pressure") / BAR,
        its("rated_cycles"),
        its("boil_off") * 1e3,
        its("sensor_count"),
    ]
}

/// Areas and volumes have no unit yet in `helio_record::Unit`.
const FIGURES: [(&str, Option<Unit>); 11] = [
    ("volume", None),
    ("capacity", Some(Unit::Kilogram)),
    ("surface_area", None),
    ("length", Some(Unit::Meter)),
    ("dry_mass", Some(Unit::Kilogram)),
    ("skin_needed", Some(Unit::Meter)),
    ("burst_pressure", Some(Unit::Pascal)),
    ("crush_pressure", Some(Unit::Pascal)),
    ("rated_cycles", Some(Unit::Number)),
    ("boil_off", Some(Unit::KilogramPerSecond)),
    ("sensor_count", Some(Unit::Number)),
];

#[test]
fn the_supplied_tanks_have_the_figures_of_their_table() {
    let oxygen = [1.557, 1723.0, 6.96, 1.90, 66.9, 0.55, 13.6, 0.112, 6.59e6, 69.6, 4.0];
    let alcohol = [1.605, 1332.0, 7.13, 1.95, 68.3, 0.51, 13.6, 0.107, 18.1e6, 0.0, 4.0];
    let (oxygen_tank, alcohol_tank) = (article::tank(&OXYGEN, &[]), article::tank(&ALCOHOL, &[]));
    report("BEN-02", "supplied oxygen tank: largest difference from its figures", worst(&oxygen_tank, all_of_a_tank, &oxygen));
    report("BEN-02", "supplied alcohol tank: largest difference from its figures", worst(&alcohol_tank, all_of_a_tank, &alcohol));
    let worked = work_out(&alcohol_tank, None).expect("the supplied tank closes");
    // An engine and a plan are what `burn_time`, `inlet_pressure` and `loaded_mass` need, so a tank alone has none of the three.
    report(
        "BEN-02",
        "figures of a tank alone that are missing, stand twice, have another unit or are in no table",
        misnamed(&worked.design, "", &FIGURES) as f64,
    );
}

/// An engine that drinks from a tank gives it `burn_time`, and a plan the other two.
#[test]
fn a_tank_with_an_engine_and_a_plan_has_three_figures_more() {
    let worked = work_out(&supplied(), Some(&firing(&[]))).expect("the supplied article closes");
    let more = [("burn_time", Some(Unit::Second)), ("inlet_pressure", Some(Unit::Pascal)), ("loaded_mass", Some(Unit::Kilogram))];
    let wanted: Vec<_> = FIGURES.into_iter().chain(more).collect();
    for (tank, printed) in [("oxygen", [65.8, 2.60, 1560.0]), ("alcohol", [66.2, 2.35, 1200.0])] {
        let its = |id: &str| figure(&worked.design, tank, id);
        let measured = [its("burn_time"), its("inlet_pressure") / BAR, its("loaded_mass")];
        println!("{tank}: {measured:?}");
        let off = measured.iter().zip(printed).map(|(measured, printed)| off(*measured, printed));
        report("BEN-02", &format!("{tank} tank of the supplied article: largest difference of its burn time, inlet pressure and load"), largest(off));
        report(
            "BEN-02",
            &format!("{tank} tank of the supplied article: figures that are missing, stand twice, have another unit or are in no table"),
            misnamed(&worked.design, tank, &wanted) as f64,
        );
    }
}
