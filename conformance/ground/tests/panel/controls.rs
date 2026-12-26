//! CON-21, IFC-08 and IFC-13: what a switch does, how large it is and what it takes to throw one with a guard.

use std::cmp::Ordering;

use conformance_ground::Dice;
use conformance_ground::panel::{Command, Control, Panel, Rect, Shown, Switch, View};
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

/// What the test counts while it acts at random.
#[derive(Default)]
struct Counts {
    wrong: usize,
    moved: usize,
    guards: usize,
    thrown: usize,
}

impl Counts {
    /// Compares an answer with the one before it. `acted` is the guard that the input was meant for.
    fn add(&mut self, before: &Shown, now: &Shown, expected: &[Command], acted: Option<&Control>) {
        if now.commands != expected {
            println!("{:?} instead of {expected:?}", now.commands);
            self.wrong += 1;
        }
        self.thrown += expected.len();
        // Every guard is where it was, but for the one that was acted on.
        for guard in before.controls.iter().filter(|c| c.part == "guard") {
            let hit = acted.is_some_and(|c| c.address == guard.address && c.part == "guard");
            self.guards += usize::from(now.control(&guard.address, "guard").up != guard.up.map(|up| up != hit));
        }
    }
}

#[test]
fn only_a_throw_sends_a_command() {
    let mut dice = Dice(21);
    let (mut panel, mut before) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut counts = Counts::default();
    // Before the first view nobody knows what a throw would mean.
    for control in before.controls.clone() {
        let now = panel.click(before.control(&control.address, &control.part).rect.middle());
        counts.add(&before, &now, &[], Some(&control));
        before = now;
    }
    let mut last = view(&mut dice);
    before = panel.view(&last);
    for _ in 0..4000 {
        let (now, hit, accepting) = match dice.pick(10) {
            0 => {
                last = view(&mut dice);
                let now = panel.view(&last);
                counts.add(&before, &now, &[], None);
                before = now;
                continue;
            }
            1 | 2 => (panel.step(), None, false),
            3 => (panel.accept(), before.focus.as_ref().map(|(address, part)| before.control(address, part)), true),
            _ => {
                let at = place(&mut dice, &before);
                (panel.click(at), before.controls.iter().find(|c| holds(c.rect, at)), false)
            }
        };
        counts.add(&before, &now, &wanted(&before, &panel.switches, &last.on, hit, accepting), hit);
        counts.moved += usize::from(now.moving() != before.moving());
        before = now;
    }
    println!("{} throws", counts.thrown);
    let measured = |count: usize| if counts.thrown == 0 { f64::NAN } else { count as f64 };
    report("CON-21", "inputs and views that send another command than the throw they are", measured(counts.wrong));
    report("CON-21", "inputs that move a needle, a pointer or a lever", measured(counts.moved));
    report("IFC-13", "times that a guard of the first panel moved without an action on it, or stayed after one", measured(counts.guards));
}

/// The lever shows the ordered position: up for on, down for off, and always the same line for the same position.
#[test]
fn a_lever_follows_the_view() {
    let mut dice = Dice(22);
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut wrong = 0;
    let mut seen: Vec<[Option<[f64; 4]>; 2]> = vec![[None, None]; panel.switches.len()];
    for _ in 0..200 {
        let view = view(&mut dice);
        let now = panel.view(&view);
        for ((switch, &on), seen) in panel.switches.iter().zip(&view.on).zip(&mut seen) {
            let points = if on { Ordering::Less } else { Ordering::Greater };
            let right = match now.lines(&switch.address, "lever")[..] {
                // not a limit: whether it points up, where the numbers of the screen get smaller. One that lies flat does neither
                [line] => line[3].partial_cmp(&line[1]) == Some(points) && *seen[usize::from(on)].get_or_insert(line) == line,
                _ => false,
            };
            wrong += usize::from(!right);
        }
    }
    report("CON-21", "views after which a lever is not in the ordered position", wrong as f64);
}

#[test]
fn controls_are_large_enough_and_apart() {
    let (mut panel, down) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut up = down.clone();
    for switch in switches().iter().filter(|s| s.guarded) {
        up = panel.click(up.control(&switch.address, "guard").rect.middle());
    }
    // Every switch has its control, and a guard is one of its own.
    let complete = switches().iter().all(|s| down.controls.iter().filter(|c| c.address == s.address).count() == if s.guarded { 2 } else { 1 });
    let (mut sides, mut misplaced) = (Vec::new(), 0);
    for shown in [&down, &up] {
        let all = &shown.controls;
        sides.extend(all.iter().flat_map(|c| [c.rect.width, c.rect.height]));
        let pairs = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
        misplaced += pairs.filter(|&(i, j)| all[i].rect.overlaps(all[j].rect)).count();
        misplaced += all.iter().filter(|c| !c.rect.lies_on(SCREEN)).count();
    }
    report("IFC-08", "smallest side of a control on the first panel", if complete { smallest(sides) } else { f64::NAN });
    report("IFC-08", "controls of the first panel that share a place, such as a guard and its switch, or are not on it", misplaced as f64);
}

/// Throws a switch as a player does, and counts what goes another way than guard first, then switch. It is no number if the
/// focus doesn't come to every control, because then nobody has tried what the input that accepts does there.
fn slips(panel: &mut Panel, switch: &Switch, view: &View) -> f64 {
    let on_a_guarded = |panel: &Panel, address: &str| panel.switches.iter().any(|s| s.guarded && s.address == *address);
    let starts = |panel: &Panel, shown: &Shown| shown.focus.as_ref().is_some_and(|(address, _)| on_a_guarded(panel, address));
    let opened = panel.open_again(SCREEN, 1.0);
    let mut now = panel.view(view);
    let mut slips = usize::from(starts(panel, &opened)) + usize::from(starts(panel, &now));
    // Without the guard one action does nothing, and neither does another one like it.
    for _ in 0..2 {
        now = panel.click(now.control(&switch.address, "switch").rect.middle());
        slips += now.commands.len();
    }
    // The input that accepts is never one of the two, wherever the focus is and whichever guards are up.
    let mut tried = Vec::new();
    for _ in 0..2 * now.controls.len() {
        now = panel.step();
        tried.extend(now.focus.clone());
        now = panel.accept();
        slips += now.commands.iter().filter(|c| on_a_guarded(panel, &c.address)).count();
    }
    let everywhere = now.controls.iter().all(|c| tried.contains(&(c.address.clone(), c.part.clone())));
    if !now.is_free(switch) {
        now = panel.click(now.control(&switch.address, "guard").rect.middle());
        slips += now.commands.len();
    }
    now = panel.click(now.control(&switch.address, "switch").rect.middle());
    slips += usize::from(now.commands != [Command { address: switch.address.clone(), to: true }]);
    if everywhere { slips as f64 } else { f64::NAN }
}

#[test]
fn a_guard_takes_two_actions() {
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut view = view(&mut Dice(23));
    view.on = vec![false; panel.switches.len()];
    let guarded: Vec<Switch> = panel.switches.iter().filter(|s| s.guarded).cloned().collect();
    let slips: f64 = guarded.iter().map(|switch| slips(&mut panel, switch, &view)).sum();
    report("IFC-13", "guarded switches of the first panel that have the first focus, answer to accept, or don't take exactly two actions", slips);
}
