//! The steps 1 to 9 of docs/design/procedures/05, section 5.6, with 5.1 to 5.5 and 5.9, in the order in which the document
//! has them. It is written from the text and not from the script, and the test `steps` in `tests/shapes/console.rs` shows
//! that both give the same.
//!
//! Everything here is a count of whole cells, so a comparison is exact and none of them says how large an error may be.

use std::collections::{BTreeMap, BTreeSet};

use helio_shape::console::{BankOf, Cells, ChannelAnchor, ConsoleOf, ConsoleRules, Face, Spot};

/// Where everything stands, and what became of the banks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stands {
    pub cell: f64,
    pub cells: [u32; 2],
    pub text_held_back: bool,
    pub places: BTreeMap<Spot, Cells>,
    pub folded: BTreeSet<String>,
    pub one_list: bool,
    /// Even one list is higher than the space, so it scrolls (step 10). The document doesn't say what a list of rectangles then
    /// holds, so the tests leave this out.
    pub scrolls: bool,
}

/// 5.5, and a cell more where the name needs it.
pub fn size(channel: &ChannelAnchor) -> [u32; 2] {
    let [width, height] = match channel.face {
        Face::Guarded => [4, 2],
        Face::Switch | Face::Figure => [5, 2],
        Face::Setting => [6, 2],
        Face::Gauge => [6, 4],
        Face::Level => [3, 4],
        Face::Stick => panic!("no part of the Stand has a stick"),
    };
    [width + u32::from(channel.wider), height]
}

pub fn is_control(channel: &ChannelAnchor) -> bool {
    matches!(channel.face, Face::Guarded | Face::Switch | Face::Setting)
}

/// It keeps its line in a bank that is folded (step 8).
pub fn keeps_its_line(channel: &ChannelAnchor) -> bool {
    channel.fitted && (channel.critical || channel.face == Face::Guarded)
}

/// Step 1.
pub fn is_shown(of: &ConsoleOf, channel: &ChannelAnchor) -> bool {
    let answers = || of.channels.iter().any(|other| other.answers.contains(&channel.address));
    is_control(channel) || channel.fitted && (channel.critical || channel.watched || answers())
}

type Rows<'a> = Vec<Vec<&'a ChannelAnchor>>;

/// 5.4: the channels of one bank, row by row, shown or not.
pub fn rows<'a>(of: &'a ConsoleOf, bank: &BankOf) -> Rows<'a> {
    let first_answer = |channel: &ChannelAnchor| channel.answers.first().and_then(|first| of.channels.iter().find(|other| other.address == *first));
    let own: Vec<&ChannelAnchor> = of.channels.iter().filter(|channel| channel.part == bank.id && first_answer(channel).is_none_or(|answer| answer.part == bank.id)).collect();
    let mut rows: BTreeMap<u32, Rows<'a>> = BTreeMap::new();
    for channel in &own {
        if let Some((row, place)) = channel.row {
            let row = rows.entry(row).or_default();
            row.resize(row.len().max(place as usize + 1), Vec::new()); // not a limit: a row grows to its last place
            row[place as usize].push(channel);
        }
    }
    let mut rows: Rows = rows.into_values().map(|row| row.into_iter().flatten().collect()).collect(); // not a limit: puts places one after the other
    let mut unnamed: Vec<&ChannelAnchor> = own.iter().filter(|channel| channel.row.is_none()).copied().collect(); // not a limit: those that no row names
    for guest in of.channels.iter().filter(|channel| channel.part != bank.id) {
        let Some(answer) = first_answer(guest).filter(|answer| answer.part == bank.id) else { continue };
        for row in rows.iter_mut().chain([&mut unnamed]) {
            if let Some(place) = row.iter().position(|channel| channel.address == answer.address) {
                row.insert(place, guest);
            }
        }
    }
    let (mut wide, mut further) = (0, vec![Vec::new()]);
    for channel in unnamed {
        let width = if is_shown(of, channel) { size(channel)[0] } else { 0 };
        // not a limit: 5.4 begins a new row here
        if wide + width > 26 {
            further.push(Vec::new());
            wide = 0;
        }
        further.last_mut().expect("there is one").push(channel);
        wide += width;
    }
    rows.extend(further);
    rows
}

