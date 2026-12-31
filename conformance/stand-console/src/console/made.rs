//! Families and articles that nobody would build, so that every step of the layout has something to do.

use helio_shape::console::{BankOf, ChannelAnchor, Closer, ConsoleOf, ConsoleRules, Face};

use super::steps::{self, Stands};
use super::supplied::{Sensors, article};
use crate::dice::Dice;

/// The channels of a family with 40 of them, in the order of its file: controls first and then readings, and no row names any.
pub fn family(id: &str, dice: &mut Dice) -> (BankOf, Vec<ChannelAnchor>) {
    let controls = dice.whole(8, 16);
    let name = |i: i64| format!("{id}.channel_{i}");
    let channels = (0..40)
        .map(|i| {
            let is_control = (0..controls).contains(&i); // not a limit: controls come first in the file
            let critical = dice.whole(1, 5) == 1;
            let face = match (is_control, critical) {
                (true, _) => *dice.one_of(&[Face::Guarded, Face::Switch, Face::Switch, Face::Setting]),
                (false, true) => *dice.one_of(&[Face::Gauge, Face::Level]),
                (false, false) => Face::Figure,
            };
            let answers = if is_control && dice.whole(1, 3) != 1 { vec![name(dice.whole(controls, 39))] } else { Vec::new() };
            ChannelAnchor {
                address: name(i),
                part: id.into(),
                face,
                critical: critical || face == Face::Guarded,
                watched: !is_control && dice.whole(1, 2) == 1,
                fitted: is_control || critical || dice.whole(1, 5) != 1,
                row: None,
                answers,
                wider: dice.whole(1, 10) == 1,
            }
        })
        .collect();
    (BankOf { id: id.into(), family: format!("made.{id}"), gauges: Vec::new() }, channels)
}

/// A Console with only that family on it.
pub fn alone(dice: &mut Dice) -> ConsoleOf {
    let (bank, channels) = family("made", dice);
    ConsoleOf { banks: vec![bank], channels, ..ConsoleOf::default() }
}

/// Five of its channels in one row, in another order than that of the file.
pub fn five_in_a_row(mut of: ConsoleOf, dice: &mut Dice) -> ConsoleOf {
    for place in 0..5 {
        let free: Vec<usize> = (0..of.channels.len()).filter(|i| of.channels[*i].row.is_none()).collect(); // not a limit: those that no row names yet
        of.channels[*dice.one_of(&free)].row = Some((0, place));
    }
    of
}

/// The article of the Stand with other sensors, sometimes with a part more, and with a text that moves its controls in another order.
fn article_by_chance(dice: &mut Dice) -> ConsoleOf {
    let mut of = article(Sensors::Most);
    if dice.whole(1, 2) == 1 {
        let (bank, channels) = family("made", dice);
        of.moved.extend(channels.iter().filter(|channel| channel.face == Face::Switch).map(|channel| channel.address.clone()));
        let at = dice.whole(0, of.banks.len() as i64) as usize;
        of.banks.insert(at, bank);
        of.channels.extend(channels);
    }
    for channel in &mut of.channels {
        channel.fitted &= channel.critical || steps::is_control(channel) || dice.whole(1, 4) != 1;
        channel.wider |= dice.whole(1, 20) == 1;
    }
    if let Some(part) = dice.one_of(&[None, None, Some("engine"), Some("stand"), Some("oxygen")]) {
        of = super::supplied::without_rows(of, part);
    }
    shuffle(&mut of.moved, dice);
    of.moved.truncate(dice.whole(0, 6) as usize);
    shuffle(&mut of.strips, dice);
    of
}

fn shuffle(all: &mut [String], dice: &mut Dice) {
    for i in 1..all.len() {
        all.swap(i, dice.whole(0, i as i64) as usize);
    }
}

/// Articles and windows, each with its layout by the steps, without those whose list scrolls.
pub fn cases(seed: u64, count: usize) -> Vec<(ConsoleOf, ConsoleRules, Stands)> {
    let mut dice = Dice::new(seed);
    let all = std::iter::repeat_with(|| {
        let (of, rules) = (article_by_chance(&mut dice), rules_by_chance(&mut dice));
        let stands = steps::stands(&of, &rules);
        (of, rules, stands)
    });
    all.filter(|(_, _, stands)| !stands.scrolls).take(count).collect()
}

fn rules_by_chance(dice: &mut Dice) -> ConsoleRules {
    let [across, down] = [(1280, 3840), (720, 2160)].map(|(least, most)| dice.whole(least, most) as f64);
    ConsoleRules { window: [across, down], text: dice.whole(15, 40) as f64 / 20.0, gate_limits: dice.whole(1, 12) as u32, closer: Closer::Whole }
}
