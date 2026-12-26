//! What counts as a step back: a check or a row that is gone, and a number that may have got easier.

use conformance_register::{Row, State, Venue};

use super::history::Snapshot;
use crate::documents::{self, Defined, Part};
use crate::{ids, numbers};

/// Id and what happened to it.
pub fn back(before: &Snapshot, now: &Snapshot) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (id, old) in &before.defined {
        let what = match now.defined.get(id) {
            None => Some("it was removed".into()),
            Some(new) if new.parts.len() < old.parts.len() => Some(format!("its tables had {} rows about it and have {}", old.parts.len(), new.parts.len())),
            Some(new) => {
                let limit = limit(old, new).map(|(old, new)| format!("its limit went from {} to {}", quoted(&old), quoted(&new)));
                limit.or_else(|| words(id, (old, before), (new, now)))
            }
        };
        found.extend(what.map(|what| (id.clone(), what)));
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

fn quoted(limit: &str) -> String {
    if limit.is_empty() { "none".into() } else { format!("\"{limit}\"") }
}

/// The tolerances of a check that read differently and didn't get stricter beyond doubt.
fn limit(old: &Defined, new: &Defined) -> Option<(String, String)> {
    let (mut was, mut is): (Vec<&Part>, Vec<&Part>) = (old.parts.iter().collect(), new.parts.iter().collect());
    cancel(&mut was, &mut is, |a, b| a == b);
    // The same quantity is compared with itself.
    let mut moved = Vec::new();
    was.retain(|part| {
        let Some(i) = is.iter().position(|p| p.rest == part.rest) else { return true };
        moved.push((part.limit.as_str(), is.remove(i).limit.as_str()));
        false
    });
    let given = |parts: Vec<&'_ Part>| parts.into_iter().map(|p| p.limit.clone()).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    let (mut was, mut is) = (given(was), given(is));
    cancel(&mut was, &mut is, |a, b| a == b || got_its_unit(a, b));
    // A tolerance may move from the words into a column of its own.
    let packed = |text: &str| text.split_whitespace().collect::<String>();
    let rest = packed(&old.rest());
    let stood = |limit: &str| rest.contains(&packed(limit));
    let fine = |a: &str, b: &str| a == b || tightened(a, b) || got_its_unit(a, b) || a.is_empty() && stood(b);
    if let Some((a, b)) = moved.into_iter().find(|(a, b)| !fine(a, b)) {
        return Some((a.into(), b.into()));
    }
    let (paired, added) = (was.len() == is.len(), was.is_empty() && is.iter().all(|l| stood(l)));
    let fine = added || paired && was.iter().zip(&is).all(|(a, b)| fine(a, b));
    (!fine).then(|| (was.join("; "), is.join("; ")))
}

/// Takes away pairs that are the same.
pub fn cancel<T>(before: &mut Vec<T>, now: &mut Vec<T>, same: impl Fn(&T, &T) -> bool) {
    before.retain(|a| {
        let Some(i) = now.iter().position(|b| same(a, b)) else { return true };
        now.remove(i);
        false
    });
}

/// The other numbers in the words of a check, if they changed without a row that says whether they moved back.
fn words(id: &str, (old, before): (&Defined, &Snapshot), (new, now): (&Defined, &Snapshot)) -> Option<String> {
    // A number may move into the column for tolerances, which `limit` compares.
    if sizes(&old.promised) == sizes(&new.promised) {
        return None;
    }
    let (mut old, mut new) = (sizes(&old.rest()), sizes(&new.rest()));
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
    let list = |all: &[f64]| if all.is_empty() { "none".into() } else { all.iter().map(f64::to_string).collect::<Vec<_>>().join(", ") };
    (old != new).then(|| format!("the numbers in its words went from {} to {}", list(&old), list(&new)))
}

/// The numbers in the words of a check, in order of size. Ids, links and numbers of sources such as `[17]` are left out.
pub fn sizes(words: &str) -> Vec<f64> {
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

/// A number that stands alone in a cell, and its unit.
pub fn alone(text: &str) -> Option<(f64, String)> {
    let text = ["±", "≤", "factor ", "within "].iter().find_map(|word| text.strip_prefix(word)).unwrap_or(text);
    let (number, unit) = numbers::leading(text.trim())?;
    let unit = unit.trim();
    (!unit.contains(|c: char| c.is_ascii_digit())).then(|| (number, unit.to_owned()))
}

/// Whether a limit got stricter beyond doubt: one number with its unit, smaller than before. Of anything longer, such as
/// "1% after 100 days", only a person can tell.
fn tightened(old: &str, new: &str) -> bool {
    let plain = |text: &str| alone(text).filter(|(_, unit)| !unit.contains(char::is_whitespace));
    matches!((plain(old), plain(new)), (Some((before, unit)), Some((after, same))) if unit == same && (0.0..=before).contains(&after))
}

/// Whether only a unit was added, as when a table gets a column for it.
fn got_its_unit(old: &str, new: &str) -> bool {
    matches!((alone(old), alone(new)), (Some((before, unit)), Some((after, _))) if unit.is_empty() && before == after)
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
    let error = |row: &Row| Some(row.limit().ok()?.stated(row.error?));
    let grew = old.state == State::Miss && new.state == State::Miss && error(new) > error(old);
    grew.then(|| "its documented miss grew".into())
}

#[cfg(test)]
pub mod tests {
    use super::super::rows::Placed;
    use super::*;

    fn row(keys: &str) -> Row {
        let text = format!("[[check]]\nid='ABC-V1'\nquantity='q'\nsource='s'\n{keys}");
        conformance_register::rows(&text).unwrap().remove(0)
    }

    /// A check whose table has a row for each line of `words`, with these rows in the register.
    pub fn then(words: &str, limit: &str, rows: &[&str]) -> Snapshot {
        let mut documents = documents::Documents::default();
        let table: String = words.lines().map(|w| format!("| ABC-V1 | {w} | {limit} |\n")).collect();
        documents.add("docs/a.md", &format!("| ID | Expected | Tolerance |\n|---|---|---|\n{table}"));
        let rows = rows.iter().enumerate().map(|(i, keys)| {
            let text = format!("[[check]]\nid='ABC-V1'\nquantity='{i}'\nsource='s'\nunit='m'\nvenue='component test'\nstate='target'\n{keys}");
            Placed { file: "a.toml".into(), row: conformance_register::rows(&text).unwrap().remove(0) }
        });
        super::super::history::snapshot(documents.defined(), rows.collect(), String::new())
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

    #[test]
    fn a_number_in_words_may_move_as_its_row_does() {
        let old = then("Below 6 at 3 g", "", &["at_most=6"]);
        for (words, row, stepped) in [
            ("Below 5 at 3 g", "at_most=5", false),
            ("Below 7 at 3 g", "at_most=7", true),
            ("Below 5 at 3 g", "at_most=6", true),
            ("Below 5 at 2 g", "at_most=5", true),
            ("At 3 g", "at_most=6", true),
        ] {
            assert_eq!(!back(&old, &then(words, "", &[row])).is_empty(), stepped, "{words}, {row}");
        }
        assert!(!back(&then("Slow\nLow", "5%", &[]), &then("Slow", "5%", &[])).is_empty());
    }

    #[test]
    fn each_tolerance_of_a_check_is_compared_with_itself() {
        let table = |rows: &[(&str, &str)]| {
            let mut documents = documents::Documents::default();
            let rows: String = rows.iter().map(|(words, limit)| format!("| ABC-V1 | {words} | {limit} |\n")).collect();
            documents.add("docs/a.md", &format!("| ID | Expected | Tolerance |\n|---|---|---|\n{rows}"));
            documents.defined().remove("ABC-V1").unwrap()
        };
        let old = [("Speed", "2%"), ("Height", "10%")];
        for (rows, fine) in [
            (&[("Height", "10%"), ("Speed", "2%")][..], true),
            (&[("Speed", "1%"), ("Height", "9%")], true),
            (&[("Speed", "10%"), ("Height", "10%")], false),
            (&[("Speed", "10%"), ("Height", "2%")], false),
            (&[("Speed", ""), ("Height", "10%")], false),
            (&[("Fast", "2%"), ("High", "10%")], true),
            (&[("Fast", "1%"), ("High", "10%")], true),
            (&[("Fast", "3%"), ("High", "10%")], false),
            (&[("Speed", "2%"), ("Height", "10%"), ("Depth", "50%")], false),
        ] {
            assert_eq!(limit(&table(&old), &table(rows)).is_none(), fine, "{rows:?}");
        }
        for (words, tolerance, fine) in [("Off by at most 5 ms", "5 ms", true), ("Off by at most 5 ms", "50 ms", false), ("Off by at most 5 ms", "5 s", false)]
        {
            assert_eq!(limit(&table(&[("Off by at most 5 ms", "")]), &table(&[(words, tolerance)])).is_none(), fine);
        }
        assert!(limit(&table(&[("7 m", "0.05")]), &table(&[("7", "0.05 m")])).is_none());
    }
}
