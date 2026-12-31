//! No step back from `main` without a line in docs/decisions/checks.md.

use std::collections::{BTreeMap, BTreeSet};

use super::rows::{self, Placed};
use super::{FOLDER, follow, steps};
use crate::documents::{self, Defined};
use crate::{files, ids};

pub const DECISIONS: &str = "docs/decisions/checks.md";

/// The register and the documents at one moment.
pub struct Snapshot {
    pub defined: BTreeMap<String, Defined>,
    /// By id and quantity.
    pub rows: BTreeMap<(String, String), Placed>,
    decisions: String,
}

pub fn problems(defined: BTreeMap<String, Defined>) -> Result<Vec<String>, String> {
    let commit = files::base("HEAD")?;
    let before = at(&commit).map_err(|e| format!("{e} (in {}, the commit of main this change grew from)", &commit[..8]))?;
    let now = snapshot(defined, rows::read()?, files::read(DECISIONS).unwrap_or_default());
    let told = decided(&before.decisions, &now.decisions);
    let gone = gone(&before.decisions, &now.decisions);
    let mut found: Vec<String> = gone.iter().map(|(day, check)| format!("{DECISIONS}: the line of {day} about {check} is gone. Old lines stay")).collect();
    found.extend(unfinished(&now.decisions));
    found.extend(follow::left_behind(&before, &now));
    let steps = steps::back(&before, &now).into_iter().filter(|(id, _)| !told.iter().any(|named| ids::means(named, id)));
    found.extend(steps.map(|(id, what)| format!("{FOLDER}: {id}: {what}, and no new line in the table of {DECISIONS} is about it")));
    Ok(found)
}

fn at(commit: &str) -> Result<Snapshot, String> {
    let listing = files::git(&["ls-tree", "-r", "-z", "--name-only", commit, "--", FOLDER])?;
    let mut paths = vec![DECISIONS];
    paths.extend(listing.split('\0').filter(|p| rows::holds_rows(p)));
    let mut texts = files::at(commit, &paths)?.into_iter().map(Option::unwrap_or_default);
    let decisions = texts.next().unwrap_or_default();
    let mut all = Vec::new();
    for (path, text) in paths[1..].iter().zip(texts) {
        all.extend(rows::parse(path, &text)?);
    }
    Ok(snapshot(documents::at(commit)?.defined(), all, decisions))
}

pub fn snapshot(defined: BTreeMap<String, Defined>, rows: Vec<Placed>, decisions: String) -> Snapshot {
    Snapshot { defined, rows: rows.into_iter().map(|p| ((p.row.id.clone(), p.row.quantity.clone()), p)).collect(), decisions }
}

/// `main`'s list with the lines that a change added at the end. Git can't merge two that both did that. Fails if the change did
/// anything else to the list, because then somebody has to look.
pub fn joined(before: &str, main: &str, change: &str) -> Result<String, String> {
    let new = change.strip_prefix(before).filter(|new| new.ends_with('\n') && new.lines().all(|line| line.starts_with('|')));
    let new = new.ok_or("the change does more than add lines at its end")?;
    if ![before, main].iter().all(|text| text.ends_with('\n') && text.lines().last().is_some_and(|line| line.starts_with('|'))) {
        return Err("there it doesn't end with the table".into());
    }
    // Both sides may have the same line from elsewhere.
    let is_there = |line: &&str| main.lines().any(|old| old == *line) && !before.lines().any(|old| old == *line);
    Ok(new.lines().filter(|line| !is_there(line)).fold(main.to_owned(), |all, line| all + line + "\n"))
}

/// The checks that new lines of the list are about. Only their second cell counts, not what the reasons mention. A line is
/// new if there are more of its day about the same check than before, so an old one in other words is not.
fn decided(before: &str, now: &str) -> BTreeSet<String> {
    more(&lines(now), &lines(before))
        .iter()
        .flat_map(|(_, cell)| ids::listed(cell).and_then(Result::ok).unwrap_or_else(|| ids::all(cell).into_iter().map(str::to_owned).collect()))
        .collect()
}

/// Lines that the list had and has no more.
fn gone(before: &str, now: &str) -> Vec<(String, String)> {
    more(&lines(before), &lines(now))
}