/// Steps 2 to 4: the faces of a bank that is open, counted from its upper left corner, and its size.
fn open(of: &ConsoleOf, bank: &BankOf) -> (Vec<(Spot, Cells)>, [u32; 2]) {
    let (mut faces, mut wide, mut top) = (Vec::new(), 9, 1);
    for row in rows(of, bank) {
        let shown: Vec<&ChannelAnchor> = row.into_iter().filter(|channel| is_shown(of, channel)).collect();
        let Some(tall) = shown.iter().map(|channel| size(channel)[1]).max() else { continue }; // not a limit: a row is as high as its highest face
        let mut columns: Vec<Vec<&ChannelAnchor>> = Vec::new();
        for channel in shown {
            let is_low = |channel: &ChannelAnchor| size(channel)[1] != tall;
            match columns.last_mut() {
                Some(column) if is_low(channel) && column.len() == 1 && is_low(column[0]) => column.push(channel),
                _ => columns.push(vec![channel]),
            }
        }
        let mut left = 0;
        for column in columns {
            for (channel, down) in column.iter().zip([0, 2]) {
                let [width, height] = size(channel);
                faces.push((Spot::Face(channel.address.clone()), Cells { left, top: top + down, width, height }));
            }
            left += widest(column.iter().map(|channel| size(channel)[0]));
        }
        wide = widest([wide, left]);
        top += tall;
    }
    (faces, [wide, top])
}

fn widest(all: impl IntoIterator<Item = u32>) -> u32 {
    all.into_iter().max().expect("there is one") // not a limit: a column is as wide as its widest face
}

/// A bank as steps 5 to 7 move it.
struct Bank<'a> {
    of: &'a BankOf,
    open: (Vec<(Spot, Cells)>, [u32; 2]),
    lines: Vec<Spot>,
    guarded: bool,
}

/// A column of banks, and its size.
type Column = (Vec<usize>, [u32; 2]);

/// The rows of the gate panel by 3.4 of docs/design/procedures/03: how many it has with so many limits when it may have
/// `room` rows.
pub fn gate(limits: u32, room: u32) -> u32 {
    // Title, the rows (3.3), what happens next, the way out, what it spends, the Call, the answer: as many as it has and as few as it may have.
    let whole = 1 + limits + 1 + 1 + 2 + 2 + 2;
    let least = 7;
    whole.min(least.max(room)) // not a limit: it gives up rows until it fits, down to its least
}

