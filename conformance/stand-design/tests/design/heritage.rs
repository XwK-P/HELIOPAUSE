//! BEN-06: what keeps its Heritage.

use std::collections::BTreeSet;

use conformance_register::report;
use conformance_stand_design::article::{self, ALCOHOL, OXYGEN, content, family, names, work_out};
use helio_content::{Block, Chosen, Draft, Offered};

const ENGINE: [&str; 5] = ["chamber", "nozzle", "cooling", "pumps", "valves"];
const TANK: [&str; 4] = ["shell", "gas", "insulation", "outlet"];

/// The column "Touches" of docs/design/articles/03, sections 3.2 and 3.3.
const ENGINE_TOUCHES: [(&str, &[&str]); 18] = [
    ("wall_material", &["cooling"]),
    ("damping", &["chamber"]),
    ("inducers", &["pumps"]),
    ("build", &ENGINE),
    ("chamber_pressure", &ENGINE),
    ("throat_diameter", &ENGINE),
    ("area_ratio", &["nozzle", "cooling"]),
    ("mixture_ratio", &["chamber", "cooling", "pumps"]),
    ("contraction_ratio", &["chamber", "cooling", "pumps"]),
    ("characteristic_length", &["chamber", "cooling"]),
    ("bell_length", &["nozzle", "cooling"]),
    ("film_cooling", &["chamber", "cooling"]),
    ("wall_thickness", &["cooling"]),
    ("coolant_speed", &["cooling", "pumps"]),
    ("orifice_diameter", &["chamber"]),
    ("injector_drop", &["chamber", "pumps"]),
    ("pump_inlet_pressure", &["pumps"]),
    ("peroxide_time", &["pumps"]),
];
/// The same of 04, sections 4.2 and 4.3.
const TANK_TOUCHES: [(&str, &[&str]); 10] = [
    ("contents", &TANK),
    ("material", &["shell", "outlet"]),
    ("insulation", &["insulation"]),
    ("diameter", &TANK),
    ("barrel_length", &["shell", "insulation"]),
    ("barrel_skin", &["shell"]),
    ("dome_skin", &["shell"]),
    ("relief_pressure", &["shell", "gas"]),
    ("outlet_diameter", &["outlet"]),
    ("line_length", &["outlet"]),
];

fn block(draft: &Draft) -> Block {
    work_out(draft, None).expect("the supplied part closes").values.part("").expect("a part alone has the empty name").clone()
}

/// The subsystems that `differ` names too many, too few or twice.
fn wrong(one: &Block, other: &Block, touched: &[&str]) -> usize {
    let named = helio_design::differ(content(), one, other);
    let (named_set, wanted): (BTreeSet<&str>, BTreeSet<&str>) = (named.iter().map(String::as_str).collect(), touched.iter().copied().collect());
    let odd = named_set.symmetric_difference(&wanted).count() + named.len() - named_set.len();
    if odd != 0 {
        println!("  {named:?} and not {touched:?}");
    }
    odd
}

/// The block with each other thing that a value may be: for a number one step more and one less where its range has them, its two ends,
/// and for a choice every other name.
fn others(of: &Block, value: &str) -> Vec<Block> {
    let family = family(&of.family);
    let with = |chosen: Chosen| Block {
        values: of.values.iter().map(|(name, now)| (name.clone(), if name == value { chosen.clone() } else { now.clone() })).collect(),
        ..of.clone()
    };
    match (&of.values[value], family.offers(value, &names(family, &of.values))) {
        (Chosen::Steps(now), Some(Offered::Range(range))) => {
            [now + 1, now - 1, range.min, range.max]
                .into_iter()
                .filter(|steps| steps != now && (range.min..=range.max).contains(steps)) // not a limit: picks what to try
                .map(|steps| with(Chosen::Steps(steps)))
                .collect()
        }
        (Chosen::Name(now), Some(Offered::OneOf { names, .. })) => {
            names.iter().filter(|name| *name != now).map(|name| with(Chosen::Name(name.clone()))).collect()
        }
        other => panic!("{value} can't be changed: {other:?}"),
    }
}

fn each_value(what: &str, block: &Block, touches: &[(&str, &[&str])]) {
    for (value, touched) in touches {
        println!("{what}.{value}");
        let others = others(block, value);
        let odd: usize = others.iter().map(|other| wrong(block, other, touched) + wrong(other, block, touched)).sum();
        // A value that nothing else can be put for wasn't tested.
        let measured = if others.is_empty() { f64::NAN } else { odd as f64 };
        report("BEN-06", &format!("{what}.{value}: subsystems that are wrongly kept or changed"), measured);
    }
    let untouched: Vec<&String> = block.values.keys().filter(|name| !touches.iter().any(|(value, _)| value == name)).collect();
    let single = |name: &&&String| {
        let family = family(&block.family);
        matches!(family.offers(name, &names(family, &block.values)), Some(Offered::OneOf { names, .. }) if names.len() == 1)
    };
    let left_out: Vec<_> = untouched.iter().filter(|name| !single(name)).collect();
    println!("values that can be changed and that no test changes: {left_out:?}");
    report("BEN-06", &format!("{what}: values that can be changed and that no test changes"), left_out.len() as f64);
}

fn each_count(what: &str, block: &Block) {
    let family = family(&block.family);
    let mut odd = Vec::new();
    for (channel, count) in &block.sensors {
        for other in [count + 1, count.saturating_sub(1)].into_iter().filter(|other| other != count) {
            let other = Block {
                sensors: block.sensors.iter().map(|(name, now)| (name.clone(), if name == channel { other } else { *now })).collect(),
                ..block.clone()
            };
            // It is a new block, and every subsystem keeps its Heritage.
            odd.push(wrong(block, &other, &[]) + usize::from(block.hash(family) == other.hash(family)));
        }
    }
    let measured = if odd.is_empty() { f64::NAN } else { odd.iter().sum::<usize>() as f64 };
    report("BEN-06", &format!("{what}: subsystems that another number of sensors changes, and such blocks that are no new ones"), measured);
}

#[test]
fn a_change_of_the_engine_touches_what_the_document_says() {
    let engine = block(&article::engine(&[]));
    each_value("engine", &engine, &ENGINE_TOUCHES);
    each_count("engine", &engine);
}

#[test]
fn a_change_of_a_tank_touches_what_the_document_says() {
    let oxygen = block(&article::tank(&OXYGEN, &[]));
    each_value("tank", &oxygen, &TANK_TOUCHES);
    each_count("tank", &oxygen);
}

/// Several changes at once touch what each of them touches.
#[test]
fn changes_add_up() {
    let engine = block(&article::engine(&[]));
    let mut odd = 0;
    for (one, touched) in &ENGINE_TOUCHES {
        for (two, too) in &ENGINE_TOUCHES {
            if one != two {
                let changed = others(&others(&engine, one)[0], two);
                odd += wrong(&engine, &changed[0], &[*touched, *too].concat());
            }
        }
    }
    let same = wrong(&engine, &engine, &[]) + wrong(&block(&article::tank(&ALCOHOL, &[])), &block(&article::tank(&ALCOHOL, &[])), &[]);
    report("BEN-06", "engine: subsystems that are wrongly kept or changed when two values change, and when none does", (odd + same) as f64);
}
