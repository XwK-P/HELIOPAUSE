//! IFC-07: lettering on the first panel at every text size.

use conformance_ground::Dice;
use conformance_ground::panel::{Lettering, Panel, Reading, Shown, View, shown};
use conformance_register::{report, smallest};

use super::places::{growth, still};
use super::{SCREEN, SETS, TEXTS, open, view};

/// Lettering that runs off the panel, over other lettering or over the control of another channel, or whose place is too small
/// for it, so that nobody knows what it runs over.
fn clashes(shown: &Shown) -> usize {
    let all = shown.lettering();
    let cut_off = all.iter().filter(|l| !l.rect.lies_on(SCREEN) || l.is_cramped()).count();
    let pairs = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    let over_control = |l: &&Lettering| shown.controls.iter().any(|c| l.of != *c.address && l.rect.overlaps(c.rect));
    cut_off + pairs.filter(|&(i, j)| all[i].rect.overlaps(all[j].rect)).count() + all.iter().filter(over_control).count()
}

/// The size of each channel's name, and of the smallest number, the unit and the figure of each gauge. Every gauge has a reading.
fn sizes(panel: &mut Panel) -> (Vec<f64>, Vec<f64>) {
    let middle = |[low, high]: [f64; 2]| Reading { value: Some((low + high) / 2.0), plan: (low + high) / 2.0, band: [low, high] };
    let view = View { readings: panel.gauges.iter().map(|g| middle(g.scale)).collect(), on: vec![false; panel.switches.len()] };
    let all = panel.view(&view).lettering();
    let size = |address: &str, is_meant: &dyn Fn(&Lettering) -> bool| smallest(all.iter().filter(|l| l.of == address && is_meant(l)).map(|l| l.capital));
    let names = panel.channels().map(|(address, name)| size(address, &|l| name.contains(&l.words) || l.words.contains(name))).collect();
    let others = panel.gauges.iter().flat_map(|g| {
        let unit = shown(g.unit, 0.0).1;
        let has_figure = all.iter().any(|l| l.of == g.address && l.is_figure);
        let figure = has_figure.then(|| size(&g.address, &|l| l.is_figure));
        let printed = [size(&g.address, &|l| !l.is_figure && l.holds_a_number()), size(&g.address, &|l| l.words.contains(unit))];
        printed.into_iter().chain(figure)
    });
    (names, others.collect())
}

/// What the test counts at every text size and with both sets of channels.
#[derive(Default)]
struct Counts {
    capitals: Vec<f64>,
    clash: usize,
    missing: usize,
    growth: Vec<f64>,
}

impl Counts {
    fn read(&mut self, dice: &mut Dice, panel: &mut Panel) {
        for step in 0..12 {
            let view = view(dice, panel);
            let mut now = panel.view(&view);
            if step == 9 {
                // From here on every guard is up, and may cover something else.
                now = panel.lift(now);
            }
            self.capitals.extend(now.lettering().iter().map(|l| l.capital));
            self.clash += clashes(&now);
            self.missing += panel.channels().filter(|(address, name)| !now.says(address, name)).count();
        }
    }
}

#[test]
fn lettering_can_be_read_at_every_size() {
    let (mut dice, mut counts) = (Dice(7), Counts::default());
    for set in SETS {
        let mut all: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        for text in TEXTS {
            let (mut panel, _) = open(set, text);
            counts.read(&mut dice, &mut panel);
            all.push(sizes(&mut panel));
        }
        for (n, pair) in all.windows(2).enumerate() {
            // Numbers and units may already be as small as they can be at the default size, which is the second.
            let others = if n == 0 { 0 } else { still(&pair[0].1, &pair[1].1) };
            counts.missing += still(&pair[0].0, &pair[1].0) + others;
        }
        for (n, text) in [(3, 1.5), (4, 2.0)] {
            counts.growth.extend(growth(&all[1].0, &all[n].0, text).into_iter().chain(growth(&all[1].1, &all[n].1, text)));
        }
    }
    report("IFC-07", "smallest capital on the first panel at five text sizes", smallest(counts.capitals));
    report("IFC-07", "pieces of lettering on the first panel cut off or overlapping", counts.clash as f64);
    report("IFC-07", "names on the first panel that are missing, and lettering that doesn't grow with the text size", counts.missing as f64);
    report("IFC-07", "least growth of lettering on the first panel, as a share of that of the text size", smallest(counts.growth));
}
