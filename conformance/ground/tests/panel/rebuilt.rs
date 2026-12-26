//! CON-22: a panel has no memory but its guards and its focus.

use conformance_ground::Dice;
use conformance_ground::panel::{Panel, Shown};
use conformance_register::report;

use super::{SCREEN, gauges, switches, view};

/// Builds a panel anew and brings it to the same view, guards and focus.
fn rebuilt(panel: &mut Panel, text: f64, view: &conformance_ground::panel::View, like: &Shown) -> Shown {
    panel.open_again(SCREEN, text);
    let mut now = panel.view(view);
    for guard in like.controls.iter().filter(|c| c.up == Some(true)) {
        now = panel.click(guard.rect.middle());
    }
    for _ in 0..=like.controls.len() {
        if now.focus == like.focus {
            break;
        }
        now = panel.step();
    }
    now
}

#[test]
fn a_panel_built_anew_draws_the_same() {
    let mut dice = Dice(24);
    let mut differ = 0;
    // 10,000 inputs and views in all, compared after every 100.
    for round in 0..4 {
        let text = [0.75, 1.0, 1.5, 2.0][round];
        let (mut old, _) = Panel::open(SCREEN, text, gauges(), switches());
        let (mut fresh, _) = Panel::open(SCREEN, text, gauges(), switches());
        let mut last = view(&mut dice);
        let mut shown = old.view(&last);
        for step in 1..=2500 {
            shown = match dice.pick(5) {
                0 => {
                    last = view(&mut dice);
                    old.view(&last)
                }
                1 => old.step(),
                2 => old.accept(),
                3 => old.click([dice.between(0.0, f64::from(SCREEN[0])), dice.between(0.0, f64::from(SCREEN[1]))]),
                _ => old.click(shown.controls[dice.pick(shown.controls.len())].rect.middle()),
            };
            if step % 100 == 0 {
                let again = rebuilt(&mut fresh, text, &last, &shown);
                differ += usize::from(again.marks != shown.marks || again.controls != shown.controls || again.focus != shown.focus);
            }
        }
    }
    report("CON-22", "panels that draw differently when they are built anew", differ as f64);
}
