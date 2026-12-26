//! CON-20: a gauge says what the view says.

use conformance_ground::Dice;
use conformance_ground::gauge::Dial;
use conformance_ground::panel::{Gauge, Panel, Reading, Shown, View, shown};
use conformance_register::{largest, report};

use super::{SCREEN, gauges, switches, view};

/// How far the lines of one kind are from the values they should point at, in percent of the scale. A line that is missing,
/// one too many or not on a ray from the pivot is no reading.
fn off(shown_now: &Shown, gauge: &Gauge, kind: &str, wanted: &[f64]) -> f64 {
    let dial = Dial::of(shown_now, &gauge.address);
    let lines = shown_now.lines(&gauge.address, kind);
    if lines.is_empty() && wanted.is_empty() {
        return 0.0;
    }
    if lines.len() != wanted.len() {
        println!("{}: {} lines of the kind {kind}", gauge.address, lines.len());
        return f64::NAN;
    }
    let [low, high] = gauge.scale.map(|end| shown(gauge.unit, end));
    let mut found: Vec<f64> = lines.iter().map(|&line| dial.read(line) + dial.slant(line) * (high - low)).collect();
    found.sort_by(f64::total_cmp);
    largest(found.iter().zip(wanted).map(|(found, wanted)| (found - shown(gauge.unit, *wanted)).abs() / (high - low) * 100.0))
}

/// Where the needle should point. It rests at the end of the scale that the value is past.
fn resting([low, high]: [f64; 2], value: f64) -> f64 {
    let mut in_order = [low, value, high];
    in_order.sort_by(f64::total_cmp);
    in_order[1]
}

/// The largest error of everything on one gauge, with the ends of its scale.
fn worst(now: &Shown, gauge: &Gauge, reading: &Reading) -> f64 {
    let needle: Vec<f64> = reading.value.map(|value| resting(gauge.scale, value)).into_iter().collect();
    let [low, high] = gauge.scale.map(|end| shown(gauge.unit, end));
    let ends = Dial::of(now, &gauge.address).ends();
    let scale = largest([ends[0] - low, ends[1] - high].map(f64::abs)) / (high - low) * 100.0;
    largest([scale, off(now, gauge, "needle", &needle), off(now, gauge, "plan pointer", &[reading.plan]), off(now, gauge, "band edge", &reading.band)])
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

/// One gauge's marks and whether they differ from another drawing of it.
fn differs(one: &Shown, other: &Shown, address: &str) -> bool {
    let of = |s: &Shown| s.marks.iter().filter(|m| m["of"] == address).cloned().collect::<Vec<_>>();
    of(one) != of(other)
}

#[test]
fn past_the_end_is_not_the_end() {
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let at = |panel: &mut Panel, value: fn([f64; 2]) -> Option<f64>| {
        let reading = |g: &Gauge| Reading {
            value: value(g.scale),
            plan: (g.scale[0] + g.scale[1]) / 2.0,
            band: [g.scale[0] * 0.6 + g.scale[1] * 0.4, g.scale[0] * 0.4 + g.scale[1] * 0.6],
        };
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
    // The needle's lines are counted with the other errors above. What a missing reading must not take along is the plan.
    let bare = |g: &&Gauge| {
        !none.lines(&g.address, "needle").is_empty() || none.lines(&g.address, "plan pointer").len() != 1 || none.lines(&g.address, "band edge").len() != 2
    };
    report("CON-20", "gauges without a reading that draw a needle or lose the plan or its band", panel.gauges.iter().filter(bare).count() as f64);
}
