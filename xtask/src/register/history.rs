//! No step back from `main` without a line in docs/decisions/checks.md.

use std::collections::{BTreeMap, BTreeSet};

use conformance_register::{Row, State};

use super::{FOLDER, rows};
use crate::documents::{self, Defined};
use crate::{files, ids, numbers};

const DECISIONS: &str = "docs/decisions/checks.md";

struct Snapshot {
    defined: BTreeMap<String, Defined>,
    rows: BTreeMap<(String, String), Row>,
    decisions: String,
}

pub fn problems(defined: BTreeMap<String, Defined>) -> Result<Vec<String>, String> {
    let commit = files::base()?;
    let before = at(&commit).map_err(|e| format!("{e} (in {}, the commit of main this change grew from)", &commit[..8]))?;
    let rows = rows::read()?.into_iter().map(|p| p.row).collect();
    let now = snapshot(defined, rows, files::read(DECISIONS).unwrap_or_default());
    let told = decided(&before.decisions, &now.decisions);
    let gone = gone(&before.decisions, &now.decisions);
    let mut found: Vec<String> = gone.iter().map(|(day, check)| format!("{DECISIONS}: the line of {day} about {check} is gone. Old lines stay")).collect();
    let steps = steps_back(&before, &now).into_iter().filter(|(id, _)| !told.iter().any(|named| ids::means(named, id)));
    found.extend(steps.map(|(id, what)| format!("{FOLDER}: {id}: {what}, and no new line in {DECISIONS} is about it")));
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
    Ok(snapshot(documents::at(commit)?.defined(), all.into_iter().map(|p| p.row).collect(), decisions))
}

fn snapshot(defined: BTreeMap<String, Defined>, rows: Vec<Row>, decisions: String) -> Snapshot {
    Snapshot { defined, rows: rows.into_iter().map(|r| ((r.id.clone(), r.quantity.clone()), r)).collect(), decisions }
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

/// Day and check of each line of the list.
fn lines(text: &str) -> Vec<(String, String)> {
    let rows = text.lines().filter(|l| l.starts_with('|')).map(documents::cells);
    rows.filter_map(|row| Some((row.first()?.clone(), documents::plain(row.get(1)?)))).collect()
}

/// The lines that `all` has more often than `others`.
fn more(all: &[(String, String)], others: &[(String, String)]) -> Vec<(String, String)> {
    let count = |all: &[(String, String)], line: &(String, String)| all.iter().filter(|l| *l == line).count();
    all.iter().filter(|line| count(all, line) > count(others, line)).cloned().collect()
}

/// Id and what happened to it.
fn steps_back(before: &Snapshot, now: &Snapshot) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (id, old) in &before.defined {
        let what = match now.defined.get(id) {
            None => "it was removed".into(),
            Some(new) if old.limit != new.limit && !old.limit.is_empty() && !tightened(&old.limit, &new.limit) => {
                format!("its limit went from \"{}\" to \"{}\"", old.limit, new.limit)
            }
            Some(new) if sizes(&old.rest) != sizes(&new.rest) => {
                let list = |all: Vec<f64>| if all.is_empty() { "none".into() } else { all.iter().map(f64::to_string).collect::<Vec<_>>().join(", ") };
                format!("the numbers in its words went from {} to {}", list(sizes(&old.rest)), list(sizes(&new.rest)))
            }
            Some(_) => continue,
        };
        found.push((id.clone(), what));
    }
    for ((id, quantity), old) in &before.rows {
        let change = match now.rows.get(&(id.clone(), quantity.clone())) {
            None => Some("the row was removed".into()),
            Some(new) => loosened(old, new),
        };
        found.extend(change.map(|what| (id.clone(), format!("\"{quantity}\": {what}"))));
    }
    found
}

/// The numbers in the words of a check, in order of size. Ids, links and numbers of sources such as `[17]` are left out.
fn sizes(words: &str) -> Vec<f64> {
    let mut kept = String::new();
    let mut plainer = words.to_owned();
    while let Some(start) = plainer.find("](") {
        let end = plainer[start..].find(')').map_or(plainer.len(), |end| start + end + 1);
        plainer.replace_range(start + 1..end, "");
    }
    for part in plainer.split_inclusive(']') {
        let source = |inside: &str| inside.chars().all(|c| c.is_ascii_digit() || ", ]–-†".contains(c));
        kept.push_str(part.rfind('[').filter(|open| source(&part[open + 1..])).map_or(part, |open| &part[..open]));
    }
    let mut kept = documents::plain(&kept);
    for id in ids::all(&kept.clone()) {
        kept = kept.replace(id, " ");
    }
    let mut found = numbers::all(&kept);
    // The word "one" is mostly no number, and where it is, what it changes to shows.
    for _ in kept.split(|c: char| !c.is_alphabetic()).filter(|w| w.eq_ignore_ascii_case("one")) {
        if let Some(i) = found.iter().position(|n| *n == 1.0) {
            found.swap_remove(i);
        }
    }
    found.sort_by(f64::total_cmp);
    found
}

