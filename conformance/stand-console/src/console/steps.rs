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

/// Step 1, and what the player has put away or brought back (5.8).
pub fn is_shown(of: &ConsoleOf, channel: &ChannelAnchor) -> bool {
    let changed = of.changes.instruments.iter().filter(|change| change.channel == channel.address).filter_map(|change| change.away).next_back();
    match changed {
        Some(away) if !is_control(channel) && !keeps_its_line(channel) => channel.fitted && !away,
        _ => is_shown_at_first(of, channel),
    }
}

/// Step 1.
fn is_shown_at_first(of: &ConsoleOf, channel: &ChannelAnchor) -> bool {
    let answers = || of.channels.iter().any(|other| other.answers.contains(&channel.address));
    is_control(channel) || channel.fitted && (channel.critical || channel.watched || answers())
}

type Rows<'a> = Vec<Vec<&'a ChannelAnchor>>;

/// 5.4: the channels of one bank, row by row, shown or not.
pub fn rows<'a>(of: &'a ConsoleOf, bank: &BankOf) -> Rows<'a> {
    let first_answer = |channel: &ChannelAnchor| channel.answers.first().and_then(|first| of.channels.iter().find(|other| other.address == *first));
    let own: Vec<&ChannelAnchor> =
        of.channels.iter().filter(|channel| channel.part == bank.id && first_answer(channel).is_none_or(|answer| answer.part == bank.id)).collect();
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
        let width = if is_shown_at_first(of, channel) { size(channel)[0] } else { 0 };
        // not a limit: 5.4 begins a new row here
        if wide + width > 26 {
            further.push(Vec::new());
            wide = 0;
        }
        further.last_mut().expect("there is one").push(channel);
        wide += width;
    }
    // not a limit: a row begins with its first channel
    rows.extend(further.into_iter().filter(|row| !row.is_empty()));
    rows
}

/// 5.8: the rows of every bank after what the player has moved. Rows and places count from 1, and an entry with a 0 does nothing.
pub fn rearranged(of: &ConsoleOf) -> Vec<Rows<'_>> {
    let mut banks: Vec<Rows> = of.banks.iter().map(|bank| rows(of, bank)).collect();
    for change in &of.changes.instruments {
        // not a limit: a change without its instrument does nothing
        let Some(channel) = of.channels.iter().find(|channel| channel.address == change.channel && channel.fitted) else { continue };
        let (Some(bank), Some(row), Some(place)) = (&change.bank, change.row.filter(|row| *row != 0), change.place.filter(|place| *place != 0)) else {
            continue;
        }; // not a limit: as 5.8 counts them
        let Some(bank) = of.banks.iter().position(|known| known.id == *bank) else { continue };
        // not a limit: a change that moves nothing
        banks.iter_mut().flatten().for_each(|row| row.retain(|other| other.address != channel.address));
        let rows = &mut banks[bank];
        // not a limit: a row after the last is a new one at the end
        if rows.len() < row as usize {
            rows.push(Vec::new());
        }
        let row = rows.len().min(row as usize) - 1; // not a limit: a row after the last is a new one at the end
        let place = rows[row].len().min(place as usize - 1); // not a limit: a place after the last means last
        rows[row].insert(place, channel);
    }
    banks
}

