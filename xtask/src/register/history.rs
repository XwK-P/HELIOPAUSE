//! No step back from `main` without a line in docs/decisions/checks.md.

use std::collections::{BTreeMap, BTreeSet};

use conformance_register::{Row, State, Venue};

use super::rows::{self, Placed};
use super::{FOLDER, simulation};
use crate::documents::{self, Defined};
use crate::{files, ids, numbers};

const DECISIONS: &str = "docs/decisions/checks.md";

struct Snapshot {
    defined: BTreeMap<String, Defined>,
    rows: BTreeMap<(String, String), Placed>,
    decisions: String,
}

pub fn problems(defined: BTreeMap<String, Defined>) -> Result<Vec<String>, String> {
    let commit = files::base()?;
    let before = at(&commit).map_err(|e| format!("{e} (in {}, the commit of main this change grew from)", &commit[..8]))?;
    let now = snapshot(defined, rows::read()?, files::read(DECISIONS).unwrap_or_default());
    let told = decided(&before.decisions, &now.decisions);
    let gone = gone(&before.decisions, &now.decisions);
    let mut found: Vec<String> = gone.iter().map(|(day, check)| format!("{DECISIONS}: the line of {day} about {check} is gone. Old lines stay")).collect();
    found.extend(unfinished(&now.decisions));
    found.extend(left_behind(&before, &now));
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
    Ok(snapshot(documents::at(commit)?.defined(), all, decisions))
}

fn snapshot(defined: BTreeMap<String, Defined>, rows: Vec<Placed>, decisions: String) -> Snapshot {
    Snapshot { defined, rows: rows.into_iter().map(|p| ((p.row.id.clone(), p.row.quantity.clone()), p)).collect(), decisions }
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
    let mut rows = text.lines().filter(|l| l.starts_with('|')).map(documents::cells);
    let Some(header) = rows.next() else { return Vec::new() };
    let empty = |row: &Vec<String>| header.iter().enumerate().find(|(i, _)| row.get(*i).is_none_or(|c| documents::plain(c).is_empty())).map(|(_, h)| h.clone());
    rows.filter_map(|row| Some(format!("{DECISIONS}: the line \"{}\" says nothing under {}", row.join(" | "), empty(&row)?))).collect()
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
            Some(new) if new.rows < old.rows => format!("its tables had {} rows about it and have {}", old.rows, new.rows),
            Some(new) => {
                let (old, new) = unjudged(id, (&old.rest, before), (&new.rest, now));
                if old == new {
                    continue;
                }
                let list = |all: Vec<f64>| if all.is_empty() { "none".into() } else { all.iter().map(f64::to_string).collect::<Vec<_>>().join(", ") };
                format!("the numbers in its words went from {} to {}", list(old), list(new))
            }
        };
        found.push((id.clone(), what));
    }
    for ((id, quantity), old) in &before.rows {
        let change = match now.rows.get(&(id.clone(), quantity.clone())) {
            None => Some("the row was removed".into()),
            Some(new) => loosened(&old.row, &new.row),
        };
        found.extend(change.map(|what| (id.clone(), format!("\"{quantity}\": {what}"))));
    }
    found
}

/// The numbers in the words of a check before and now, without those that a row of the register holds in both. Of these the
/// row says whether they moved back.
fn unjudged(id: &str, (old, before): (&str, &Snapshot), (new, now): (&str, &Snapshot)) -> (Vec<f64>, Vec<f64>) {
    let (mut old, mut new) = (sizes(old), sizes(new));
    for (key, row) in before.rows.iter().filter(|((of, _), _)| of == id) {
        let Some(after) = now.rows.get(key) else { continue };
        let wanted = |row: &Row| [row.expected, row.at_least, row.at_most];
        for pair in wanted(&row.row).into_iter().zip(wanted(&after.row)) {
            if let (Some(a), Some(b)) = pair
                && let (Some(i), Some(k)) = (old.iter().position(|n| *n == a), new.iter().position(|n| *n == b))
            {
                old.remove(i);
                new.remove(k);
            }
        }
    }
    (old, new)
}

