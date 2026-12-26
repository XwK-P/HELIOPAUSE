//! CON-21, IFC-08, IFC-09 and IFC-13: what a switch does, how large it is, how the focus gets to it and what it takes to throw
//! one with a guard.

use std::cmp::Ordering;

use conformance_ground::Dice;
use conformance_ground::panel::{Command, Control, Panel, Rect, Shown, Switch, View};
use conformance_register::{report, smallest};

use super::places::{Places, around, still};
use super::{SCREEN, TEXTS, gauges, switches, view};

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

type Focus = Option<(String, String)>;

/// The control that `next` goes to: in the order of the channels, a guard before its switch, and around from the last one.
fn following(focus: &Focus) -> Focus {
    let of =
        |s: Switch| ["guard", "switch"].into_iter().filter(move |part| s.guarded || *part == "switch").map(move |part| (s.address.clone(), part.to_string()));
    let order: Vec<(String, String)> = switches().into_iter().flat_map(of).collect();
    let last = order.iter().position(|control| Some(control) == focus.as_ref());
    // Without a focus it is the first one.
    order.iter().cycle().nth(last.map_or(0, |n| n + 1)).cloned() // not a limit: which control comes next
}

/// What the test counts while it acts at random.
#[derive(Default)]
struct Counts {
    wrong: usize,
    moved: usize,
    guards: usize,
    thrown: usize,
    /// Inputs after which the focus is where it shouldn't be.
    lost: usize,
    /// Changes of a guard or of the focus that nobody can see.
    unseen: usize,
}

impl Counts {
    /// Compares an answer with the one before it. `acted` is the control that the input was meant for.
    fn add(&mut self, before: &Shown, now: &Shown, expected: &[Command], acted: Option<&Control>) {
        let guards = |shown: &Shown| shown.controls.iter().map(|c| c.up).collect::<Vec<_>>();
        self.unseen += usize::from((guards(before), &before.focus) != (guards(now), &now.focus) && before.marks == now.marks);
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

    fn report(&self) {
        println!("{} throws", self.thrown);
        let measured = |count: usize| if self.thrown == 0 { f64::NAN } else { count as f64 };
        report("CON-21", "inputs and views that send another command than the throw they are", measured(self.wrong));
        report("CON-21", "inputs that move a needle, a pointer or a lever, or change a figure", measured(self.moved));
        report("CON-22", "times that a guard or the focus of the first panel moved and the drawing stayed the same", measured(self.unseen));
        report("IFC-09", "times that the focus of the first panel is not on the next control in order, or moves without an input for it", measured(self.lost));
        report("IFC-13", "times that a guard of the first panel moved without an action on it, or stayed after one", measured(self.guards));
    }
}

/// The address and part of a control.
fn key(control: &Control) -> Focus {
    Some((control.address.clone(), control.part.clone()))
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
        // The answer, the control that the input is meant for, and where the focus may be then.
        let (now, hit, accepting, focus) = match dice.pick(10) {
            0 => {
                last = view(&mut dice);
                let now = panel.view(&last);
                counts.add(&before, &now, &[], None);
                counts.lost += usize::from(now.focus != before.focus);
                before = now;
                continue;
            }
            1 | 2 => (panel.step(), None, false, vec![following(&before.focus)]),
            3 => (panel.accept(), before.focus.as_ref().map(|(address, part)| before.control(address, part)), true, vec![before.focus.clone()]),
            _ => {
                let at = place(&mut dice, &before);
                let hit = before.controls.iter().find(|c| holds(c.rect, at));
                // A click may give the focus to the control that it hits.
                (panel.click(at), hit, false, [before.focus.clone()].into_iter().chain(hit.map(key)).collect())
            }
        };
        counts.add(&before, &now, &wanted(&before, &panel.switches, &last.on, hit, accepting), hit);
        counts.moved += usize::from(now.moving() != before.moving());
        counts.lost += usize::from(!focus.contains(&now.focus));
        before = now;
    }
    counts.report();
}

/// The lever shows the ordered position at its own switch: up for on, down for off, and always the same line for the same
/// position. Before the first view nobody knows the position.
#[test]
fn a_lever_follows_the_view() {
    let (mut dice, mut wrong) = (Dice(22), 0);
    for text in TEXTS {
        let (mut panel, first) = Panel::open(SCREEN, text, gauges(), switches());
        wrong += first.marks.iter().filter(|m| m["kind"] == "lever").count();
        let mut seen: Vec<[Option<[f64; 4]>; 2]> = vec![[None, None]; panel.switches.len()];
        for _ in 0..50 {
            let view = view(&mut dice);
            let now = panel.view(&view);
            let places = Places::of(&now, &panel);
            for ((switch, &on), seen) in panel.switches.iter().zip(&view.on).zip(&mut seen) {
                // Up is where the numbers of the screen get smaller. A lever that lies flat points neither way.
                let wanted = if on { Ordering::Less } else { Ordering::Greater };
                let points = |line: [f64; 4]| line[3].partial_cmp(&line[1]) == Some(wanted); // not a limit: which way it points
                let right = match now.lines(&switch.address, "lever")[..] {
                    [line] => points(line) && *seen[usize::from(on)].get_or_insert(line) == line && places.is_beside(around(line), &switch.address),
                    _ => false,
                };
                wrong += usize::from(!right);
            }
        }
    }
    report("CON-21", "views after which a lever is not in the ordered position at its own switch, and levers before the first view", wrong as f64);
}

