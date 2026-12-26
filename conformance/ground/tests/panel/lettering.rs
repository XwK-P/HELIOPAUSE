//! IFC-07: lettering on the first panel at four text sizes.

use conformance_ground::Dice;
use conformance_ground::panel::{Panel, Rect, Shown};
use conformance_register::{report, smallest};

use super::{SCREEN, gauges, switches, view};

/// Lettering that runs off the panel, over other lettering or over a control that isn't its own.
fn clashes(shown: &Shown) -> usize {
    let all = shown.lettering();
    let panel = Rect { left: 0.0, top: 0.0, width: f64::from(SCREEN[0]), height: f64::from(SCREEN[1]) };
    // not a limit: whether a piece lies wholly on the panel
    let inside = |r: Rect| r.left >= 0.0 && r.top >= 0.0 && r.left + r.width <= panel.width && r.top + r.height <= panel.height;
    let outside = all.iter().filter(|(_, rect, _)| !inside(*rect)).count();
    let pairs = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    outside + pairs.filter(|&(i, j)| all[i].1.overlaps(all[j].1)).count()
}

#[test]
fn lettering_can_be_read_at_every_size() {
    let mut dice = Dice(7);
    let (mut capitals, mut clash) = (Vec::new(), 0);
    for text in [0.75, 1.0, 1.5, 2.0] {
        let (mut panel, _) = Panel::open(SCREEN, text, gauges(), switches());
        let shown = panel.view(&view(&mut dice));
        let lettering = shown.lettering();
        // Every channel has its name on the panel.
        let named = |name: &str| lettering.iter().any(|(words, _, _)| words.contains(name));
        let all_named = panel.gauges.iter().map(|g| g.name).chain(panel.switches.iter().map(|s| s.name)).all(named);
        capitals.extend(lettering.iter().map(|(_, _, capital)| if all_named { *capital } else { f64::NAN }));
        clash += clashes(&shown);
    }
    report("IFC-07", "smallest capital on the first panel at four text sizes", smallest(capitals.iter().copied()));
    report("IFC-07", "pieces of lettering on the first panel cut off or overlapping", if capitals.is_empty() { f64::NAN } else { clash as f64 });
}
