//! BEN-24: what the sheet says of other plans, designs, units and stands than the supplied ones.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::Arc;

use conformance_register::{largest, report};
use conformance_stand_design::article::{ALCOHOL, Change, ENGINE, OXYGEN, Set, TANK, Worked, article, firing, joined, part, range, work_out};
use conformance_stand_design::result::{COLD, is_temperature, line, lines, name, off, value};
use conformance_stand_design::table::Table;
use conformance_stand_design::{BAR, KN, MM};
use helio_content::{Chosen, Site};
use helio_design::{Design, Firing};
use helio_record::Counter;
use helio_view::bench::{LineState, MarginLine};

use crate::figures::DESIGNS;
use crate::sheet::{Limit, Printed, RPM, off_by};

/// What else is another one than in the supplied firing.
#[derive(Clone, Copy)]
enum Other {
    Nothing,
    /// How much of its rated life a unit has used, or how often it was filled.
    Used(&'static [(&'static str, Counter, f64)]),
    /// Nobody has named a unit, so all are new.
    New,
    /// Sensors of a part.
    Sensors(&'static [(&'static str, &'static str, u8)]),
    /// What a store of the Site still holds, kg.
    Left(&'static str, f64),
    /// Values of the stand itself, SI.
    Stand(&'static [(&'static str, f64)]),
}

/// What is printed for the supplied article with something changed.
struct Case {
    what: &'static str,
    engine: &'static [Change],
    oxygen: &'static [Change],
    alcohol: &'static [Change],
    plan: &'static [(&'static str, f64)],
    other: Other,
    /// Lines with the unit in SI, the value and, where it is printed beside it, the limit.
    lines: &'static [(&'static str, f64, f64, Option<f64>)],
    /// Those that are past their limit, and no others are.
    past: &'static [&'static str],
    /// The second in which a line passes its limit.
    crossed: &'static [(&'static str, f64)],
}

const SUPPLIED: Case = Case { what: "", engine: &[], oxygen: &[], alcohol: &[], plan: &[], other: Other::Nothing, lines: &[], past: &[], crossed: &[] };

