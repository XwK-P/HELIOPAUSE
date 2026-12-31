//! PAC-19, as far as the layout goes: what the player changes at one size holds at the others, and what they may not do.

use conformance_register::report;
use conformance_stand_console::console::{changes, steps, supplied};
use conformance_stand_console::dice::Dice;
use helio_shape::console::{Change, Changes, ConsoleDef, ConsoleOf, Spot, Wording, change, layout_console};

use crate::console::{unlike, unlike_the_steps};

/// The article with these changes, one after the other, as the game keeps them, and as this crate does. `refused` counts those
/// that the game doesn't let the player make.
fn changed(of: &ConsoleOf, series: &[Change], refused: &mut usize) -> [ConsoleOf; 2] {
    let (mut theirs, mut ours) = (of.clone(), of.clone());
    for asked in series {
        ours.changes = changes::with(&ours, asked);
        match change(&theirs, asked) {
            Ok(all) => theirs.changes = all,
            Err(_) => *refused += 1,
        }
    }
    [theirs, ours]
}

/// Over the eight sizes.
fn unlike_ours([theirs, ours]: &[ConsoleOf; 2]) -> usize {
    let places = |size| {
        let rules = supplied::rules(size, 3);
        let stands = steps::stands(ours, &rules);
        unlike(&layout_console(theirs, &rules), |spot| stands.places.get(spot).copied(), stands.places.keys().cloned())
    };
    supplied::SIZES.map(places).into_iter().sum()
}

/// Annunciators and the two panels that don't stand where they stood without the changes.
fn fixed_that_moved(before: &ConsoleOf, after: &ConsoleOf) -> usize {
    let places = |size| {
        let rules = supplied::rules(size, 3);
        let [before, after]: [ConsoleDef; 2] = [before, after].map(|of| layout_console(of, &rules));
        let fixed = |spot: &Spot| matches!(spot, Spot::Annunciator(_) | Spot::Gate | Spot::Steps | Spot::Top | Spot::Captions);
        before.places.iter().filter(|(spot, at)| fixed(spot) && after.place(spot) != Some(*at)).count()
    };
    supplied::SIZES.map(places).into_iter().sum()
}

#[test]
fn a_change_holds_at_every_size() {
    let of = supplied::article(supplied::Sensors::Most);
    let (mut refused, mut fixed, mut wordings) = (0, 0, 0);
    let one: usize = changes::of_each_kind(&of)
        .iter()
        .map(|asked| {
            let both = changed(&of, std::slice::from_ref(asked), &mut refused);
            fixed += fixed_that_moved(&of, &both[0]);
            unlike_ours(&both)
        })
        .sum();
    report("PAC-19", "one change of each kind, at the eight sizes: places unlike those of the steps", one as f64);

    let mut dice = Dice::new(19);
    let mut several = 0;
    for _ in 0..60 {
        let both = changed(&of, &changes::series(&of, &mut dice), &mut refused);
        fixed += fixed_that_moved(&of, &both[0]);
        several += unlike_ours(&both);
        let [theirs, ours] = both.map(|of| changes::wordings(&of.changes));
        wordings += usize::from(theirs != ours);
    }
    report("PAC-19", "60 series of up to 12 changes, at the eight sizes: places unlike those of the steps", several as f64);
    report("PAC-19", "series of changes after which an instrument has another wording than the player chose", wordings as f64);
    report("PAC-19", "annunciators and panels that a change of the player moved", fixed as f64);
    report("PAC-19", "changes that the player may make and that are refused", refused as f64);
}

/// It leads back to the Console as it was, from any of them.
#[test]
fn everything_as_it_was() {
    let of = supplied::article(supplied::Sensors::Most);
    let mut dice = Dice::new(5);
    let mut wrong = 0;
    for _ in 0..20 {
        let mut series = changes::series(&of, &mut dice);
        series.push(Change::Undone);
        let [theirs, _] = changed(&of, &series, &mut 0);
        wrong += usize::from(theirs.changes != Changes::default());
    }
    report("PAC-19", "series of changes that one act doesn't undo as a whole", wrong as f64);
}

/// Whatever stands in the file of a draft, the Console is laid out.
#[test]
fn entries_that_no_player_can_make() {
    let mut of = supplied::article(supplied::Sensors::Most);
    of.changes = changes::with(&of, &Change::Fold("stand".into(), true));
    let mut wrong = 0;
    for odd in changes::odd_entries() {
        let mut of = of.clone();
        of.changes.strips = odd.strips;
        of.changes.folded.extend(odd.folded);
        of.changes.instruments.extend(odd.instruments);
        wrong += supplied::SIZES.map(|size| unlike_the_steps(&of, &supplied::rules(size, 3))).into_iter().sum::<usize>();
    }
    report("PAC-19", "entries of a draft that can't be carried out: places unlike those of the steps", wrong as f64);
}

/// The sensor of an instrument that was changed, once or twice, is taken off and fitted again.
#[test]
fn a_change_without_its_instrument() {
    let of = supplied::article(supplied::Sensors::Most);
    let (mut places, mut names, mut back) = (0, 0, 0);
    let off = of.channels.iter().enumerate().filter(|(_, channel)| changes::may_go(channel));
    for (number, channel) in off {
        let face = Spot::Face(channel.address.clone());
        let moved = Change::Move { what: face.clone(), bank: "engine".into(), row: 5, place: 1 };
        let [word, shown, away] = [Change::Word(channel.address.clone(), Wording::Raw), Change::Away(face.clone(), false), Change::Away(face, true)];
        for series in [vec![moved.clone()], vec![shown.clone()], vec![word.clone()], vec![away, moved], vec![word, shown]] {
            let mut both = changed(&of, &series, &mut 0);
            let before = both.clone();
            both.iter_mut().for_each(|of| of.channels[number].fitted = false);
            places += unlike_ours(&both);
            // In a file one instrument may have two entries, and of those the later one counts (procedures 5.8).
            let mut twice = both[0].clone();
            twice.changes.instruments.extend(both[0].changes.instruments.clone());
            names += [&both[0], &twice]
                .iter()
                .filter(|of| layout_console(of, &supplied::rules(supplied::SIZES[1], 3)).without_instrument != [channel.address.clone()])
                .count(); // not a limit: counts what is named wrongly
            both.iter_mut().for_each(|of| of.channels[number].fitted = true);
            back += usize::from(both[0] != before[0]) + unlike_the_steps(&both[0], &supplied::rules(supplied::SIZES[1], 3));
        }
    }
    report("PAC-19", "without the sensor of an instrument that was changed: places unlike those of the steps", places as f64);
    report("PAC-19", "changes without an instrument that the Console doesn't name, or not once", names as f64);
    report("PAC-19", "with the sensor back: places unlike those of the steps", back as f64);
}

#[test]
fn what_the_player_may_not_do() {
    let of = supplied::article(supplied::Sensors::Most);
    let mut made = 0;
    let mut otherwise = 0;
    for (asked, why) in changes::forbidden(&of) {
        match change(&of, &asked) {
            Ok(_) => made += 1,
            Err(reason) => otherwise += usize::from(reason != why),
        }
    }
    report("PAC-19", "changes that the player may not make and that are made all the same", made as f64);
    report("PAC-19", "changes that are refused with a wrong reason", otherwise as f64);
}
