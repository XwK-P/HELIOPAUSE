//! What the player may change on a Console, by docs/design/procedures/05, section 5.8.

use std::collections::BTreeMap;

use helio_shape::console::{Change, Changes, ChannelAnchor, ConsoleOf, Moved, NoChange, Spot, Wording};

use super::steps;
use crate::dice::Dice;

pub const CHAMBER_PRESSURE: &str = "engine.chamber_pc";

/// The changes with one more, which has to be one that the player may make.
pub fn with(of: &ConsoleOf, asked: &Change) -> Changes {
    let mut changes = of.changes.clone();
    let mut entry = |channel: &String, moved: Moved| changes.instruments.push(Moved { channel: channel.clone(), ..moved });
    match asked {
        Change::Fold(bank, folded) => changes.folded.push((bank.clone(), *folded)),
        Change::Word(channel, wording) => entry(channel, Moved { wording: Some(*wording), ..Moved::default() }),
        Change::Away(Spot::Face(channel), away) => entry(channel, Moved { away: Some(*away), ..Moved::default() }),
        Change::Move { what: Spot::Face(channel), bank, row, place } => {
            entry(channel, Moved { bank: Some(bank.clone()), row: Some(*row), place: Some(*place), ..Moved::default() });
        }
        Change::Strips(strips) => changes.strips = Some(strips.clone()),
        Change::Undone => changes = Changes::default(),
        other => panic!("nobody may do this: {other:?}"),
    }
    changes
}

/// Of the later of two entries, as 5.8 has it.
pub fn wordings(changes: &Changes) -> BTreeMap<String, Wording> {
    changes.instruments.iter().filter_map(|change| Some((change.channel.clone(), change.wording?))).collect()
}

/// Something of each kind that a player at the Stand can do: every bank folded and opened, every reading that isn't always
/// there put away or brought back, some instruments moved, the strips in another order and fewer of them.
pub fn of_each_kind(of: &ConsoleOf) -> Vec<Change> {
    let mut all: Vec<Change> = of.banks.iter().flat_map(|bank| [true, false].map(|folded| Change::Fold(bank.id.clone(), folded))).collect();
    let face = |channel: &ChannelAnchor| Spot::Face(channel.address.clone());
    all.extend(movable(of).filter(|channel| may_go(channel)).map(|channel| Change::Away(face(channel), steps::is_shown(of, channel))));
    let put = |channel: &str, bank: &str, row: u32, place: u32| Change::Move { what: Spot::Face(channel.into()), bank: bank.into(), row, place };
    all.extend([
        // The example of 5.8, then the same row, another bank, a new row at the end, and a place after the last.
        put("engine.vibration", "engine", 5, 1),
        put("engine.chamber_pc", "engine", 4, 1),
        put("engine.start", "engine", 1, 2),
        put("oxygen.level", "alcohol", 2, 1),
        put("stand.thrust", "engine", 9, 1),
        put("engine.throttle", "stand", 1, 99),
        put("alcohol.gas_pressure", "stand", 1, 1),
    ]);
    let list = |strips: &[&str]| Change::Strips(strips.iter().map(ToString::to_string).collect());
    all.extend([list(&["engine.chamber_pc", "engine.pump_speed", "oxygen.level"]), list(&["oxygen.level", CHAMBER_PRESSURE]), list(&[CHAMBER_PRESSURE])]);
    all
}

/// The instruments that are there: controls, and readings that have a sensor.
fn movable(of: &ConsoleOf) -> impl Iterator<Item = &ChannelAnchor> {
    of.channels.iter().filter(|channel| channel.fitted)
}

/// It may be put away.
pub fn may_go(channel: &ChannelAnchor) -> bool {
    !steps::is_control(channel) && !channel.critical
}

/// Entries that no player can make and that a file can still hold, each to be put behind the others.
pub fn odd_entries() -> Vec<Changes> {
    let put = |bank: &str, row: u32, place: u32| Moved {
        channel: "engine.vibration".into(),
        bank: Some(bank.into()),
        row: Some(row),
        place: Some(place),
        ..Moved::default()
    };
    let moved = [put("nobody", 1, 1), put("engine", 0, 1), put("engine", 1, 0)].map(|entry| Changes { instruments: vec![entry], ..Changes::default() });
    let strips = [CHAMBER_PRESSURE, "oxygen.level", CHAMBER_PRESSURE, "oxygen.level", "engine.nobody"].map(String::from).to_vec();
    let others = [Changes { strips: Some(strips), ..Changes::default() }, Changes { folded: vec![("nobody".into(), true)], ..Changes::default() }];
    moved.into_iter().chain(others).collect()
}

