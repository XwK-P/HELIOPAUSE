//! CON-22: a panel has no memory but its last view, its guards and its focus.

use conformance_ground::Dice;
use conformance_ground::panel::{Panel, Shown, View};
use conformance_register::report;

use super::{SCREEN, channels, open, view};

/// Builds a panel anew and brings it to the same view, guards and focus.
fn rebuilt(panel: &mut Panel, text: f64, view: &View, like: &Shown) -> Shown {
    panel.open_again(SCREEN, text);
    let mut now = panel.view(view);
    for guard in like.controls.iter().filter(|c| c.up == Some(true)) {
        now = panel.click(now.control(&guard.address, "guard").rect.middle());
    }
    for _ in 0..=like.controls.len() {
        if now.focus == like.focus {
            break;
        }
        now = panel.step();
    }
    now
}

/// Sends random inputs and views to one panel, and counts how often a new one draws something else. `fresh` is a program
/// that has already shown other panels, also with the other set of channels.
fn differing(dice: &mut Dice, fresh: &mut Panel, (set, text): (usize, f64), steps: usize) -> usize {
    let (mut old, mut shown) = open(set, text);
    (fresh.gauges, fresh.switches) = channels(set);
    let (mut last, mut differ) = (None, 0);
    for step in 0..steps {
        shown = match dice.pick(5) {
            0 => {
                let view = view(dice, &old);
                old.view(last.insert(view))
            }
            1 => old.step(),
            2 => old.accept(),
            3 => old.click([dice.between(0.0, f64::from(SCREEN[0])), dice.between(0.0, f64::from(SCREEN[1]))]),
            _ => old.click(shown.controls[dice.pick(shown.controls.len())].rect.middle()),
        };
        if let Some(last) = &last
            && (step % 100 == 0 || step + 1 == steps)
        {
            let again = rebuilt(fresh, text, last, &shown);
            differ += usize::from(again.marks != shown.marks || again.controls != shown.controls || again.focus != shown.focus);
        }
    }
    differ
}

#[test]
fn a_panel_built_anew_draws_the_same() {
    let mut dice = Dice(24);
    let (mut fresh, _) = open(0, 1.0);
    let runs = [((0, 0.75), 500), ((1, 2.0), 500), ((0, 1.0), 10_000), ((1, 1.5), 500)];
    let differ: usize = runs.map(|(panel, steps)| differing(&mut dice, &mut fresh, panel, steps)).iter().sum();
    report("CON-22", "panels that draw differently when they are built anew", differ as f64);
}
