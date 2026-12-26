//! CON-20: a gauge says what the view says.

use conformance_ground::Dice;
use conformance_ground::gauge::Dial;
use conformance_ground::panel::{Gauge, Panel, Reading, Shown, View, shown};
use conformance_register::{largest, report};

use super::{SCREEN, gauges, switches, view};

/// How far the lines of one kind are from the values they should point at, in the unit of the scale. A line that is missing
/// or one too many is no reading.
fn off(now: &Shown, dial: &Dial, gauge: &Gauge, kind: &str, wanted: &[f64]) -> Vec<f64> {
    let lines = now.lines(&gauge.address, kind);
    if lines.len() != wanted.len() {
        println!("{}: {} lines of the kind {kind}", gauge.address, lines.len());
        return vec![f64::NAN];
    }
    let [low, high] = dial.ends();
    let mut found: Vec<(f64, f64)> = lines.iter().map(|&line| (dial.read(line), dial.slant(line) * (high - low))).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.iter().zip(wanted).map(|((found, slant), &wanted)| (found - shown(gauge.unit, wanted).0).abs() + slant).collect()
}

/// Where the needle should point. It rests at the end of the scale that the value is past.
fn resting([low, high]: [f64; 2], value: f64) -> f64 {
    let mut in_order = [low, value, high];
    in_order.sort_by(f64::total_cmp);
    in_order[1]
}

/// The largest error of everything on one gauge in percent of its scale. Without its unit nobody can read it.
fn worst(now: &Shown, gauge: &Gauge, reading: &Reading) -> f64 {
    let dial = Dial::of(now, &gauge.address);
    let ([low, high], ends) = (gauge.scale.map(|end| shown(gauge.unit, end)), dial.ends());
    let mut errors = vec![(ends[0] - low.0).abs(), (ends[1] - high.0).abs()];
    errors.extend(dial.uneven());
    let needle: Vec<f64> = reading.value.map(|value| resting(gauge.scale, value)).into_iter().collect();
    for (kind, wanted) in [("needle", &needle[..]), ("plan pointer", &[reading.plan]), ("band edge", &reading.band)] {
        errors.extend(off(now, &dial, gauge, kind, wanted));
    }
    if now.says(&gauge.address, low.1) { largest(errors) / (high.0 - low.0) * 100.0 } else { f64::NAN }
}

#[test]
fn a_gauge_reads_what_the_view_says() {
    let (mut dice, mut errors) = (Dice(20), Vec::new());
    for text in [0.75, 1.0, 2.0] {
        let (mut panel, _) = Panel::open(SCREEN, text, gauges(), switches());
        for _ in 0..200 {
            let view = view(&mut dice);
            let now = panel.view(&view);
            errors.extend(panel.gauges.iter().zip(&view.readings).map(|(g, r)| worst(&now, g, r)));
        }
    }
    report("CON-20", "largest error of a gauge read off its lines", largest(errors));
}

/// Whether two drawings of one gauge differ.
fn differs(one: &Shown, other: &Shown, address: &str) -> bool {
    let of = |s: &Shown| s.marks.iter().filter(|m| m["of"] == address).cloned().collect::<Vec<_>>();
    of(one) != of(other)
}

#[test]
fn past_the_end_is_not_the_end() {
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    // Every gauge gets this value, with its plan in the middle of the scale.
    let at = |panel: &mut Panel, value: fn([f64; 2]) -> Option<f64>| {
        let share = |[low, high]: [f64; 2], share: f64| low + share * (high - low);
        let reading = |g: &Gauge| Reading { value: value(g.scale), plan: share(g.scale, 0.5), band: [share(g.scale, 0.4), share(g.scale, 0.6)] };
        let view = View { readings: panel.gauges.iter().map(reading).collect(), on: vec![false; panel.switches.len()] };
        panel.view(&view)
    };
    let low = at(&mut panel, |[low, _]| Some(low));
    let under = at(&mut panel, |[low, high]| Some(low - 0.01 * (high - low)));
    let high = at(&mut panel, |[_, high]| Some(high));
    let over = at(&mut panel, |[low, high]| Some(high + 0.01 * (high - low)));
    let none = at(&mut panel, |_| None);
    let same = |a: &Shown, b: &Shown| panel.gauges.iter().filter(|g| !differs(a, b, &g.address)).count();
    report("CON-20", "gauges that look the same past an end of the scale and at it", (same(&low, &under) + same(&high, &over)) as f64);
    let count = |g: &Gauge, kind: &str| none.lines(&g.address, kind).len();
    let bare = |g: &&Gauge| [count(g, "needle"), count(g, "plan pointer"), count(g, "band edge")] != [0, 1, 2];
    report("CON-20", "gauges without a reading that draw a needle or lose the plan or its band", panel.gauges.iter().filter(bare).count() as f64);
}
