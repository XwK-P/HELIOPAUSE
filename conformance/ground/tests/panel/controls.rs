//! CON-21, IFC-08 and IFC-13: what a switch does, how large it is and what it takes to throw one with a guard.

use conformance_ground::Dice;
use conformance_ground::panel::{Command, Control, Panel, Rect, Shown, Switch};
use conformance_register::{report, smallest};

use super::{SCREEN, gauges, switches, view};

/// The commands that a click or an accept on this control should send.
fn wanted(before: &Shown, switches: &[Switch], on: &[bool], control: Option<&Control>, accepting: bool) -> Vec<Command> {
    let Some(control) = control.filter(|c| c.part == "switch") else { return Vec::new() };
    let (switch, on) = switches.iter().zip(on).find(|(s, _)| s.address == control.address).expect("every control belongs to a switch");
    let throws = before.is_free(switch) && !(accepting && switch.guarded);
    if throws { vec![Command { address: switch.address.clone(), to: !on }] } else { Vec::new() }
}

/// Some places to click: in the middle of each control, near its corners inside and outside, and anywhere.
fn place(dice: &mut Dice, shown: &Shown) -> [f64; 2] {
    let Rect { left, top, width, height } = shown.controls[dice.pick(shown.controls.len())].rect;
    match dice.pick(4) {
        0 | 1 => shown.controls[dice.pick(shown.controls.len())].rect.middle(),
        2 => [left + width * dice.between(-0.3, 1.3), top + height * dice.between(-0.3, 1.3)],
        _ => [dice.between(0.0, f64::from(SCREEN[0])), dice.between(0.0, f64::from(SCREEN[1]))],
    }
}

fn holds(rect: Rect, [x, y]: [f64; 2]) -> bool {
    // not a limit: whether a click lies on a control
    x > rect.left && x < rect.left + rect.width && y > rect.top && y < rect.top + rect.height
}

#[test]
fn only_a_throw_sends_a_command() {
    let mut dice = Dice(21);
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut view_now = view(&mut dice);
    let mut before = panel.view(&view_now);
    let (mut wrong, mut moved, mut thrown) = (0, 0, 0);
    for _ in 0..4000 {
        let step = dice.pick(10);
        if step == 0 {
            view_now = view(&mut dice);
            let now = panel.view(&view_now);
            wrong += now.commands.len();
            before = now;
            continue;
        }
        let (now, expected) = match step {
            1 | 2 => (panel.step(), Vec::new()),
            3 => {
                let focus = before.focus.as_ref().map(|(address, part)| before.control(address, part));
                (panel.accept(), wanted(&before, &panel.switches, &view_now.on, focus, true))
            }
            _ => {
                let at = place(&mut dice, &before);
                let hit = before.controls.iter().find(|c| holds(c.rect, at));
                (panel.click(at), wanted(&before, &panel.switches, &view_now.on, hit, false))
            }
        };
        thrown += expected.len();
        if now.commands != expected {
            println!("{:?} instead of {expected:?}", now.commands);
            wrong += 1;
        }
        moved += usize::from(now.moving() != before.moving());
        before = now;
    }
    println!("{thrown} throws");
    let measured = |count: usize| if thrown == 0 { f64::NAN } else { count as f64 };
    report("CON-21", "inputs and views that send another command than the throw they are", measured(wrong));
    report("CON-21", "inputs that move a needle, a pointer or a lever", measured(moved));
}

/// The lever shows the ordered position: one place for on, another for off, and nothing else moves it.
#[test]
fn a_lever_follows_the_view() {
    let mut dice = Dice(22);
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut wrong = 0;
    let mut seen: Vec<[Option<Vec<[f64; 4]>>; 2]> = vec![[None, None]; panel.switches.len()];
    for _ in 0..200 {
        let view = view(&mut dice);
        let now = panel.view(&view);
        for ((switch, on), seen) in panel.switches.iter().zip(&view.on).zip(&mut seen) {
            let lever = now.lines(&switch.address, "lever");
            let known = seen[usize::from(*on)].get_or_insert_with(|| lever.clone()).clone();
            wrong += usize::from(lever.is_empty() || lever != known || seen[usize::from(!on)].as_ref() == Some(&lever));
        }
    }
    report("CON-21", "views after which a lever is not in the ordered position", f64::from(u32::try_from(wrong).expect("a small count")));
}

#[test]
fn controls_are_large_enough_and_apart() {
    let (_, first) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let sides = first.controls.iter().flat_map(|c| [c.rect.width, c.rect.height]);
    report("IFC-08", "smallest side of a control on the first panel", smallest(sides));
    let pairs = (0..first.controls.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    let shared = pairs.filter(|&(i, j)| first.controls[i].rect.overlaps(first.controls[j].rect)).count();
    let guards = switches().iter().filter(|s| s.guarded).all(|s| first.control(&s.address, "guard").rect != first.control(&s.address, "switch").rect);
    report("IFC-08", "controls of the first panel that share a place, such as a guard and its switch", if guards { shared as f64 } else { f64::NAN });
}

#[test]
fn a_guard_takes_two_actions() {
    let (mut panel, first) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut dice = Dice(23);
    let mut view = view(&mut dice);
    view.on = vec![false; panel.switches.len()];
    let guarded: Vec<Switch> = panel.switches.iter().filter(|s| s.guarded).cloned().collect();
    let starts = |shown: &Shown| shown.focus.as_ref().is_some_and(|(address, _)| guarded.iter().any(|s| s.address == *address));
    let mut slips = usize::from(starts(&first));
    for switch in &guarded {
        slips += usize::from(starts(&panel.open_again(SCREEN, 1.0)));
        let shown = panel.view(&view);
        let [guard, lever] = ["guard", "switch"].map(|part| shown.control(&switch.address, part).rect.middle());
        // One action does nothing.
        slips += panel.click(lever).commands.len();
        // Lifting the guard is the first of two, and the input that accepts is not the second, wherever the focus is.
        slips += panel.click(guard).commands.len();
        for _ in 0..=shown.controls.len() {
            slips += panel.accept().commands.iter().filter(|c| guarded.iter().any(|s| s.address == c.address)).count();
            panel.step();
        }
        // The accepts may have moved guards. Put this one up, and throw.
        let mut now = panel.view(&view);
        if !now.is_free(switch) {
            now = panel.click(guard);
        }
        slips += now.commands.len();
        slips += usize::from(panel.click(lever).commands != [Command { address: switch.address.clone(), to: true }]);
    }
    report("IFC-13", "guarded switches of the first panel that have the first focus, answer to accept, or don't take exactly two actions", slips as f64);
}
