//! IFC-07: lettering on the first panel at four text sizes.

use conformance_ground::Dice;
use conformance_ground::panel::{Lettering, Panel, Reading, Shown, View, shown};
use conformance_register::{report, smallest};

use super::places::still;
use super::{SCREEN, TEXTS, gauges, switches, view};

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

#[test]
fn lettering_can_be_read_at_every_size() {
    let mut dice = Dice(7);
    let (mut capitals, mut clash, mut missing) = (Vec::new(), 0, 0);
    let mut before: Option<(f64, Vec<f64>, Vec<f64>)> = None;
    for text in TEXTS {
        let (mut panel, _) = Panel::open(SCREEN, text, gauges(), switches());
        for step in 0..24 {
            let mut now = panel.view(&view(&mut dice));
            if step == 20 {
                // From here on every guard is up, and may cover something else.
                now = panel.lift(now);
            }
            capitals.extend(now.lettering().iter().map(|l| l.capital));
            clash += clashes(&now);
            missing += panel.channels().filter(|(address, name)| !now.says(address, name)).count();
        }
        let (names, others) = sizes(&mut panel);
        if let Some((last, small_names, small_others)) = &before {
            missing += still(small_names, &names);
            // Numbers and units may already be as small as they can be at the default size.
            let from_default = *last >= 1.0; // not a limit: which of the four sizes it is
            missing += if from_default { still(small_others, &others) } else { 0 };
        }
        before = Some((text, names, others));
    }
    report("IFC-07", "smallest capital on the first panel at four text sizes", smallest(capitals));
    report("IFC-07", "pieces of lettering on the first panel cut off or overlapping", clash as f64);
    report("IFC-07", "names on the first panel that are missing, and lettering that doesn't grow with the text size", missing as f64);
}