/// The first table of docs/design/articles/05, section 5.6, then the one at the end of 5.5, then the last of 5.6. The last case follows
/// from the first table of 5.5: only a late igniter makes a spike, and the start goes to 1.09 times the rated 16 bar.
const CASES: [Case; 24] = [
    Case {
        what: "throttle 0.70",
        plan: &[("throttle", 0.70)],
        lines: &[
            ("engine.chug", 1.0, 0.83, Some(0.70)),
            ("engine.separation", 1.0, 2.24, Some(1.0)),
            ("thrust-on-stand", KN, 60.1, Some(250.0)),
            ("oxygen.left", 1.0, 976.0, Some(0.0)),
            ("alcohol.left", 1.0, 751.0, Some(0.0)),
        ],
        past: &["engine.chug"],
        ..SUPPLIED
    },
    Case {
        what: "70 s with the supplied load",
        plan: &[("duration", 70.0)],
        lines: &[("oxygen.left", 1.0, -269.0, Some(0.0)), ("alcohol.left", 1.0, -206.0, Some(0.0))],
        past: &["oxygen.left", "alcohol.left"],
        crossed: &[("oxygen.left", 59.0), ("alcohol.left", 59.0)],
        ..SUPPLIED
    },
    Case {
        what: "800 kg of alcohol for 45 s",
        plan: &[("alcohol_load", 800.0), ("duration", 45.0)],
        lines: &[("alcohol.left", 1.0, -118.0, Some(0.0))],
        past: &["alcohol.left"],
        crossed: &[("alcohol.left", 39.0)],
        ..SUPPLIED
    },
    Case {
        what: "igniter 0.12 s late",
        plan: &[("igniter_delay", 0.12)],
        lines: &[("engine.chamber-pressure", BAR, 39.1, Some(19.2))],
        past: &["engine.chamber-pressure"],
        ..SUPPLIED
    },
    Case {
        what: "oxygen tank at 1.05 bar",
        plan: &[("oxygen_pressure", 1.05 * BAR)],
        lines: &[("engine.oxygen-suction", 1.0, 0.56, Some(1.0))],
        past: &["engine.oxygen-suction"],
        ..SUPPLIED
    },
    Case {
        what: "mixture trim 0.10 for 50 s",
        plan: &[("mixture_trim", 0.10), ("duration", 50.0)],
        lines: &[("oxygen.left", 1.0, 187.0, Some(0.0)), ("alcohol.left", 1.0, 237.0, Some(0.0))],
        ..SUPPLIED
    },
    Case {
        what: "20 s with the tanks at 2.7 and 2.6 bar",
        plan: &[("duration", 20.0), ("oxygen_pressure", 2.7 * BAR), ("alcohol_pressure", 2.6 * BAR)],
        lines: &[
            ("oxygen.left", 1.0, 1002.0, Some(0.0)),
            ("alcohol.left", 1.0, 771.0, Some(0.0)),
            ("oxygen.relief", BAR, 2.70, Some(2.9)),
            ("alcohol.relief", BAR, 2.60, Some(2.7)),
            ("oxygen.outside-pressure", BAR, 1.69, None),
            ("alcohol.outside-pressure", BAR, 1.59, None),
            ("nitrogen", 1.0, 4.38, None),
            ("engine.turbine-gas", 1.0, 13.1, None),
        ],
        ..SUPPLIED
    },
    Case {
        what: "80 s",
        plan: &[("duration", 80.0)],
        lines: &[
            ("oxygen.left", 1.0, -523.0, Some(0.0)),
            ("alcohol.left", 1.0, -402.0, Some(0.0)),
            ("engine.turbine-gas", 1.0, 39.0, None),
            ("engine.wear", 1.0, 0.230, None),
        ],
        past: &["oxygen.left", "alcohol.left"],
        ..SUPPLIED
    },
    Case { what: "30 kg of alcohol", plan: &[("alcohol_load", 30.0)], lines: &[("alcohol.left", 1.0, -594.5, Some(0.0))], past: &["alcohol.left"], ..SUPPLIED },
    Case {
        what: "no alcohol, for 600 s",
        plan: &[("alcohol_load", 0.0), ("duration", 600.0)],
        lines: &[("oxygen.left", 1.0, -13_738.0, Some(0.0)), ("alcohol.left", 1.0, -11_767.0, Some(0.0))],
        past: &["oxygen.left", "alcohol.left"],
        ..SUPPLIED
    },
    Case {
        what: "oxygen tank at 1.05 bar with an outlet of 70 mm",
        oxygen: &[("outlet_diameter", Set::To(0.070))],
        plan: &[("oxygen_pressure", 1.05 * BAR)],
        lines: &[("engine.oxygen-suction", 1.0, -1.13, Some(1.0))],
        past: &["engine.oxygen-suction"],
        ..SUPPLIED
    },
    Case {
        what: "coolant at 6 m/s",
        engine: &[("coolant_speed", Set::To(6.0))],
        lines: &[("engine.burnout", 1e6, 8.73, Some(6.98))],
        past: &["engine.burnout"],
        ..SUPPLIED
    },
    Case {
        what: "an engine with 0.645 of a rated life used",
        other: Other::Used(&[("engine", Counter::Life, 0.645)]),
        lines: &[("engine.wear", 1.0, 0.86, Some(0.8))],
        past: &["engine.wear"],
        ..SUPPLIED
    },
    Case {
        what: "an alcohol tank that was filled 9 times",
        other: Other::Used(&[("alcohol", Counter::Fillings, 9.0)]),
        lines: &[("oxygen.cycles", 1.0, 7.0, None), ("alcohol.cycles", 1.0, 10.0, None)],
        ..SUPPLIED
    },
    Case {
        what: "three new units",
        other: Other::New,
        lines: &[("engine.wear", 1.0, 0.215, None), ("oxygen.cycles", 1.0, 1.0, None), ("alcohol.cycles", 1.0, 1.0, None)],
        ..SUPPLIED
    },
    Case {
        what: "three sensors more",
        other: Other::Sensors(&[("engine", "vibration", 3), ("oxygen", "shell_strain", 1)]),
        lines: &[("instruments", 1.0, 6.4, None), ("electric-power", 1e3, 0.510, None)],
        ..SUPPLIED
    },
    Case {
        what: "4 kg of nitrogen in store",
        other: Other::Left("nitrogen", 4.0),
        lines: &[("nitrogen", 1.0, 5.13, Some(4.0))],
        past: &["nitrogen"],
        ..SUPPLIED
    },
    Case {
        what: "a stand for 90 kN and 0.4 kW",
        other: Other::Stand(&[("thrust", 90.0 * KN), ("electric_power", 400.0)]),
        lines: &[("thrust-on-stand", KN, 93.8, Some(90.0)), ("electric-power", 1e3, 0.495, Some(0.4))],
        past: &["thrust-on-stand", "electric-power"],
        ..SUPPLIED
    },
    Case {
        what: "holes of 2.5 mm",
        engine: &[("orifice_diameter", Set::To(2.5 * MM))],
        lines: &[("engine.tone", 1.0, 0.63, Some(0.40))],
        past: &["engine.tone"],
        ..SUPPLIED
    },
    Case {
        what: "a wall of steel",
        engine: &[("wall_material", Set::Name("steel-304l"))],
        lines: &[("engine.throat-wall", 1.0, 1161.0, Some(1100.0))],
        past: &["engine.throat-wall"],
        ..SUPPLIED
    },
    Case {
        what: "a wall of 1.2 mm",
        engine: &[("wall_thickness", Set::To(1.2 * MM))],
        lines: &[("engine.wall-strength", BAR, 16.9, Some(13.6))],
        past: &["engine.wall-strength"],
        ..SUPPLIED
    },
    Case {
        what: "a bell with area ratio 12",
        engine: &[("area_ratio", Set::To(12.0))],
        lines: &[("engine.separation", 1.0, 0.89, Some(1.0))],
        past: &["engine.separation"],
        ..SUPPLIED
    },
    Case {
        what: "a thin alcohol tank of steel at 7.5 bar",
        alcohol: &[("material", Set::Name("steel-304l")), ("barrel_skin", Set::To(0.4 * MM)), ("relief_pressure", Set::To(8.0 * BAR))],
        plan: &[("alcohol_pressure", 7.5 * BAR)],
        lines: &[("alcohol.skin", BAR, 8.2, Some(4.8))],
        past: &["alcohol.skin"],
        ..SUPPLIED
    },
    Case { what: "the igniter 0.50 s ahead", plan: &[("igniter_delay", -0.50)], lines: &[("engine.chamber-pressure", BAR, 17.44, Some(19.2))], ..SUPPLIED },
];

