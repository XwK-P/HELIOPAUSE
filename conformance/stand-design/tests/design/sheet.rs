//! BEN-05 and BEN-24: the Margin Sheet of the supplied article, and what it says of the plans that break it.

use conformance_register::{largest, report};
use conformance_stand_design::article::{Worked, firing, supplied, work_out};
use conformance_stand_design::result::{COLD, is_temperature, line, lines, name, off};
use conformance_stand_design::{BAR, KN};
use helio_view::bench::{LineState, MarginLine};

const RPM: f64 = core::f64::consts::TAU / 60.0;

/// How the share of the limit follows from the value and the limit (docs/design/articles/05, section 5.5, "Used").
#[derive(Clone, Copy)]
enum Limit {
    None,
    /// The value has to stay under it.
    Above(f64),
    /// It may not fall below this.
    Below(f64),
    /// What is left of a load. The share is that of the usable load that the plan asks for.
    Left(f64),
    /// The outside air never pushes on the tank.
    Never(f64),
}

/// A line as section 5.5 prints it: its name, the unit in SI, the value, the limit, and whether the head may name it.
type Printed = (&'static str, f64, f64, Limit, bool);

const SHEET: [Printed; 33] = [
    ("engine.dry-mass", 1.0, 234.1, Limit::None, false),
    ("engine.pump-power", 1e3, 133.0, Limit::None, false),
    ("engine.throat-wall", 1.0, 836.0, Limit::Above(1100.0), true),
    ("engine.burnout", 1e6, 8.68, Limit::Above(11.04), true),
    ("engine.coolant-outlet", 1.0, 350.0, Limit::Above(469.0), true),
    ("engine.turbine-gas", 1.0, 19.7, Limit::Above(49.2), true),
    ("engine.chamber-pressure", BAR, 17.44, Limit::Above(19.2), false),
    ("engine.pump-speed", RPM, 10_630.0, Limit::Above(11_930.0), false),
    ("engine.oxygen-suction", 1.0, 3.71, Limit::Below(1.0), true),
    ("engine.fuel-suction", 1.0, 2.02, Limit::Below(1.0), true),
    ("engine.chug", 1.0, 0.83, Limit::Above(1.0), true),
    ("engine.tone", 1.0, 0.313, Limit::Above(0.40), true),
    ("engine.separation", 1.0, 3.20, Limit::Below(1.0), true),
    ("engine.wall-strength", BAR, 16.9, Limit::Above(25.1), true),
    ("engine.wear", 1.0, 0.215, Limit::Above(0.8), true),
    ("oxygen.dry-mass", 1.0, 66.9, Limit::None, false),
    ("oxygen.left", 1.0, 747.0, Limit::Left(1560.0 - 50.0), true),
    ("oxygen.boil-off", 1e-3, 69.6, Limit::None, false),
    ("oxygen.relief", BAR, 2.40, Limit::Above(2.9), false),
    ("oxygen.skin", BAR, 3.11, Limit::Above(13.6), true),
    ("oxygen.outside-pressure", BAR, 1.39, Limit::Never(-0.112), true),
    ("oxygen.cycles", 1.0, 7.0, Limit::Above(6.59e6), true),
    ("alcohol.dry-mass", 1.0, 68.3, Limit::None, false),
    ("alcohol.left", 1.0, 576.0, Limit::Left(1200.0 - 38.0), true),
    ("alcohol.boil-off", 1e-3, 0.0, Limit::None, false),
    ("alcohol.relief", BAR, 2.20, Limit::Above(2.7), false),
    ("alcohol.skin", BAR, 2.86, Limit::Above(13.6), true),
    ("alcohol.outside-pressure", BAR, 1.19, Limit::Never(-0.107), true),
    ("alcohol.cycles", 1.0, 7.0, Limit::Above(18.1e6), true),
    ("instruments", 1.0, 5.8, Limit::None, false),
    ("electric-power", 1e3, 0.495, Limit::Above(5.0), true),
    ("nitrogen", 1.0, 5.13, Limit::Above(300.0), true),
    ("thrust-on-stand", KN, 93.8, Limit::Above(250.0), true),
];

/// Largest difference of a line from what is printed: its value, its limit and the share of it that is used.
fn off_by(line: Option<&MarginLine>, (name, unit, value, limit, _): &Printed) -> f64 {
    let Some(line) = line else {
        println!("{name}: missing");
        return f64::NAN;
    };
    let cold = if is_temperature(line.id.line) { COLD } else { 0.0 };
    let measured = line.value.center / unit;
    let (its_limit, its_share) = (line.limit.map_or(f64::NAN, |limit| limit / unit), line.used.map_or(f64::NAN, |used| used[0]));
    let mut all = vec![off(measured - cold, value - cold)];
    all.extend(match *limit {
        // The absent ones are counted by another row.
        Limit::None => vec![],
        Limit::Above(limit) => vec![off(its_limit - cold, limit - cold), off(its_share, (value - cold) / (limit - cold))],
        Limit::Below(limit) => vec![off(its_limit, limit), off(its_share, limit / value)],
        Limit::Left(usable) => vec![off(its_limit, 0.0), off(its_share, (usable - value) / usable)],
        Limit::Never(limit) => vec![off(its_limit, limit), off(its_share, 0.0)],
    });
    println!("{name}: {measured:.4}, limit {its_limit:.4}, used {its_share:.4}; off by {all:.2?} percent");
    largest(all)
}

fn sheet(plan: &[(&str, f64)]) -> Worked {
    work_out(&supplied(), Some(&firing(plan))).expect("the supplied article closes")
}

/// Whether two lines of one part, or of the whole, stand the other way around than in the document.
fn out_of_order(worked: &Worked) -> usize {
    let place = |line: &MarginLine| SHEET.iter().position(|(printed, ..)| *printed == name(line));
    let swapped = |lines: &[MarginLine]| lines.windows(2).filter(|two| place(&two[0]).cmp(&place(&two[1])) != std::cmp::Ordering::Less).count();
    worked.design.parts.iter().map(|part| swapped(&part.lines)).sum()
}

#[test]
fn the_sheet_of_the_supplied_article_is_the_printed_one() {
    let worked = sheet(&[]);
    for printed in &SHEET {
        report("BEN-05", &format!("{}: largest difference of value, limit and share used", printed.0), off_by(line(&worked.design, printed.0), printed));
    }
    let names: Vec<String> = lines(&worked.design).map(name).collect();
    let count = |wanted: &str| names.iter().filter(|name| *name == wanted).count();
    let odd: Vec<&String> = names.iter().filter(|name| count(name) != 1 || !SHEET.iter().any(|(printed, ..)| printed == name)).collect();
    println!("in no table, or twice: {odd:?}");
    report("BEN-05", "lines of the sheet that the document doesn't have, or that stand there twice", odd.len() as f64);
    report("BEN-05", "lines", names.len() as f64);
    report("BEN-05", "lines that stand in another order than in the document", out_of_order(&worked) as f64);
    let misplaced = lines(&worked.design)
        .filter(|line| !worked.design.parts.iter().any(|part| part.part == line.id.part.as_deref().unwrap_or("") && part.lines.contains(line)));
    report("BEN-05", "lines that stand under another part than their own", misplaced.count() as f64);
    let endless = |line: &&MarginLine| SHEET.iter().any(|printed| printed.0 == name(line) && matches!(printed.3, Limit::None));
    let limited = lines(&worked.design).filter(endless).filter(|line| (&line.limit, &line.used) != (&None, &None));
    report("BEN-05", "lines with a limit where the document has none", limited.count() as f64);
}

#[test]
fn nothing_is_past_a_limit_and_chugging_is_closest() {
    let worked = sheet(&[]);
    // not a limit: a line that names the second of its crossing has passed its limit
    let past: Vec<String> = lines(&worked.design).filter(|line| line.state() == LineState::Past || line.crossed.is_some()).map(name).collect();
    println!("past their limits: {past:?}");
    report("BEN-05", "lines past a limit", past.len() as f64);
    let wrong: Vec<&str> =
        SHEET.iter().filter(|(name, _, _, _, may)| line(&worked.design, name).map(|line| line.may_be_named) != Some(*may)).map(|printed| printed.0).collect();
    println!("the head may name them and shouldn't, or the other way around: {wrong:?}");
    report("BEN-05", "lines that the head of the sheet may name against the document", wrong.len() as f64);
    // By the center of each line, because the bands are the matter of BEN-25.
    let mut named: Vec<(f64, String)> =
        lines(&worked.design).filter(|line| line.may_be_named).map(|line| (line.used.map_or(f64::NAN, |used| used[0]), name(line))).collect();
    named.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("the closest: {:?}", &named[..3]);
    report("BEN-05", "names of the closest limit that aren't chug", named.iter().take(1).filter(|(_, name)| name != "engine.chug").count() as f64);
}

/// The first table of docs/design/articles/05, section 5.6: the plan, and for each line that is past its limit then the unit, the value,
/// the limit and, where the document says it, the second of the crossing.
type Broken = (&'static str, &'static [(&'static str, f64)], &'static [(&'static str, f64, f64, f64, Option<f64>)]);

const PLANS: [Broken; 5] = [
    ("throttle 0.70", &[("throttle", 0.70)], &[("engine.chug", 1.0, 0.83, 0.70, None)]),
    ("70 s with the supplied load", &[("duration", 70.0)], &[("oxygen.left", 1.0, -269.0, 0.0, Some(59.0)), ("alcohol.left", 1.0, -206.0, 0.0, Some(59.0))]),
    ("800 kg of alcohol for 45 s", &[("alcohol_load", 800.0), ("duration", 45.0)], &[("alcohol.left", 1.0, -118.0, 0.0, Some(39.0))]),
    ("igniter 0.12 s late", &[("igniter_delay", 0.12)], &[("engine.chamber-pressure", BAR, 39.1, 19.2, None)]),
    ("oxygen tank at 1.05 bar", &[("oxygen_pressure", 1.05 * BAR)], &[("engine.oxygen-suction", 1.0, 0.56, 1.0, None)]),
];

#[test]
fn a_plan_that_breaks_something_is_past_the_line_that_says_so() {
    for (what, plan, wanted) in &PLANS {
        let worked = sheet(plan);
        let past: Vec<String> = lines(&worked.design).filter(|line| line.state() == LineState::Past).map(name).collect();
        println!("{what}: past their limits are {past:?}");
        let off = wanted.iter().flat_map(|(name, unit, value, limit, crossed)| {
            let line = line(&worked.design, name);
            let its = |of: fn(&MarginLine) -> Option<f64>| line.and_then(of).unwrap_or(f64::NAN);
            let mut all = vec![off(its(|line| Some(line.value.center)) / unit, *value), off(its(|line| line.limit) / unit, *limit)];
            all.extend(crossed.map(|second| off(its(|line| line.crossed.map(|at| at.seconds())), second)));
            println!("  {name}: off by {all:.2?} percent");
            all
        });
        report("BEN-24", &format!("{what}: largest difference from a printed number"), largest(off));
        let missing = wanted.iter().filter(|(name, ..)| !past.iter().any(|past| past == name)).count();
        let others = past.iter().filter(|past| !wanted.iter().any(|(name, ..)| past == name)).count();
        report("BEN-24", &format!("{what}: lines past a limit that shouldn't be, and lines within that should be past"), (missing + others) as f64);
    }
}