pub fn stands(of: &ConsoleOf, rules: &ConsoleRules) -> Stands {
    let [across, down] = rules.window;
    // 5.1
    let by_height = 28.0 * (down / 1080.0 * rules.text).max(0.75); // not a limit: how 5.1 cuts the window into cells
    let cell = by_height.min(across / 30.0); // not a limit: the same
    let count = |points: f64| (points / cell + 1e-6) as u32;
    let [w, h] = [count(across), count(down)];
    let mut places = BTreeMap::new();
    let mut put = |spot: Spot, [left, top, width, height]: [u32; 4]| {
        if places.insert(spot.clone(), Cells { left, top, width, height }).is_some() {
            panic!("{spot:?} stands twice");
        }
    };

    // 5.2
    put(Spot::Top, [0, 0, w, 1]);
    put(Spot::Captions, [0, h - 2, w, 2]);
    let in_order = |bank: &BankOf| rows(of, bank).into_iter().flatten().collect::<Vec<_>>(); // not a limit: puts rows one after the other
    let lamps: Vec<_> = of.banks.iter().flat_map(in_order).filter(|channel| channel.watched && channel.fitted).collect();
    let in_a_row = w / 5;
    for (i, channel) in (0..).zip(&lamps) {
        put(Spot::Annunciator(channel.address.clone()), [i % in_a_row * 5, 1 + i / in_a_row, 5, 1]);
    }
    let top = 1 + (lamps.len() as u32).div_ceil(in_a_row);
    let room = h - 2 - top;
    let right = (w / 4).max(12); // not a limit: 5.2 gives the right column no less
    let left = w - right;
    let gate = gate(rules.gate_limits, room - 3);
    put(Spot::Gate, [left, h - 2 - gate, right, gate]);
    put(Spot::Steps, [left, top, right, room - gate]);

    // The order of the banks: step 5.
    let banks: Vec<Bank> = of
        .banks
        .iter()
        .map(|bank| {
            let all = in_order(bank);
            let lines = all.iter().filter(|channel| keeps_its_line(channel)).map(|channel| Spot::Face(channel.address.clone())).collect();
            Bank { of: bank, open: open(of, bank), lines, guarded: all.iter().any(|channel| channel.face == Face::Guarded) }
        })
        .collect();
    let first_moved = |bank: &usize| {
        let all = in_order(banks[*bank].of);
        of.moved.iter().position(|moved| all.iter().any(|channel| channel.address == *moved)).map_or(usize::MAX, |i| i) // not a limit: what is never moved comes last
    };
    let mut families: Vec<&String> = Vec::new();
    for bank in &of.banks {
        if !families.contains(&&bank.family) {
            families.push(&bank.family);
        }
    }
    let mut groups: Vec<Vec<usize>> = families.iter().map(|family| (0..banks.len()).filter(|i| of.banks[*i].family == **family).collect()).collect();
    groups.iter_mut().for_each(|group| group.sort_by_key(first_moved));
    groups.sort_by_key(|group| first_moved(&group[0]));

    // Steps 6 to 8.
    let mut folded: BTreeSet<usize> = BTreeSet::new();
    let bank_size = |bank: usize, folded: &BTreeSet<usize>| if folded.contains(&bank) { [11, 1 + banks[bank].lines.len() as u32] } else { banks[bank].open.1 };
    let column = |group: &[usize], folded: &BTreeSet<usize>| -> Column {
        let sizes: Vec<[u32; 2]> = group.iter().map(|bank| bank_size(*bank, folded)).collect();
        (group.to_vec(), [widest(sizes.iter().map(|size| size[0])), sizes.iter().map(|size| size[1]).sum()])
    };
    let together = |columns: &[Column]| columns.iter().map(|(_, [width, _])| width).sum::<u32>();
    let highest = |columns: &[Column]| widest(columns.iter().map(|(_, [_, height])| *height));
    let fits = |columns: &[Column]| together(columns) <= left && highest(columns) + 3 <= room; // not a limit: whole cells
    let columns = loop {
        let mut columns: Vec<Column> = groups.iter().map(|group| column(group, &folded)).collect();
        // not a limit: whole cells
        while together(&columns) > left && columns.len() != 1 {
            let (banks_of_last, _) = columns.pop().expect("there is more than one");
            let shortest = columns.iter_mut().min_by_key(|(_, [_, height])| *height).expect("one is left"); // not a limit: whole cells
            let group: Vec<usize> = shortest.0.iter().copied().chain(banks_of_last).collect();
            *shortest = column(&group, &folded);
        }
        let still_open: Vec<&Vec<usize>> = groups.iter().filter(|group| !group.iter().all(|bank| folded.contains(bank))).collect();
        if fits(&columns) {
            break Some(columns);
        }
        let next = still_open
            .iter()
            .find(|group| !fits(&[column(group, &folded)]))
            .or_else(|| still_open.iter().find(|group| !group.iter().any(|bank| banks[*bank].guarded)))
            .or(still_open.first());
        let Some(group) = next else { break None };
        folded.extend(group.iter());
    };

    let one_list = columns.is_none();
    let title = |bank: usize, again: u32| Spot::Title(of.banks[bank].id.clone(), again);
    let mut titles: Vec<(usize, u32, [u32; 3])> = Vec::new();
    let height = if let Some(columns) = columns {
        let mut x = 0;
        for (group, [width, _]) in &columns {
            let mut y = top;
            for &bank in group {
                let [wide, high] = bank_size(bank, &folded);
                titles.push((bank, 0, [x, y, wide]));
                if folded.contains(&bank) {
                    for (line, spot) in (1..).zip(&banks[bank].lines) {
                        put(spot.clone(), [x, y + line, 11, 1]);
                    }
                } else {
                    for (spot, at) in &banks[bank].open.0 {
                        put(spot.clone(), [x + at.left, y + at.top, at.width, at.height]);
                    }
                }
                y += high;
            }
            x += width;
        }
        highest(&columns)
    } else {
        // Step 9.
        let most = left / 9;
        let wide = (left / most).min(11); // not a limit: 5.5 has no wider line
        let filled = |height: usize| {
            let mut columns: Vec<Vec<Spot>> = vec![Vec::new()];
            for &bank in groups.concat().iter() {
                let mut again = 0;
                for item in [title(bank, 0)].iter().chain(&banks[bank].lines) {
                    if columns.last().is_some_and(|column| column.len() == height) {
                        columns.push(Vec::new());
                        if !matches!(item, Spot::Title(..)) {
                            again += 1;
                            columns.last_mut().expect("there is one").push(title(bank, again));
                        }
                    }
                    columns.last_mut().expect("there is one").push(item.clone());
                }
            }
            columns
        };
        // not a limit: 5.6 gives the list as many columns as fit
        let (height, columns) = (2..).map(|height| (height, filled(height))).find(|(_, columns)| (0..=most as usize).contains(&columns.len())).expect("a list that is high enough fits");
        for (i, column) in (0..).zip(columns) {
            for (j, spot) in (0..).zip(column) {
                let at = [i * wide, top + j, wide, 1];
                if let Spot::Title(id, again) = &spot {
                    titles.push((of.banks.iter().position(|bank| bank.id == *id).expect("a title is of a bank"), *again, [at[0], at[1], wide]));
                } else {
                    put(spot, at);
                }
            }
        }
        height as u32
    };

    // The controls of a title: 5.4 and 5.9.
    for (bank, again, [x, y, wide]) in titles {
        put(title(bank, again), [x, y, wide, 1]);
        let mut end = x + wide - 1;
        put(Spot::Fold(of.banks[bank].id.clone(), again), [end, y, 1, 1]);
        for (name, cells) in of.banks[bank].gauges.iter().rev().take(if again == 0 { usize::MAX } else { 0 }) {
            end -= cells;
            put(Spot::Gauge(of.banks[bank].id.clone(), name.clone()), [end, y, *cells, 1]);
        }
    }

    // The strips.
    let wanted: Vec<&String> = of.strips.iter().filter(|strip| of.channels.iter().any(|channel| channel.address == **strip && channel.fitted)).collect();
    let rest = room.saturating_sub(height);
    let strips = (rest / 3).min(wanted.len() as u32); // not a limit: as many as there is room for
    let high = rest.checked_div(strips).map_or(0, |rows| rows.min(6)); // not a limit: 5.6 has no higher strip
    for (i, strip) in (0..strips).zip(wanted) {
        put(Spot::Strip(strip.clone()), [0, top + height + i * high, left, high]);
    }
    Stands {
        cell,
        cells: [w, h],
        text_held_back: across / 30.0 < by_height, // not a limit: 5.1 says so
        places,
        folded: folded.into_iter().map(|bank| of.banks[bank].id.clone()).collect(),
        one_list,
        scrolls: height > room, // not a limit: whole cells
    }
}