/// Controls that share a place or are not wholly on the panel.
fn misplaced(shown: &Shown) -> usize {
    let all = &shown.controls;
    let pairs = (0..all.len()).flat_map(|i| (0..i).map(move |j| (i, j)));
    pairs.filter(|&(i, j)| all[i].rect.overlaps(all[j].rect)).count() + all.iter().filter(|c| !c.rect.lies_on(SCREEN)).count()
}

#[test]
fn controls_are_large_enough_and_apart() {
    let (mut sides, mut wrong) = (Vec::new(), 0);
    let mut before: Option<(f64, Vec<f64>)> = None;
    for text in TEXTS {
        let (mut panel, down) = Panel::open(SCREEN, text, gauges(), switches());
        let up = panel.lift(down.clone());
        // Every switch has its control, and a guard is one of its own.
        let complete = switches().iter().all(|s| down.controls.iter().filter(|c| c.address == s.address).count() == if s.guarded { 2 } else { 1 });
        let is_default = text.to_bits() == 1.0_f64.to_bits(); // not a limit: at which text size the document gives the size of a control
        let both = |shown: &Shown| shown.controls.iter().flat_map(|c| [c.rect.width, c.rect.height]).collect::<Vec<f64>>();
        if is_default {
            sides.extend(both(&down).into_iter().chain(both(&up)));
        }
        if !complete {
            sides.push(f64::NAN);
        }
        wrong += misplaced(&down) + misplaced(&up);
        if let Some((last, small)) = &before {
            // Below the default size a control may stay as large as it has to be there.
            let from_default = *last >= 1.0; // not a limit: which of the four sizes it is
            wrong += if from_default { still(small, &both(&down)) } else { 0 };
        }
        before = Some((text, both(&down)));
    }
    report("IFC-08", "smallest side of a control on the first panel", smallest(sides));
    report("IFC-08", "controls of the first panel that share a place, aren't wholly on it or don't grow with the text size", wrong as f64);
}

/// A place on the panel where no control is.
fn nowhere(shown: &Shown) -> [f64; 2] {
    let places = (0..SCREEN[1]).step_by(20).flat_map(|y| (0..SCREEN[0]).step_by(20).map(move |x| [f64::from(x) + 0.5, f64::from(y) + 0.5]));
    let is_free = |at: &[f64; 2]| !shown.controls.iter().any(|c| holds(c.rect, *at));
    places.into_iter().find(is_free).expect("a panel is not all controls")
}

/// A wrong request gets an error, sends nothing, changes nothing, and the panel goes on.
#[test]
fn refuses_wrong_requests() {
    let (mut panel, _) = Panel::open(SCREEN, 1.0, gauges(), switches());
    let mut dice = Dice(26);
    let shown = panel.view(&view(&mut dice));
    panel.lift(shown);
    let mut before = panel.step();
    let empty = nowhere(&before);
    // Views that are right but for one channel, which the panel doesn't have.
    let [mut gauge, mut switch] = [(); 2].map(|()| panel.request(&view(&mut dice)));
    gauge["readings"][5]["address"] = "engine[9].thrust".into();
    switch["switches"][3]["address"] = "engine[9].run".into();
    let [gauge, switch] = [gauge, switch].map(|request| request.to_string());
    let lines = [
        "next",
        "[]",
        "{}",
        r#"{"do":"next""#,
        r#"{"do":"dance"}"#,
        r#"{"do":"next","twice":true}"#,
        r#"{"do":"click"}"#,
        r#"{"do":"click","at":[100.0]}"#,
        r#"{"do":"click","at":"Fire"}"#,
        r#"{"do":"view"}"#,
        &gauge,
        &switch,
        r#"{"do":"open"}"#,
    ];
    let mut accepted = 0;
    for line in lines {
        let refused = panel.answer(line)["error"].is_string();
        let now = panel.click(empty);
        let same = now.commands.is_empty() && now.focus == before.focus && now.controls == before.controls && now.marks == before.marks;
        if !refused || !same {
            println!("{line} was carried out");
            accepted += 1;
        }
        before = now;
    }
    report("CON-21", "wrong requests to the first panel that get no error or change something", f64::from(accepted));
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