/// The value nearest to this one that the stand can have.
fn stand_value(name: &str, si: f64) -> Chosen {
    let work = conformance_stand_design::article::content().works.get("base.test-stand").expect("packs/base has the work base.test-stand");
    Chosen::Steps(range(work, &BTreeMap::new(), name).step.nearest(si))
}

/// The firing of a case, and what the sheet says of it.
fn worked(case: &Case) -> Result<Worked, Vec<String>> {
    let mut parts = [part(ENGINE, case.engine), part(TANK, &[&OXYGEN, case.oxygen].concat()), part(TANK, &[&ALCOHOL, case.alcohol].concat())];
    let mut firing: Firing = firing(case.plan);
    match case.other {
        Other::Nothing => {}
        Other::Used(used) => {
            for (part, counter, amount) in used {
                firing.units.get_mut(*part).expect("the firing has all three units").used = vec![(*counter, *amount)];
            }
        }
        Other::New => firing.units.clear(),
        Other::Sensors(more) => {
            for (part, channel, count) in more {
                let at = conformance_stand_design::article::PARTS.iter().position(|name| name == part).expect("one of the three parts");
                parts[at].sensors.insert((*channel).into(), *count);
            }
        }
        Other::Left(store, left) => drop(firing.stores.insert(store.into(), left)),
        Other::Stand(values) => {
            let mut site = Site::clone(&firing.site);
            let stand = site.works.iter_mut().find(|work| work.name == firing.work).expect("the Site has the stand");
            values.iter().for_each(|(name, si)| drop(stand.values.insert((*name).into(), stand_value(name, *si))));
            firing.site = Arc::new(site);
        }
    }
    work_out(&joined(parts), Some(&firing))
}

fn past(design: &Design) -> Vec<String> {
    lines(design).filter(|line| line.state() == LineState::Past).map(name).collect()
}

/// Lines past a limit that shouldn't be, and lines within that should be past.
fn wrongly(past: &[String], wanted: &[&str]) -> usize {
    let missing = wanted.iter().filter(|name| !past.iter().any(|past| past == *name)).count();
    missing + past.iter().filter(|past| !wanted.contains(&past.as_str())).count()
}

/// How far the lines of a case are from what is printed, in percent.
fn off_printed(case: &Case, design: &Design) -> f64 {
    let of = |name: &str, read: fn(&MarginLine) -> Option<f64>| line(design, name).and_then(read).unwrap_or(f64::NAN);
    let printed = case.lines.iter().flat_map(|(name, unit, value, limit)| {
        let cold = if line(design, name).is_some_and(|line| is_temperature(line.id.line)) { COLD } else { 0.0 };
        let mut all = vec![off(of(name, |line| Some(line.value.center)) / unit - cold, value - cold)];
        all.extend(limit.map(|limit| off(of(name, |line| line.limit) / unit - cold, limit - cold)));
        println!("  {name}: off by {all:.2?} percent");
        all
    });
    let crossed = case.crossed.iter().map(|(name, second)| off(of(name, |line| line.crossed.map(|at| at.seconds())), *second));
    largest(printed.chain(crossed).collect::<Vec<_>>())
}

