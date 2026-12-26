//! IFC-07: lettering on the first panel at four text sizes.

use std::cmp::Ordering;

use conformance_ground::Dice;
use conformance_ground::panel::{Lettering, Panel, Shown};
use conformance_register::{report, smallest};

use super::{SCREEN, gauges, switches, view};

/// Lettering that runs off the panel, over other lettering or over the control of another channel.
fn clashes(shown: &Shown) -> usize {
    let all = shown.lettering();
    let outside = all.iter().filter(|l| !l.rect.lies_on(SCREEN)).count();
    let pairs = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    let over_control = |l: &&Lettering| shown.controls.iter().any(|c| l.of != *c.address && l.rect.overlaps(c.rect));
    outside + pairs.filter(|&(i, j)| all[i].rect.overlaps(all[j].rect)).count() + all.iter().filter(over_control).count()
}

/// How many numbers of a scale stand beside a tick but not among the lettering, where nobody checks how large they are.
fn unlettered(shown: &Shown, address: &str) -> usize {
    let mut words: Vec<String> = shown.lettering().into_iter().filter(|l| l.of == address).map(|l| l.words).collect();
    let mut missing = 0;
    for tick in shown.marks.iter().filter(|m| m["of"] == address && m["kind"] == "tick" && !m["label"].is_null()) {
        match words.iter().position(|w| tick["label"] == **w) {
            Some(at) => drop(words.swap_remove(at)),
            None => missing += 1,
        }
    }
    missing
}

#[test]
fn lettering_can_be_read_at_every_size() {
    let mut dice = Dice(7);
    let (mut capitals, mut clash, mut missing) = (Vec::new(), 0, 0);
    // The size of each channel's name at each text size.
    let mut names: Vec<Vec<f64>> = Vec::new();
    for text in [0.75, 1.0, 1.5, 2.0] {
        let (mut panel, _) = Panel::open(SCREEN, text, gauges(), switches());
        for _ in 0..20 {
            let shown = panel.view(&view(&mut dice));
            capitals.extend(shown.lettering().iter().map(|l| l.capital));
            clash += clashes(&shown);
            missing += panel.gauges.iter().map(|g| unlettered(&shown, &g.address)).sum::<usize>();
            missing += panel.channels().filter(|(address, name)| !shown.says(address, name)).count();
        }
        let last = panel.step();
        let name = |(address, name): (&str, &str)| {
            let pieces = last.lettering().into_iter().filter(|l| l.of == address && (name.contains(&l.words) || l.words.contains(name)));
            smallest(pieces.map(|l| l.capital))
        };
        names.push(panel.channels().map(name).collect());
    }
    let grows = |sizes: &[Vec<f64>]| sizes[0].iter().zip(&sizes[1]).filter(|(small, large)| large.total_cmp(small) != Ordering::Greater).count();
    let still: usize = names.windows(2).map(grows).sum();
    report("IFC-07", "smallest capital on the first panel at four text sizes", smallest(capitals));
    report("IFC-07", "pieces of lettering on the first panel cut off or overlapping", clash as f64);
    report("IFC-07", "names and numbers on the first panel that are missing, or names that don't grow with the text size", (missing + still) as f64);
}