/// Steps 2 to 4: the faces of a bank that is open, counted from its upper left corner, and its size.
fn open(of: &ConsoleOf, rows: &Rows) -> (Vec<(Spot, Cells)>, [u32; 2]) {
    let (mut faces, mut wide, mut top) = (Vec::new(), 9, 1);
    for row in rows {
        let shown: Vec<&ChannelAnchor> = row.iter().copied().filter(|channel| is_shown(of, channel)).collect();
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
struct Bank {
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

/// What has a place so far.
#[derive(Default)]
struct Places(BTreeMap<Spot, Cells>);

impl Places {
    fn put(&mut self, spot: Spot, [left, top, width, height]: [u32; 4]) {
        if self.0.insert(spot.clone(), Cells { left, top, width, height }).is_some() {
            panic!("{spot:?} stands twice");
        }
    }
}

/// The window in cells, and in it the space for banks and strips. It begins at the left edge.
struct Space {
    window: [u32; 2],
    top: u32,
    wide: u32,
    rows: u32,
}

/// The channels of a bank one after the other, as they stand before the player changes anything. The annunciators keep this order.
fn in_order<'a>(of: &'a ConsoleOf, bank: &BankOf) -> Vec<&'a ChannelAnchor> {
    rows(of, bank).concat()
}

/// 5.2: everything but the banks and the strips.
fn regions(of: &ConsoleOf, [w, h]: [u32; 2], gate_limits: u32, places: &mut Places) -> Space {
    places.put(Spot::Top, [0, 0, w, 1]);
    places.put(Spot::Captions, [0, h - 2, w, 2]);
    let lamps: Vec<_> = of.banks.iter().flat_map(|bank| in_order(of, bank)).filter(|channel| channel.watched && channel.fitted).collect();
    let in_a_row = w / 5;
    for (i, channel) in (0..).zip(&lamps) {
        places.put(Spot::Annunciator(channel.address.clone()), [i % in_a_row * 5, 1 + i / in_a_row, 5, 1]);
    }
    let top = 1 + (lamps.len() as u32).div_ceil(in_a_row);
    let rows = h - 2 - top;
    let right = (w / 4).max(12); // not a limit: 5.2 gives the right column no less
    let wide = w - right;
    let gate = gate(gate_limits, rows - 3);
    places.put(Spot::Gate, [wide, h - 2 - gate, right, gate]);
    places.put(Spot::Steps, [wide, top, right, rows - gate]);
    Space { window: [w, h], top, wide, rows }
}

/// Step 5: the banks of each group, by their numbers.
fn groups(of: &ConsoleOf, rows: &[Rows]) -> Vec<Vec<usize>> {
    let first_moved: Vec<usize> = rows
        .iter()
        .map(|rows| {
            let all = rows.concat();
            of.moved.iter().position(|moved| all.iter().any(|channel| channel.address == *moved)).unwrap_or(usize::MAX) // not a limit: what is never moved comes last
        })
        .collect();
    let mut families: Vec<&String> = Vec::new();
    for bank in &of.banks {
        if !families.contains(&&bank.family) {
            families.push(&bank.family);
        }
    }
    let mut groups: Vec<Vec<usize>> = families.iter().map(|family| (0..of.banks.len()).filter(|i| of.banks[*i].family == **family).collect()).collect();
    groups.iter_mut().for_each(|group| group.sort_by_key(|bank| first_moved[*bank]));
    groups.sort_by_key(|group| first_moved[group[0]]);
    groups
}

/// The size of a bank as it stands now.
fn bank_size(bank: &Bank, is_folded: bool) -> [u32; 2] {
    if is_folded { [11, 1 + bank.lines.len() as u32] } else { bank.open.1 }
}

fn column(banks: &[Bank], group: &[usize], folded: &BTreeSet<usize>) -> Column {
    let sizes: Vec<[u32; 2]> = group.iter().map(|bank| bank_size(&banks[*bank], folded.contains(bank))).collect();
    (group.to_vec(), [widest(sizes.iter().map(|size| size[0])), sizes.iter().map(|size| size[1]).sum()])
}

fn highest(columns: &[Column]) -> u32 {
    widest(columns.iter().map(|(_, [_, height])| *height))
}

/// Steps 6 to 8: the columns, or nothing if the banks have to be one list.
/// `kept_open` are those that the player opened, which are folded last and one by one (5.8).
fn columns(banks: &[Bank], groups: &[Vec<usize>], space: &Space, folded: &mut BTreeSet<usize>, kept_open: &BTreeSet<usize>) -> Option<Vec<Column>> {
    let together = |columns: &[Column]| columns.iter().map(|(_, [width, _])| width).sum::<u32>();
    let fits = |columns: &[Column]| together(columns) <= space.wide && highest(columns) + 3 <= space.rows; // not a limit: whole cells
    loop {
        let mut columns: Vec<Column> = groups.iter().map(|group| column(banks, group, folded)).collect();
        // not a limit: whole cells
        while together(&columns) > space.wide && columns.len() != 1 {
            let (banks_of_last, _) = columns.pop().expect("there is more than one");
            let shortest = columns.iter_mut().min_by_key(|(_, [_, height])| *height).expect("one is left"); // not a limit: whole cells
            let group: Vec<usize> = shortest.0.iter().copied().chain(banks_of_last).collect();
            *shortest = column(banks, &group, folded);
        }
        if fits(&columns) {
            return Some(columns);
        }
        let may_fold = |bank: &&usize| !folded.contains(*bank) && !kept_open.contains(*bank);
        let still_open: Vec<&Vec<usize>> = groups.iter().filter(|group| group.iter().any(|bank| may_fold(&bank))).collect();
        let next = still_open
            .iter()
            .find(|group| !fits(&[column(banks, group, folded)]))
            .or_else(|| still_open.iter().find(|group| !group.iter().any(|bank| banks[*bank].guarded)))
            .or(still_open.first());
        let next: Vec<usize> = match next {
            Some(group) => group.iter().filter(may_fold).copied().collect(),
            // not a limit: the first bank that is still open
            None => vec![*groups.iter().flatten().find(|bank| !folded.contains(bank))?],
        };
        folded.extend(next);
    }
}

/// The titles, each by the number of its bank, how often that had one before, and where it stands.
type Titles = Vec<(usize, u32, [u32; 3])>;

fn put_columns(banks: &[Bank], columns: &[Column], top: u32, folded: &BTreeSet<usize>, places: &mut Places) -> Titles {
    let (mut x, mut titles) = (0, Vec::new());
    for (group, [width, _]) in columns {
        let mut y = top;
        for &bank in group {
            let is_folded = folded.contains(&bank);
            let [wide, high] = bank_size(&banks[bank], is_folded);
            titles.push((bank, 0, [x, y, wide]));
            if is_folded {
                (1..).zip(&banks[bank].lines).for_each(|(line, spot)| places.put(spot.clone(), [x, y + line, 11, 1]));
            } else {
                banks[bank].open.0.iter().for_each(|(spot, at)| places.put(spot.clone(), [x + at.left, y + at.top, at.width, at.height]));
            }
            y += high;
        }
        x += width;
    }
    titles
}

/// Something in the list of step 9: a title with how often its bank had one before, or a line.
enum Item<'a> {
    Title(usize, u32),
    Line(&'a Spot),
}

/// The list of all banks in columns of this height.
fn listed<'a>(banks: &'a [Bank], groups: &[Vec<usize>], height: usize) -> Vec<Vec<Item<'a>>> {
    let mut columns = vec![Vec::new()];
    for bank in groups.concat() {
        let mut again = 0;
        for item in std::iter::once(Item::Title(bank, 0)).chain(banks[bank].lines.iter().map(Item::Line)) {
            if columns.last().is_some_and(|column| column.len() == height) {
                columns.push(Vec::new());
                if matches!(item, Item::Line(_)) {
                    again += 1;
                    columns.last_mut().expect("there is one").push(Item::Title(bank, again));
                }
            }
            columns.last_mut().expect("there is one").push(item);
        }
    }
    columns
}

