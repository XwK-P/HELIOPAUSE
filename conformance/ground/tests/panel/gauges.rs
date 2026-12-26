//! CON-20: a gauge says what the view says.

use conformance_ground::Dice;
use conformance_ground::gauge::{Dial, value};
use conformance_ground::panel::{Gauge, Lettering, Panel, Reading, Shown, View, shown};
use conformance_ground::program::numbers;
use conformance_register::{largest, report, smallest};

use super::{SCREEN, TEXTS, gauges, switches, view};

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

/// Whether a figure says this value of a gauge, to half of its last digit. Without a value it holds no number.
fn says(figure: &Lettering, gauge: &Gauge, reading: Option<f64>) -> bool {
    let Some(reading) = reading else { return !figure.holds_a_number() };
    let Some(printed) = value(&figure.words) else { return false };
    // How many digits are behind the point.
    let digits = figure.words.split('.').nth(1).into_iter().flat_map(str::chars).count();
    // A little more than half, because a double rarely holds the half itself.
    (printed - shown(gauge.unit, reading).0).abs() <= 0.500_001 * 0.1_f64.powf(digits as f64) // not a limit: whether a number is rounded right
}

/// How many printed numbers mislead whoever reads them. The number nearest to a tick with a label must be that label, every
/// other number must be a figure, and a figure must be the reading of its gauge.
fn misleading(now: &Shown, gauges: &[Gauge], readings: &[Option<f64>]) -> usize {
    let all = now.lettering();
    let (figures, printed): (Vec<&Lettering>, Vec<&Lettering>) = all.iter().filter(|l| l.is_figure || l.holds_a_number()).partition(|l| l.is_figure);
    let mut free = vec![true; printed.len()];
    let mut wrong = 0;
    for tick in now.marks.iter().filter(|m| m["kind"] == "tick" && !m["label"].is_null()) {
        let [x1, y1, x2, y2] = numbers(&tick["line"]);
        let away = |l: &Lettering| smallest([l.rect.away([x1, y1]), l.rect.away([x2, y2])]);
        let nearest = (0..printed.len()).min_by(|&a, &b| away(printed[a]).total_cmp(&away(printed[b]))); // not a limit: finds the nearest number
        let its_own = |&n: &usize| free[n] && printed[n].of == tick["of"] && tick["label"] == *printed[n].words;
        match nearest.filter(its_own) {
            Some(n) => free[n] = false,
            None => wrong += 1,
        }
    }
    let is_right = |f: &&&Lettering| gauges.iter().zip(readings).any(|(g, r)| f.of == *g.address && says(f, g, *r));
    wrong + free.iter().filter(|free| **free).count() + figures.len() - figures.iter().filter(is_right).count()
}

#[test]
fn a_gauge_reads_what_the_view_says() {
    let (mut dice, mut errors, mut wrong) = (Dice(20), Vec::new(), 0);
    for text in TEXTS {
        let (mut panel, first) = Panel::open(SCREEN, text, gauges(), switches());
        wrong += misleading(&first, &panel.gauges, &vec![None; panel.gauges.len()]);
        for _ in 0..150 {
            let view = view(&mut dice);
            let now = panel.view(&view);
            errors.extend(panel.gauges.iter().zip(&view.readings).map(|(g, r)| worst(&now, g, r)));
            wrong += misleading(&now, &panel.gauges, &view.readings.iter().map(|r| r.value).collect::<Vec<_>>());
        }
    }
    report("CON-20", "largest error of a gauge read off its lines", largest(errors));
    report("CON-20", "numbers on the first panel that aren't beside the tick they belong to, and figures that don't say the reading", wrong as f64);
}

/// Whether two drawings of one gauge differ.
fn differs(one: &Shown, other: &Shown, address: &str) -> bool {
    let of = |s: &Shown| s.marks.iter().filter(|m| m["of"] == address).cloned().collect::<Vec<_>>();
    of(one) != of(other)
}

#[test]
fn past_the_end_is_not_the_end() {
    let (mut panel, first) = Panel::open(SCREEN, 1.0, gauges(), switches());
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
    let unlike = |shown: &Shown, wanted: [usize; 3]| {
        let count = |g: &Gauge| ["needle", "plan pointer", "band edge"].map(|kind| shown.lines(&g.address, kind).len());
        panel.gauges.iter().filter(|g| count(g) != wanted).count()
    };
    let bare = unlike(&none, [0, 1, 2]) + unlike(&first, [0, 0, 0]);
    report("CON-20", "gauges that draw a needle without a reading, lose the plan or its band then, or draw one of them before the first view", bare as f64);
}