/// Rows that stayed as they were although a number changed in the words they come from. A generated row follows by itself.
fn left_behind(before: &Snapshot, now: &Snapshot) -> Vec<String> {
    let count = |all: &[f64], n: f64| all.iter().filter(|m| **m == n).count();
    let held = |all: &Snapshot, id: &str| -> Vec<f64> { all.rows.values().filter(|p| p.row.id == id).flat_map(|p| p.row.limit_numbers()).collect() };
    let mut found = Vec::new();
    for ((id, quantity), new) in now.rows.iter().filter(|(_, p)| p.file != simulation::FILE) {
        let Some(old) = before.rows.get(&(id.clone(), quantity.clone())) else { continue };
        let (Some(was), Some(is)) = (before.defined.get(id), now.defined.get(id)) else { continue };
        if (old.row.limit_numbers(), &old.row.note) != (new.row.limit_numbers(), &new.row.note) {
            continue;
        }
        let (words, words_now) = (sizes(&was.promised), sizes(&is.promised));
        let moved = |n: f64| count(&words, n) > count(&words_now, n) && count(&held(before, id), n) <= count(&held(now, id), n);
        let stale = if new.row.note.is_some() { words != words_now || was.limit != is.limit } else { new.row.limit_numbers().into_iter().any(moved) };
        if stale {
            found.push(format!(
                "{}: a number changed in the words of {id} in {}, and this row didn't. Correct it, or say in its note how it follows from the new words",
                new.name(),
                is.place
            ));
        }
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
    // A test in the place of a design script is a step forward.
    if old.venue != new.venue && old.venue != Venue::DesignScript {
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
    if new.state < old.state && old.venue == new.venue {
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
        assert!(gone(before, &now).is_empty() && unfinished(&now).is_empty());
        assert_eq!(unfinished("| Date | Check | Why |\n|---|---|---|\n| 1 May | ABC-01 | |\n| 1 May | ABC-02 |\n| 1 May | ABC-03 | So |").len(), 2);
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
        let script = row("expected=1\nwithin=2\nunit='m'\nvenue='design script'\nstate='passing'");
        assert!(loosened(&script, &row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'")).is_none());
        assert!(loosened(&script, &row("expected=1\nwithin=2\nunit='m'\nvenue='design script'\nstate='target'")).is_some());
        let tuned = row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'\ntuned_for=['ABC-M2']");
        assert!(loosened(&tuned, &row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='target'")).is_some());
    }

    fn then(words: &str, limit: &str, rows: &[&str]) -> Snapshot {
        let mut documents = documents::Documents::default();
        let table: String = words.lines().map(|w| format!("| ABC-V1 | {w} | {limit} |\n")).collect();
        documents.add("docs/a.md", &format!("| ID | Expected | Tolerance |\n|---|---|---|\n{table}"));
        let rows = rows.iter().enumerate().map(|(i, keys)| {
            let text = format!("[[check]]\nid='ABC-V1'\nquantity='{i}'\nsource='s'\nunit='m'\nvenue='component test'\nstate='target'\n{keys}");
            Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }
        });
        snapshot(documents.defined(), rows.collect(), String::new())
    }

    #[test]
    fn a_number_in_words_may_move_as_its_row_does() {
        let old = then("Below 6 at 3 g", "", &["at_most=6"]);
        for (words, row, back) in [
            ("Below 5 at 3 g", "at_most=5", false),
            ("Below 7 at 3 g", "at_most=7", true),
            ("Below 5 at 3 g", "at_most=6", true),
            ("Below 5 at 2 g", "at_most=5", true),
            ("At 3 g", "at_most=6", true),
        ] {
            assert_eq!(!steps_back(&old, &then(words, "", &[row])).is_empty(), back, "{words}, {row}");
        }
        assert!(!steps_back(&then("Slow\nLow", "5%", &[]), &then("Slow", "5%", &[])).is_empty());
    }

    #[test]
    fn a_row_doesnt_stay_behind_its_words() {
        let noted = "expected=0\nwithin=0\nnote='never'";
        for (old, new, count) in [
            (then("2 m after 2 days", "", &["at_most=2"]), then("1 m after 2 days", "", &["at_most=2"]), 1),
            (then("2 m after 2 days", "", &["at_most=2"]), then("1 m after 2 days", "", &["at_most=1"]), 0),
            (then("5 m\n5 m", "", &["at_most=5", "at_least=5"]), then("5 m\n4 m", "", &["at_most=5", "at_least=4"]), 0),
            (then("Never", "2%", &[noted]), then("Never", "1%", &[noted]), 1),
            (then("Never", "2%", &[noted]), then("Never", "1%", &["expected=0\nwithin=0\nnote='never, also at 1%'"]), 0),
            (then("Never", "2%", &[noted]), then("Not once", "2%", &[noted]), 0),
        ] {
            assert_eq!(left_behind(&old, &new).len(), count);
        }
    }
}