/// Step 9. Also how high the list is.
fn put_list(banks: &[Bank], groups: &[Vec<usize>], space: &Space, places: &mut Places) -> (Titles, u32) {
    let most = space.wide / 9;
    let wide = (space.wide / most).min(11); // not a limit: 5.5 has no wider line
    // One row holds a title and nothing under it, so the list begins with two.
    let height = (2..).find(|height| listed(banks, groups, *height).len() <= most as usize).expect("a list that is high enough fits"); // not a limit: 5.6 gives the list as many columns as fit
    let mut titles = Vec::new();
    for (i, column) in (0..).zip(listed(banks, groups, height)) {
        for (j, item) in (0..).zip(column) {
            let [x, y] = [i * wide, space.top + j];
            match item {
                Item::Title(bank, again) => titles.push((bank, again, [x, y, wide])),
                Item::Line(spot) => places.put(spot.clone(), [x, y, wide, 1]),
            }
        }
    }
    (titles, height as u32)
}

/// The titles and the controls in them: 5.4 and 5.9.
fn put_titles(of: &ConsoleOf, titles: Titles, places: &mut Places) {
    for (bank, again, [x, y, wide]) in titles {
        let BankOf { id, gauges, .. } = &of.banks[bank];
        places.put(Spot::Title(id.clone(), again), [x, y, wide, 1]);
        let mut end = x + wide - 1;
        places.put(Spot::Fold(id.clone(), again), [end, y, 1, 1]);
        for (name, cells) in gauges.iter().rev().filter(|_| again == 0) {
            end -= cells;
            places.put(Spot::Gauge(id.clone(), name.clone()), [end, y, *cells, 1]);
        }
    }
}