#[test]
fn the_sheet_answers_what_is_changed() {
    for case in &CASES {
        let what = case.what;
        let (off, wrong) = match worked(case) {
            Ok(worked) => {
                let past = past(&worked.design);
                println!("{what}: past their limits are {past:?}");
                (off_printed(case, &worked.design), wrongly(&past, case.past) as f64)
            }
            Err(reasons) => {
                println!("{what}: doesn't close, {reasons:?}");
                (f64::NAN, f64::NAN)
            }
        };
        report("BEN-24", &format!("{what}: largest difference from a printed number"), off);
        report("BEN-24", &format!("{what}: lines past a limit that shouldn't be, and lines within that should be past"), wrong);
    }
}

fn case(what: &str) -> &'static Case {
    CASES.iter().find(|case| case.what == what).expect("one of the cases above")
}

/// Section 5.5: a load smaller than what stays behind counts as more than any number.
#[test]
fn a_tank_with_nothing_to_give_comes_first() {
    let worked = worked(case("no alcohol, for 600 s")).expect("the supplied article closes");
    let used = |line: &MarginLine| line.used.map_or(f64::NAN, |used| used[0]);
    let first = line(&worked.design, "alcohol.left").map_or(f64::NAN, used);
    let others = lines(&worked.design).filter(|line| line.limit.is_some() && name(line) != "alcohol.left"); // not a limit: a line without one uses no share of it
    let rivals: Vec<String> = others.filter(|line| used(line).partial_cmp(&first) != Some(Ordering::Less)).map(name).collect(); // not a limit: which of two comes first
    println!("alcohol.left uses {first}, and no less does {rivals:?}");
    report("BEN-24", "no alcohol, for 600 s: lines that use as much of their limit as alcohol.left", rivals.len() as f64);
}

/// The seconds in which this line passes its limit, in each case where it does.
fn crossings(of: &[&str]) -> Vec<f64> {
    let cases = CASES.iter().flat_map(|case| case.past.iter().filter(|name| of.contains(name)).map(move |name| (case, *name)));
    let seconds = cases.map(|(case, name)| {
        let second = match worked(case) {
            Ok(worked) => line(&worked.design, name).and_then(|line| line.crossed).map_or(f64::NAN, |at| at.seconds()),
            Err(_) => f64::NAN,
        };
        println!("{}: {name} passes its limit after {second} s", case.what);
        second
    });
    seconds.collect()
}

/// docs/design/articles/02, section 2.5: by where a line is judged.
#[test]
fn a_line_names_the_moment_in_which_it_passes_its_limit() {
    let from_the_start =
        ["chug", "oxygen-suction", "burnout", "tone", "throat-wall", "wall-strength", "separation", "chamber-pressure"].map(|line| format!("engine.{line}"));
    let mut steady: Vec<&str> = from_the_start.iter().map(String::as_str).collect();
    steady.push("thrust-on-stand");
    let steady = crossings(&steady);
    report("BEN-24", "earliest second in which a line passes its limit that is judged while the engine runs", conformance_register::smallest(steady.clone()));
    report("BEN-24", "latest second in which a line passes its limit that is past it all the time", largest(steady));
    report("BEN-24", "latest second in which a line passes its limit that doesn't depend on the run", largest(crossings(&["alcohol.skin", "electric-power"])));
    let used_up = crossings(&["engine.wear", "nitrogen"]);
    report("BEN-24", "earliest second in which wear or nitrogen passes its limit", conformance_register::smallest(used_up.clone()));
    report("BEN-24", "latest second in which wear or nitrogen passes its limit in a run of 30 s", largest(used_up));
}