/// Up to twelve changes, one after the other. No instrument is moved twice and no row loses its last one, because 5.8 doesn't say
/// which numbers the rows then have.
pub fn series(of: &ConsoleOf, dice: &mut Dice) -> Vec<Change> {
    let mut rows: Vec<Vec<Vec<String>>> =
        of.banks.iter().map(|bank| steps::rows(of, bank).iter().map(|row| row.iter().map(|channel| channel.address.clone()).collect()).collect()).collect();
    let mut moved: Vec<String> = Vec::new();
    let all: Vec<&ChannelAnchor> = movable(of).collect();
    let mut series = Vec::new();
    for _ in 0..dice.whole(2, 12) {
        let channel = *dice.one_of(&all);
        let face = Spot::Face(channel.address.clone());
        let bank = dice.whole(0, of.banks.len() as i64 - 1) as usize;
        let change = match dice.whole(0, 9) {
            0 | 1 => Change::Fold(of.banks[bank].id.clone(), dice.whole(0, 1) == 1),
            2 => Change::Word(channel.address.clone(), *dice.one_of(&[Wording::Plain, Wording::Working, Wording::Raw])),
            // not a limit: one kind of change in so many
            3..=5 if may_go(channel) => Change::Away(face, dice.whole(0, 1) == 1),
            // not a limit: one kind of change in so many
            6..=8 if !moved.contains(&channel.address) => {
                // not a limit: the row where it stands
                let from = rows.iter_mut().flatten().find(|row| row.contains(&channel.address)).expect("it stands in a row");
                // not a limit: the last one of a row stays
                if from.len() == 1 {
                    continue;
                }
                from.retain(|other| *other != channel.address);
                let row = dice.whole(1, rows[bank].len() as i64 + 1);
                let new_row = row as usize > rows[bank].len(); // not a limit: 5.8 makes one more
                if new_row {
                    rows[bank].push(Vec::new());
                }
                let to = &mut rows[bank][row as usize - 1];
                to.push(channel.address.clone());
                moved.push(channel.address.clone());
                Change::Move { what: face, bank: of.banks[bank].id.clone(), row: row as u32, place: dice.whole(1, to.len() as i64 + 1) as u32 }
            }
            9 => {
                let mut strips: Vec<String> =
                    all.iter().filter(|channel| !steps::is_control(channel) && dice.whole(0, 5) == 0).map(|channel| channel.address.clone()).collect();
                strips.retain(|strip| strip != CHAMBER_PRESSURE);
                strips.insert(dice.whole(0, strips.len() as i64) as usize, CHAMBER_PRESSURE.into());
                Change::Strips(strips)
            }
            _ => continue,
        };
        series.push(change);
    }
    series
}

/// What the player may not do, each with the reason.
pub fn forbidden(of: &ConsoleOf) -> Vec<(Change, NoChange)> {
    let mut all = Vec::new();
    for channel in movable(of).filter(|channel| !may_go(channel)) {
        let why = if steps::is_control(channel) { NoChange::Control } else { NoChange::AlwaysThere };
        all.push((Change::Away(Spot::Face(channel.address.clone()), true), why));
    }
    let put = |what: Spot| Change::Move { what, bank: "engine".into(), row: 1, place: 1 };
    let lamps = of.channels.iter().filter(|channel| channel.watched && channel.fitted).map(|channel| Spot::Annunciator(channel.address.clone()));
    for fixed in lamps.chain([Spot::Gate, Spot::Steps]) {
        all.extend([put(fixed.clone()), Change::Away(fixed, true)].map(|change| (change, NoChange::Fixed)));
    }
    let nobody = || String::from("engine.nobody");
    let engine = |channel: &str| Spot::Face(channel.into());
    all.extend([
        (Change::Strips(vec!["oxygen.level".into(), "stand.thrust".into()]), NoChange::ChamberPressure),
        (Change::Strips(Vec::new()), NoChange::ChamberPressure),
        (Change::Away(Spot::Strip(CHAMBER_PRESSURE.into()), true), NoChange::ChamberPressure),
        (Change::Fold("nobody".into(), true), NoChange::Unknown),
        (Change::Word(nobody(), Wording::Raw), NoChange::Unknown),
        (Change::Away(engine("engine.nobody"), true), NoChange::Unknown),
        (put(engine("engine.nobody")), NoChange::Unknown),
        (Change::Move { what: engine("engine.vibration"), bank: "nobody".into(), row: 1, place: 1 }, NoChange::Unknown),
    ]);
    all
}