fn put_strips(of: &ConsoleOf, space: &Space, under: u32, places: &mut Places) {
    let mut wanted: Vec<&String> = Vec::new();
    for strip in of.changes.strips.as_ref().unwrap_or(&of.strips) {
        let is_there = of.channels.iter().any(|channel| channel.address == *strip && channel.fitted);
        if is_there && !wanted.contains(&strip) {
            wanted.push(strip);
        }
    }
    let rest = space.rows.saturating_sub(under);
    let strips = (rest / 3).min(wanted.len() as u32); // not a limit: as many as there is room for
    let high = rest.checked_div(strips).map_or(0, |rows| rows.min(6)); // not a limit: 5.6 has no higher strip
    for (i, strip) in (0..strips).zip(wanted) {
        places.put(Spot::Strip(strip.clone()), [0, space.top + under + i * high, space.wide, high]);
    }
}

/// Where everything stands with these rules, seen as a whole.
pub fn stands(of: &ConsoleOf, rules: &ConsoleRules) -> Stands {
    // 5.1
    let [across, down] = rules.window;
    let by_height = 28.0 * (down / 1080.0 * rules.text).max(0.75); // not a limit: how 5.1 cuts the window into cells
    let cell = by_height.min(across / 30.0); // not a limit: the same
    let count = |points: f64| (points / cell + 1e-6) as u32;

    let mut places = Places::default();
    let space = regions(of, [count(across), count(down)], rules.gate_limits, &mut places);
    let rows = rearranged(of);
    let bank = |rows: &Rows| {
        let all = rows.concat();
        let lines = all.iter().filter(|channel| keeps_its_line(channel)).map(|channel| Spot::Face(channel.address.clone())).collect();
        Bank { open: open(of, rows), lines, guarded: all.iter().any(|channel| channel.face == Face::Guarded) }
    };
    let banks: Vec<Bank> = rows.iter().map(bank).collect();
    let groups = groups(of, &rows);
    let by_hand = |folded: bool| -> BTreeSet<usize> {
        let last = |bank: &BankOf| of.changes.folded.iter().rev().find(|(id, _)| *id == bank.id).map(|(_, folded)| *folded);
        (0..of.banks.len()).filter(|i| last(&of.banks[*i]) == Some(folded)).collect()
    };
    let mut folded = by_hand(true);
    let columns = columns(&banks, &groups, &space, &mut folded, &by_hand(false));
    let (titles, height) = match &columns {
        Some(columns) => (put_columns(&banks, columns, space.top, &folded, &mut places), highest(columns)),
        None => put_list(&banks, &groups, &space, &mut places),
    };
    put_titles(of, titles, &mut places);
    put_strips(of, &space, height, &mut places);
    Stands {
        cell,
        cells: space.window,
        text_held_back: across / 30.0 < by_height, // not a limit: 5.1 says so
        places: places.0,
        folded: folded.into_iter().map(|bank| of.banks[bank].id.clone()).collect(),
        one_list: columns.is_none(),
        scrolls: height > space.rows, // not a limit: whole cells
    }
}