/// Whether a limit got stricter beyond doubt: one number with its unit, smaller than before. Of anything longer, such as
/// "1% after 100 days", only a person can tell.
fn tightened(old: &str, new: &str) -> bool {
    let alone = |text: &str| -> Option<(f64, String)> {
        let text = ["±", "≤", "factor ", "within "].iter().find_map(|word| text.strip_prefix(word)).unwrap_or(text);
        let (number, unit) = numbers::leading(text.trim())?;
        let unit = unit.trim();
        (!unit.contains(|c: char| c.is_whitespace() || c.is_ascii_digit())).then(|| (number, unit.to_owned()))
    };
    matches!((alone(old), alone(new)), (Some((before, unit)), Some((after, same))) if unit == same && (0.0..=before).contains(&after))
}

fn loosened(old: &Row, new: &Row) -> Option<String> {
    if old.unit != new.unit {
        return Some(format!("its unit went from {} to {}", old.unit, new.unit));
    }
    if old.venue != new.venue {
        return Some(format!("its venue went from {:?} to {:?}", old.venue, new.venue));
    }
    if let (Ok(before), Ok(after)) = (old.limit(), new.limit())
        && !after.as_strict_as(before)
    {
        return Some(format!("its limit went from {before} to {after}"));
    }
    if let Some(model) = old.tuned_for.iter().find(|m| !new.tuned_for.contains(m)) {
        return Some(format!("it no longer says that a number of {model} was tuned to it"));
    }
    if new.state < old.state {
        return Some(format!("its state went back from {:?} to {:?}", old.state, new.state));
    }
    let grew = old.state == State::Miss && new.state == State::Miss && new.error > old.error;
    grew.then(|| "its documented miss grew".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(keys: &str) -> Row {
        let text = format!("[[check]]\nid='ABC-V1'\nquantity='q'\nsource='s'\n{keys}");
        conformance_register::rows(&text).unwrap().remove(0)
    }

    #[test]
    fn a_smaller_tolerance_is_stricter_and_a_smaller_least_is_not() {
        for (old, new, stricter) in [
            ("1 mm", "0.5 mm", true),
            ("factor 2", "factor 1.5", true),
            ("6.5 × 10⁻⁶", "10⁻⁷", true),
            ("±5%", "2%", true),
            ("5% on speed, 10 m", "5% on speed, 9 m", false),
            ("1% after 100 days", "1% after 1 days", false),
            ("minimum 5", "minimum 1", false),
            ("12 of 12", "1 of 1", false),
            ("1 mm", "2 mm", false),
            ("1 mm", "0.5 m", false),
            ("at least 5", "at least 4", false),
            ("6.5 × 10⁻⁵", "6.5 × 10⁻⁴", false),
            ("5%", "5% or 1%", false),
        ] {
            assert_eq!(tightened(old, new), stricter, "{old} to {new}");
        }
    }

    #[test]
    fn numbers_in_words_are_compared_and_references_are_not() {
        assert_eq!(sizes("At most 2 minutes ([08](08-platforms.md), SAV-09) [17, 3], three times"), [2.0, 3.0]);
        assert_eq!(sizes("At most 20 minutes [18] for one of 1 or two"), [1.0, 2.0, 20.0]);
    }

    #[test]
    fn a_line_is_about_the_check_in_its_second_cell() {
        let before = "| Date | Check | What |\n|---|---|---|\n| 1 May | ABC-01 | Old |\n| 1 May | ABC-05 | Old |";
        let now = format!("{before} reworded, and ABC-02\n| 2 May | ABC-V3a, b | Like ABC-04 |\n| 1 May | ABC-05 | Again |");
        assert_eq!(decided(before, &now).iter().collect::<Vec<_>>(), ["ABC-05", "ABC-V3a", "ABC-V3b"]);
        assert!(gone(before, &now).is_empty());
        assert_eq!(gone(before, &now.replace("1 May | ABC-01", "3 May | ABC-01")).len(), 1);
    }

    #[test]
    fn tells_a_step_back_from_a_step_forward() {
        let old = row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3");
        for (new, back) in [
            ("expected=1\nwithin=1\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3", false),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='passing'", false),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=4", true),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'", true),
            ("expected=1\nwithin=3\nunit='m'\nvenue='component test'\nstate='passing'", true),
            ("expected=2\nwithin=1\nunit='m'\nvenue='component test'\nstate='passing'", true),
            ("expected=1\nwithin=2\nunit='cm'\nvenue='component test'\nstate='passing'", true),
            ("expected=1\nwithin=2\nunit='m'\nvenue='graphics card'\nstate='passing'", true),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='passing'\ntuned_for=['ABC-M2']", false),
        ] {
            assert_eq!(loosened(&old, &row(new)).is_some(), back, "{new}");
        }
        let tuned = row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'\ntuned_for=['ABC-M2']");
        assert!(loosened(&tuned, &row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'")).is_some());
    }
}
