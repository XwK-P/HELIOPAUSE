//! BEN-03: every price is real.

use std::collections::BTreeMap;

use conformance_register::{largest, report, smallest};
use conformance_stand_design::article::{self, ALCOHOL, Change, ENGINE, OXYGEN, PARTS, Set, TANK, Worked, content, family, firing, names, part, work_out};
use conformance_stand_design::result::{figure, lines, name};
use helio_content::{Chosen, Offered};
use helio_design::Firing;
use helio_record::Value;

/// A skin's range begins where it stands, so it only moves up.
const SKINS: [&str; 2] = ["barrel_skin", "dome_skin"];

/// What can get worse, each as a number that grows when it does.
fn prices(worked: &Worked) -> BTreeMap<String, f64> {
    let design = &worked.design;
    let its = |part: &str, id: &str| figure(design, part, id);
    let work: f64 = design.parts.iter().flat_map(|part| &part.hours).map(|entry| entry.hours).sum();
    let mut all = BTreeMap::from([
        ("thrust".to_owned(), 1.0 / its("engine", "thrust")),
        ("thrust in vacuum".to_owned(), 1.0 / its("engine", "thrust_vacuum")),
        ("specific impulse".to_owned(), 1.0 / its("engine", "specific_impulse")),
        ("specific impulse in vacuum".to_owned(), 1.0 / its("engine", "specific_impulse_vacuum")),
        ("dry mass".to_owned(), PARTS.iter().map(|part| its(part, "dry_mass")).sum()),
        ("peroxide aboard".to_owned(), its("engine", "peroxide_mass")),
        ("hours".to_owned(), work),
        ("pressure for oxygen".to_owned(), its("engine", "oxygen_inlet_needed")),
        ("pressure for alcohol".to_owned(), its("engine", "fuel_inlet_needed")),
        ("oxygen lasts".to_owned(), 1.0 / its("oxygen", "burn_time")),
        ("alcohol lasts".to_owned(), 1.0 / its("alcohol", "burn_time")),
    ]);
    all.extend(lines(design).filter_map(|line| Some((name(line), line.used?[0]))));
    all
}

/// How much worse the worst of them got, in percent of what it was.
fn price(before: &BTreeMap<String, f64>, after: &BTreeMap<String, f64>, moved: &str) -> f64 {
    let more = |(item, before): (&String, &f64)| {
        let after = after.get(item).copied().unwrap_or(f64::NAN);
        let share = if before.to_bits() == after.to_bits() { 0.0 } else { 100.0 * (after / before - 1.0) };
        (share, item.clone())
    };
    let mut all: Vec<(f64, String)> = before.iter().map(more).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("  {moved}: {:.3?}", &all[..3]);
    largest(all.into_iter().map(|(share, _)| share))
}

/// The supplied plan, with no more in a tank than it holds.
fn plan_for(worked: &Worked) -> Firing {
    let mut firing = firing(&[]);
    for (tank, load) in [("oxygen", "oxygen_load"), ("alcohol", "alcohol_load")] {
        let holds = figure(&worked.design, tank, "capacity");
        if let Some(Value::Number(planned)) = firing.plan.get_mut(load) {
            *planned = planned.min(holds); // not a limit: the plan of docs/design/articles/05, section 5.4, drops to the capacity
        }
    }
    firing
}

fn with(which: &str, change: Option<Change>) -> Worked {
    let of = |part: &str| if part == which { change.into_iter().collect() } else { Vec::new() };
    let draft = article::article(&of("engine"), &of("oxygen"), &of("alcohol"));
    let first = work_out(&draft, None).unwrap_or_else(|reasons| panic!("{which} with {change:?} doesn't close: {reasons:?}"));
    let plan = plan_for(&first);
    work_out(&draft, Some(&plan)).unwrap_or_else(|reasons| panic!("{which} with {change:?} doesn't close with a plan: {reasons:?}"))
}

/// A tenth of the value it stands at, and on to the next whole step, both ways. Or every other name.
fn moves(which: &str, value: &'static str, stands: &Worked) -> Vec<Set> {
    let block = stands.values.part(which).expect("the article has the part");
    let family = family(&block.family);
    match (&block.values[value], family.offers(value, &names(family, &block.values))) {
        (Chosen::Steps(steps), _) => {
            let tenth = (steps + 9) / 10;
            let down = (!SKINS.contains(&value)).then_some(Set::Steps(steps - tenth));
            [Set::Steps(steps + tenth)].into_iter().chain(down).collect()
        }
        (Chosen::Name(now), Some(Offered::OneOf { names, .. })) => {
            names.iter().filter(|name| *name != now).map(|name| Set::Name(String::leak(name.clone()))).collect()
        }
        other => panic!("{which}.{value} can't be moved: {other:?}"),
    }
}

fn least(which: &str, values: &[&'static str]) {
    let stands = with("", None);
    let before = prices(&stands);
    for value in values {
        let moves = moves(which, value, &stands);
        let all: Vec<f64> = moves.iter().map(|set| price(&before, &prices(&with(which, Some((value, *set)))), &format!("{which}.{value} {set:?}"))).collect();
        report("BEN-03", &format!("{which}.{value}: how much worse the worst thing gets when it moves"), smallest(all));
    }
}

const ENGINES: [&str; 18] = [
    "wall_material",
    "damping",
    "inducers",
    "build",
    "chamber_pressure",
    "throat_diameter",
    "area_ratio",
    "mixture_ratio",
    "contraction_ratio",
    "characteristic_length",
    "bell_length",
    "film_cooling",
    "wall_thickness",
    "coolant_speed",
    "orifice_diameter",
    "injector_drop",
    "pump_inlet_pressure",
    "peroxide_time",
];
const TANKS: [&str; 8] = ["material", "diameter", "barrel_length", "barrel_skin", "dome_skin", "relief_pressure", "outlet_diameter", "line_length"];

#[test]
fn no_value_of_the_engine_moves_for_free() {
    least("engine", &ENGINES);
}

#[test]
fn no_value_of_the_oxygen_tank_moves_for_free() {
    least("oxygen", &TANKS);
    least("oxygen", &["insulation"]);
}

#[test]
fn no_value_of_the_alcohol_tank_moves_for_free() {
    least("alcohol", &TANKS);
}

/// A value that can be changed and that the lists above don't have would have no test.
#[test]
fn every_value_that_can_move_is_tried() {
    let untried = |id: &str, set: &[Change], tried: &[&str]| {
        let family = &content().families[id];
        let part = part(id, set);
        let can = |name: &str| match family.offers(name, &names(family, &part.values)) {
            Some(Offered::OneOf { names, .. }) => names.len() != 1,
            _ => true,
        };
        family
            .parameters
            .iter()
            .filter(|parameter| can(&parameter.name) && !tried.contains(&parameter.name.as_str()))
            .map(|parameter| parameter.name.clone())
            .collect::<Vec<_>>()
    };
    let engine = untried(ENGINE, &[], &ENGINES);
    let oxygen = untried(TANK, &OXYGEN, &[&TANKS[..], &["insulation", "contents"]].concat());
    let alcohol = untried(TANK, &ALCOHOL, &[&TANKS[..], &["contents"]].concat());
    println!("not tried: {engine:?} {oxygen:?} {alcohol:?}");
    report("BEN-03", "values of the supplied article that can be changed and that no test moves", (engine.len() + oxygen.len() + alcohol.len()) as f64);
}