/// Section 3.8: how far behind the propellant the igniter lights, and the highest pressure over the rated one.
#[test]
fn a_late_igniter_brings_the_spike_of_the_table() {
    let table = [(0.05, 1.32), (0.07, 1.71), (0.08, 1.88), (0.10, 2.19), (0.12, 2.45)];
    let (mut all, mut wrong) = (Vec::new(), 0);
    for (delay, over) in table {
        let worked = work_out(&article(&[], &[], &[]), Some(&firing(&[("igniter_delay", delay)]))).expect("the supplied article closes");
        let highest = line(&worked.design, "engine.chamber-pressure").map_or(f64::NAN, |line| line.value.center / (16.0 * BAR));
        println!("{delay} s: {highest:.3} times the rated pressure");
        all.push(off(highest, over));
        wrong += wrongly(&past(&worked.design), &["engine.chamber-pressure"]);
    }
    report("BEN-24", "igniter behind the propellant: largest difference of the highest pressure from the table", largest(all));
    report("BEN-24", "igniter behind the propellant: lines past a limit that shouldn't be, and lines within that should be past", wrong as f64);
}

/// The lines that hang on the engine alone, by the rules of 5.5 from the figures that 3.12 prints.
fn engine_lines(worked: &Worked, at: usize, table: &Table) -> [Printed; 13] {
    let its = |row: &str| table.row(row).numbers()[at];
    let block = worked.values.part("engine").expect("the article has an engine");
    let is = |name: &str, wanted: &str| block.values.get(name) == Some(&Chosen::Name(wanted.into()));
    let rated = value(block, "chamber_pressure") / BAR;
    let hottest = if is("wall_material", "copper-chromium") { 800.0 } else { 1100.0 };
    let fastest =
        [("sturdy", 1.20), ("conventional", 1.15), ("light", 1.10)].into_iter().find(|(build, _)| is("build", build)).map_or(f64::NAN, |(_, times)| times);
    let speed = its("Pump speed, rpm");
    let burnout = 0.85 * its("Heat flux, MW/m²") / its("Flux over burnout");
    [
        ("engine.dry-mass", 1.0, its("Dry mass, kg"), Limit::None, false),
        ("engine.pump-power", 1e3, its("Pump power, kW"), Limit::None, false),
        ("engine.throat-wall", 1.0, its("Throat wall, K"), Limit::Above(hottest), true),
        ("engine.burnout", 1e6, its("Heat flux, MW/m²"), Limit::Above(burnout), true),
        ("engine.coolant-outlet", 1.0, its("Coolant out, K"), Limit::Above(its("Coolant boils at, K")), true),
        ("engine.turbine-gas", 1.0, 30.0 * its("Peroxide, kg/s"), Limit::Above(its("Peroxide aboard, kg")), true),
        ("engine.chamber-pressure", BAR, 1.09 * rated, Limit::Above(1.2 * rated), false),
        ("engine.pump-speed", RPM, 1.069 * speed, Limit::Above(fastest * speed), false),
        ("engine.chug", 1.0, its("Chugs below, share of rated pressure"), Limit::Above(1.0), true),
        ("engine.tone", 1.0, its("Tone index"), Limit::Above(0.40), true),
        ("engine.separation", 1.0, its("Separation margin"), Limit::Below(1.0), true),
        ("engine.wall-strength", BAR, its("Coolant pushes on the wall with, bar"), Limit::Above(its("This wall holds, bar")), true),
        ("thrust-on-stand", KN, its("Thrust at sea level, kN"), Limit::Above(250.0), true),
    ]
}

/// K gives more thrust than the stand holds, and L is as far from anything that could stand here.
#[test]
fn ten_engines_have_the_sheet_that_follows_from_their_figures() {
    let table = Table::read(include_str!("../../tables/designs.txt"));
    let (mut all, mut wrong): (BTreeMap<&str, Vec<f64>>, usize) = (BTreeMap::new(), 0);
    for (at, (letter, changes)) in ('A'..='J').zip(DESIGNS).enumerate() {
        let worked = work_out(&article(changes, &[], &[]), Some(&firing(&[]))).unwrap_or_else(|reasons| panic!("design {letter} doesn't close: {reasons:?}"));
        for printed in engine_lines(&worked, at, &table) {
            all.entry(printed.0).or_default().push(off_by(line(&worked.design, printed.0), &printed));
        }
        let past = past(&worked.design);
        println!("{letter}: past their limits are {past:?}");
        // Section 3.12 says it below its table.
        let wanted: &[&str] = match letter {
            'E' => &["engine.burnout", "engine.tone"],
            'F' => &["engine.throat-wall"],
            _ => &[],
        };
        wrong += wrongly(&past, wanted);
    }
    for (name, off) in all {
        report("BEN-24", &format!("engines A to J with the supplied plan, {name}: largest difference of value, limit and share used"), largest(off));
    }
    report("BEN-24", "engines A to J with the supplied plan: lines past a limit that shouldn't be, and lines within that should be past", wrong as f64);
}