/// Lines of the list that leave a column empty, such as who agreed.
fn unfinished(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for table in documents::tables(text) {
        for (line, row) in &table.rows {
            let mut columns = table.header.iter().enumerate();
            if let Some((_, empty)) = columns.find(|(i, _)| row.get(*i).is_none_or(|c| documents::says_nothing(&documents::plain(c)))) {
                let cell = row.iter().zip(&table.header).find(|(_, name)| *name == empty).map(|(cell, _)| cell).filter(|cell| !cell.is_empty());
                let read = cell.map(|cell| documents::start_again(cell)).unwrap_or_default();
                found.push(format!("{DECISIONS}: line {line} says nothing under \"{empty}\"{read}"));
            }
        }
    }
    found
}

/// Day and check of each line of the list. A line that no reader sees in the table is none.
fn lines(text: &str) -> Vec<(String, String)> {
    let far_left = |number: usize| text.lines().nth(number - 1).is_some_and(|line| line.starts_with('|'));
    let rows = documents::tables(text).into_iter().flat_map(|table| table.rows).filter(|(number, _)| far_left(*number));
    rows.filter_map(|(_, row)| Some((row.first()?.clone(), documents::plain(row.get(1)?)))).collect()
}

/// The lines that `all` has more often than `others`.
fn more(all: &[(String, String)], others: &[(String, String)]) -> Vec<(String, String)> {
    let count = |all: &[(String, String)], line: &(String, String)| all.iter().filter(|l| *l == line).count();
    all.iter().filter(|line| count(all, line) > count(others, line)).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_from_both_sides_stay_in_the_list() {
        const LIST: &str = "| Date | Check |\n|---|---|\n| 1 May | ABC-01 |\n";
        let with = |lines: &str| format!("{LIST}{lines}");
        for (main, change, wanted) in
            [("| a |\n", "| b |\n| c |\n", "| a |\n| b |\n| c |\n"), ("| a |\n| b |\n", "| b |\n| a |\n| c |\n", "| a |\n| b |\n| c |\n")]
        {
            assert_eq!(joined(LIST, &with(main), &with(change)), Ok(with(wanted)));
        }
        let reworded = LIST.replace("ABC-01", "ABC-01, 02");
        assert_eq!(joined(LIST, &format!("{reworded}| a |\n"), &with("| b |\n")), Ok(format!("{reworded}| a |\n| b |\n")));
        // The same line again is another agreement, and here nothing is new.
        assert_eq!(joined(LIST, &with("| a |\n"), &with("| 1 May | ABC-01 |\n")), Ok(with("| a |\n| 1 May | ABC-01 |\n")));
        for (main, change) in [
            (with("| a |\n"), format!("{reworded}| b |\n")),
            (with("| a |\n"), format!("| b |\n{LIST}")),
            (with("| a |\n"), with("| b |\n\nSo be it.\n")),
            (with("| a |\n"), with("| b |")),
            (with("\nSo be it.\n"), with("| b |\n")),
        ] {
            assert!(joined(LIST, &main, &change).is_err(), "{main}\nand\n{change}");
        }
    }

    #[test]
    fn a_line_is_about_the_check_in_its_second_cell() {
        let before = "| Date | Check | What |\n|---|---|---|\n| 1 May | ABC-01 | Old |\n| 1 May | ABC-05 | Old |";
        let now = format!("{before} reworded, and ABC-02\n| 2 May | ABC-V3a, b | Like ABC-04 |\n| 1 May | ABC-05 | Again |");
        assert_eq!(decided(before, &now).iter().collect::<Vec<_>>(), ["ABC-05", "ABC-V3a", "ABC-V3b"]);
        assert!(gone(before, &now).is_empty() && unfinished(&now).is_empty());
        assert_eq!(unfinished("| Date | Check | Why |\n|---|---|---|\n| 1 May | ABC-01 | |\n| 1 May | ABC-02 |\n| 1 May | ABC-03 | So |").len(), 2);
        assert_eq!(gone(before, &now.replace("1 May | ABC-01", "3 May | ABC-01")).len(), 1);
        for hidden in ["\n\n| 2 May | ABC-07 | |", "\n```\n| 2 May | ABC-07 | |\n```", "\n<!--\n| 2 May | ABC-07 | |\n-->", "\n    | 2 May | ABC-07 | |"] {
            assert!(decided(before, &format!("{before}{hidden}")).is_empty(), "{hidden}");
        }
    }
}
