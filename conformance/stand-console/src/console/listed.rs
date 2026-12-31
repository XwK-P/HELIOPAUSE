//! What `check_procedures.py rects` lists (`data/places.txt`), as the names and places that the layout gives.

use std::collections::BTreeMap;

use helio_shape::console::{Cells, Spot};

use super::supplied::{SENSORS, SIZES, Sensors};

const LIST: &str = include_str!("../../data/places.txt");

pub struct Listed {
    pub sensors: Sensors,
    /// Which of the eight sizes.
    pub size: usize,
    pub places: BTreeMap<Spot, Cells>,
}

/// The 24 layouts of the list.
pub fn all() -> Vec<Listed> {
    let mut all: Vec<Listed> = Vec::new();
    for line in LIST.lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
        let Some(place) = line.strip_prefix("  ") else {
            all.push(heading(line).unwrap_or_else(|| panic!("no such heading is known: {line}")));
            continue;
        };
        let last = &mut all.last_mut().expect("the list begins with a heading").places;
        let words: Vec<&str> = place.split(' ').collect();
        let (names, numbers) = words.split_at(words.len() - 4);
        let [left, top, width, height] = [0, 1, 2, 3].map(|i| numbers[i].parse().expect("four numbers end each line"));
        // Where a title comes a second time, the bank goes on in another column.
        let mut again = 0;
        while last.contains_key(&spot(names, again)) {
            again += 1;
        }
        last.insert(spot(names, again), Cells { left, top, width, height });
    }
    all
}

fn heading(line: &str) -> Option<Listed> {
    let (sensors, rest) = line.split_once(" sensors, ")?;
    let sensors = SENSORS.into_iter().find(|one| format!("{one:?}").to_lowercase() == sensors)?;
    let size = SIZES.iter().position(|([across, down], text)| rest == format!("{across} × {down}, text {text}: name, x, y, width, height"))?;
    Some(Listed { sensors, size, places: BTreeMap::new() })
}

fn spot(names: &[&str], again: u32) -> Spot {
    match *names {
        ["title", bank] => Spot::Title(bank.into(), again),
        ["control", "fold", bank] => Spot::Fold(bank.into(), again),
        ["control", gauge, bank] => Spot::Gauge(bank.into(), gauge.into()),
        ["strip", channel] => Spot::Strip(channel.into()),
        ["annunciator", channel] => Spot::Annunciator(channel.into()),
        ["panel", "gate"] => Spot::Gate,
        ["panel", "steps"] => Spot::Steps,
        ["frame", "top"] => Spot::Top,
        ["frame", "captions"] => Spot::Captions,
        [channel] => Spot::Face(channel.into()),
        _ => panic!("nothing on the Console is called {names:?}"),
    }
}
