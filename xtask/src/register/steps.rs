//! What counts as a step back: a check or a row that is gone, and a number that may have got easier.

use conformance_register::{Row, State, Venue};

use super::history::Snapshot;
use super::pairs::{cancel, pair, reworded, shared};
use super::simulation;
use crate::documents::{self, Defined, Part};
use crate::{ids, numbers};

/// Id and what happened to it.
pub fn back(before: &Snapshot, now: &Snapshot) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (id, old) in &before.defined {
        let what = match now.defined.get(id) {
            None => Some("it was removed".into()),
            Some(new) if new.parts.len() < old.parts.len() => Some(format!("its tables had {} rows about it and have {}", old.parts.len(), new.parts.len())),
            Some(new) => limit(old, new).or_else(|| words(id, (old, before), (new, now))).map(|what| another_row(old, new).unwrap_or(what)),
        };
        found.extend(what.map(|what| (id.clone(), what)));
    }
    let placed = |all: &'_ Snapshot, others: &Snapshot| {
        all.rows.iter().filter(|(key, _)| !others.rows.contains_key(*key)).map(|(key, _)| key.clone()).collect::<Vec<_>>()
    };
    let (gone, fresh) = (placed(before, now), placed(now, before));
    let row = |all: &'_ Snapshot, keys: &[(String, String)]| keys.iter().map(|key| all.rows[key].row.clone()).collect::<Vec<Row>>();
    let (gone, fresh) = (row(before, &gone), row(now, &fresh));
    let (mut gone, mut fresh): (Vec<&Row>, Vec<&Row>) = (gone.iter().collect(), fresh.iter().collect());
    // A row whose quantity was put into other words is the same one.
    let mut kept = pair(&mut gone, &mut fresh, reworded);
    kept.extend(before.rows.iter().filter_map(|(key, old)| Some((&old.row, &now.rows.get(key)?.row))));
    for (old, new) in kept {
        let key = (new.id.clone(), new.quantity.clone());
        let change = loosened(old, new).map(|what| {
            let regained = now.rows[&key].file == simulation::FILE && (new.state < old.state || new.error != old.error);
            if regained { format!("{what} (state and error may be edited in {})", simulation::FILE) } else { what }
        });
        found.extend(change.map(|what| (new.id.clone(), format!("\"{}\": {what}", new.quantity))));
    }
    found.extend(gone.iter().map(|old| (old.id.clone(), format!("\"{}\": the row was removed", old.quantity))));
    found
}

/// Names a row that came to those that a check had, if they all stayed as they were.
fn another_row(old: &Defined, new: &Defined) -> Option<String> {
    let (mut was, mut is): (Vec<&Part>, Vec<&Part>) = (old.parts.iter().collect(), new.parts.iter().collect());
    cancel(&mut was, &mut is, |a, b| a == b);
    let first = is.first().filter(|_| was.is_empty())?;
    Some(format!("it got another row, \"{}\" with the tolerance {}", first.rest, quoted(&first.limit)))
}

fn quoted(limit: &str) -> String {
    if limit.is_empty() { "none".into() } else { format!("\"{limit}\"") }
}

/// What changed about the tolerances of a check, unless they got stricter beyond doubt.
fn limit(old: &Defined, new: &Defined) -> Option<String> {
    let (mut was, mut is): (Vec<&Part>, Vec<&Part>) = (old.parts.iter().collect(), new.parts.iter().collect());
    cancel(&mut was, &mut is, |a, b| a == b);
    let mut pairs = Vec::new();
    // The same quantity is compared with itself.
    was.retain(|part| {
        let Some(i) = is.iter().position(|p| p.rest == part.rest) else { return true };
        pairs.push((*part, is.remove(i)));
        false
    });
    // In other words it is known by its numbers, and then by the words that it kept.
    pairs.extend(pair(&mut was, &mut is, |a, b| usize::from(!sizes(&a.rest).is_empty() && sizes(&a.rest) == sizes(&b.rest))));
    // Words can deceive, so what they pair must also hold without them.
    let all = as_a_heap(&was, &is, &old.rest());
    pairs.extend(pair(&mut was, &mut is, |a, b| shared(&a.rest, &b.rest)));
    was.retain(|part| !part.limit.is_empty());
    is.retain(|part| !part.limit.is_empty());
    // The rest is known by its order.
    if was.len() == is.len() {
        pairs.extend(was.drain(..).zip(is.drain(..)));
    }
    let row = |part: &Part, other: &Part| if part.rest == other.rest { String::new() } else { format!(" (\"{}\")", part.rest) };
    if let Some((a, b)) = pairs.iter().find(|(a, b)| !no_looser(a, b, &a.rest)) {
        return Some(format!("its limit went from {}{} to {}{}", quoted(&a.limit), row(a, b), quoted(&b.limit), row(b, a)));
    }
    if let Some((a, b)) = pairs.iter().find(|(a, b)| a.unit != b.unit && !a.unit.is_empty() && !b.unit.is_empty()) {
        return Some(format!("its unit went from {}{} to {}{}", a.unit, row(a, b), b.unit, row(b, a)));
    }
    all.or_else(|| as_a_heap(&was, &is, &old.rest()))
}

/// Compares only the tolerances of some rows.
fn as_a_heap(was: &[&Part], is: &[&Part], rest: &str) -> Option<String> {
    let given = |parts: &[&'_ Part]| parts.iter().copied().filter(|p| !p.limit.is_empty()).cloned().collect::<Vec<Part>>();
    let (mut was, mut is) = (given(was), given(is));
    cancel(&mut was, &mut is, |a, b| a.limit == b.limit || !a.mixed && got_its_unit(&a.limit, &b.limit, rest));
    let added = was.is_empty() && is.iter().all(|new| no_looser(&Part::default(), new, rest));
    let paired = was.len() == is.len() && was.iter().zip(&is).all(|(a, b)| no_looser(a, b, rest));
    let list = |all: &[Part]| quoted(&all.iter().map(|p| p.limit.as_str()).collect::<Vec<_>>().join("; "));
    (!added && !paired).then(|| format!("its limit went from {} to {}", list(&was), list(&is)))
}

/// Whether a tolerance is the same or stricter, or stood in the other words before it moved into a column of its own.
fn no_looser(old: &Part, new: &Part, words: &str) -> bool {
    let (was, is) = (&old.limit, &new.limit);
    let stood = || {
        let Some((n, unit)) = alone(is) else { return false };
        numbers::followed(words).iter().any(|(m, after)| *m == n && (unit.is_empty() || begins_with(after.trim_start(), &unit)))
    };
    was == is || !old.mixed && (tightened(was, is, &[&old.unit, &new.unit]) || got_its_unit(was, is, words)) || was.is_empty() && stood()
}

/// Whether a text begins with a unit: `5 m` holds an `m`, `5 ms` and `5 m/s` don't.
fn begins_with(text: &str, unit: &str) -> bool {
    text.strip_prefix(unit).is_some_and(|after| !after.starts_with(|c: char| c.is_alphanumeric() || "/·⁻²³%°^".contains(c)))
}

/// The other numbers in the words of a check, if they changed without a row that says whether they moved back.
fn words(id: &str, (old, before): (&Defined, &Snapshot), (new, now): (&Defined, &Snapshot)) -> Option<String> {
    // A number may move into the column for tolerances, which `limit` compares, if none comes out of it instead.
    let stay = sizes(&old.promised) == sizes(&new.promised);
    let (mut old, mut new) = (sizes(&old.rest()), sizes(&new.rest()));
    let (mut left, mut came) = (old.clone(), new.clone());
    cancel(&mut left, &mut came, |a, b| a == b);
    if stay && came.is_empty() {
        return None;
    }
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
    let mut kept = documents::said(words);
    // The longest first, because `ORB-V1` also begins `ORB-V14a`.
    let whole = kept.clone();
    let mut named = ids::all(&whole);
    named.sort_by_key(|id| std::cmp::Reverse(id.len()));
    for id in named {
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

/// A number that stands alone in a cell, and its unit. That of `factor 2` is `factor`.
pub fn alone(text: &str) -> Option<(f64, String)> {
    let factor = numbers::factor(text);
    let text = factor.or_else(|| ["±", "≤", "within "].iter().find_map(|word| text.strip_prefix(word))).unwrap_or(text);
    let (number, unit) = numbers::leading(text.trim())?;
    let unit = if factor.is_some() && unit.is_empty() { "factor" } else { unit.trim() };
    // `5+` means at least 5.
    (!unit.contains(|c: char| c.is_ascii_digit()) && !unit.starts_with('+')).then(|| (number, unit.to_owned()))
}

/// Whether a limit got stricter beyond doubt: one number with its unit, smaller than before. Of anything longer, such as
/// "1% after 100 days", only a person can tell. `units` are those that the table names, and may hold several words.
fn tightened(old: &str, new: &str, units: &[&str]) -> bool {
    let (old, new) = without_brackets(old, new);
    let plain = |text: &str| alone(text).filter(|(_, unit)| !unit.contains(char::is_whitespace) || units.contains(&unit.as_str()));
    matches!((plain(old), plain(new)), (Some((before, unit)), Some((after, same))) if unit == same && (0.0..=before).contains(&after))
}

/// Two tolerances without the brackets that both stand in.
fn without_brackets<'a>(old: &'a str, new: &'a str) -> (&'a str, &'a str) {
    let inside = |text: &'a str| text.strip_prefix('(')?.strip_suffix(')').filter(|t| !t.contains(['(', ')']));
    inside(old).zip(inside(new)).unwrap_or((old, new))
}

/// Whether only a unit was added that the words name for their quantity: after a comma, as in `Speed, m/s`, or in a cell that
/// is a number with its unit, such as `7 m`.
fn got_its_unit(old: &str, new: &str, words: &str) -> bool {
    let (old, new) = without_brackets(old, new);
    let (Some((before, none)), Some((after, unit))) = (alone(old), alone(new)) else { return false };
    let names =
        |cell: &str| cell.rsplit_once(", ").is_some_and(|(_, last)| last.trim() == unit) || alone(cell).is_some_and(|(_, of)| of == unit && unit != "factor");
    none.is_empty() && before == after && words.split(" | ").flat_map(|cell| cell.split("; ")).any(|cell| names(cell.trim()))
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
    match (old.worst(), new.worst()) {
        (Some(before), Some(after)) if after > before => Some("its documented miss grew".into()),
        // Without it, whoever makes the check pass no longer sees how far off it may be.
        (Some(_), None) if new.state != State::Passing && old.venue == new.venue => Some("it no longer says how far off the document has it".into()),
        _ => None,
    }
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
            ("(5%)", "(4%)", true),
            ("5%", "(4%)", false),
            ("Factor 2", "a factor of 1.5", true),
            ("factor of 2", "Factor 3", false),
            ("5 N m", "4 N m", true),
            ("5 N m", "6 N m", false),
            ("5 or more", "4 or more", false),
            ("5+", "4+", false),
            ("(5+)", "(4+)", false),
            ("(5 K)", "(4 K)", true),
        ] {
            assert_eq!(tightened(old, new, &["N m"]), stricter, "{old} to {new}");
        }
    }

    #[test]
    fn numbers_in_words_are_compared_and_references_are_not() {
        assert_eq!(sizes("At most 2 minutes ([08](08-platforms.md), SAV-09) [17, 3], three times"), [2.0, 3.0]);
        assert_eq!(sizes("At most 20 minutes [18] for one of 1 or two"), [1.0, 2.0, 20.0]);
        assert_eq!(sizes("As ORB-V1, ORB-V14a and ORB-V1 say, 3"), [3.0]);
    }

    #[test]
    fn tells_a_step_back_from_a_step_forward() {
        let old = row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3.0");
        for (new, back) in [
            ("expected=1\nwithin=1\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3.0", false),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='passing'", false),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=4", true),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3", true),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=3.00", false),
            ("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror=2.9", false),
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
        let miss = |error: &str| row(&format!("expected=9\nwithin_factor=2\nunit='m'\nvenue='component test'\nstate='miss'\nerror={error}"));
        for (old, new, back) in
            [("7.04", "7", true), ("7.04", "6", false), ("0.20", "5.0", false), ("0.20", "0.2", true), ("5", "0.2", true), ("0.2", "0.25", false)]
        {
            assert_eq!(loosened(&miss(old), &miss(new)).is_some(), back, "{old} to {new}");
        }
        let known = |venue: &str, state: &str| row(&format!("expected=9\nwithin=2\nunit='m'\nvenue='{venue}'\nstate={state}"));
        let target = known("component test", "'target'\nerror=3.0");
        for (state, back) in [
            ("'target'\nerror=2.9", false),
            ("'target'\nerror=3.1", true),
            ("'target'\nerror=3", true),
            ("'target'", true),
            ("'miss'\nerror=3.0", false),
            ("'miss'\nerror=3.1", true),
            ("'passing'", false),
        ] {
            assert_eq!(loosened(&target, &known("component test", state)).is_some(), back, "{state}");
        }
        assert!(loosened(&known("component test", "'target'"), &target).is_none());
        let script = known("design script", "'miss'\nerror=3.0");
        assert_eq!(
            ["'target'", "'target'\nerror=3.0", "'target'\nerror=3.1"].map(|s| loosened(&script, &known("component test", s)).is_some()),
            [false, false, true]
        );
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
        let more = back(&then("Slow", "5%", &[]), &then("Slow\nLow", "5%", &[]));
        assert_eq!(more[0].1, "it got another row, \"Low\" with the tolerance \"5%\"");
        // The tolerance got smaller, and only because it took the place of the expected value.
        assert_eq!(back(&then("3", "30%", &[]), &then("30", "3%", &[]))[0].1, "the numbers in its words went from 3 to 30");
        assert!(back(&then("At most 5 ms", "", &[]), &then("Delay", "5 ms", &[])).is_empty());
    }

    #[test]
    fn a_row_in_other_words_is_the_same_row() {
        let two = |first: &str, second: &str| {
            let rows = [first, second].into_iter().map(|quantity| {
                let row = Row { quantity: quantity.into(), ..row("expected=1\nwithin=2\nunit='m'\nvenue='component test'\nstate='passing'") };
                Placed { file: "a.toml".into(), row }
            });
            super::super::history::snapshot(then("Slow", "", &[]).defined, rows.collect(), String::new())
        };
        let old = two("speed on one core, band", "height");
        for (first, second, steps) in [
            ("speed on one processor core, band", "height", 0),
            ("height", "speed on one processor core", 0),
            ("speed on two cores, band", "height", 1),
            ("speed on one processor core, band", "speed on one core, band", 0),
            ("speed after 3 days", "height", 1),
        ] {
            assert_eq!(back(&old, &two(first, second)).len(), steps, "{first}, {second}");
        }
        let script = |mut snapshot: Snapshot| {
            snapshot.rows.values_mut().for_each(|p| p.row.venue = Venue::DesignScript);
            snapshot
        };
        assert!(back(&script(two("speed on one core, band", "height")), &two("speed on one processor core, band", "height")).is_empty());
        assert_eq!(back(&old, &script(two("speed on one processor core, band", "height"))).len(), 2);
        let mut fewer = two("height", "speed on one processor core");
        fewer.rows.retain(|(_, quantity), _| quantity != "height");
        assert_eq!(back(&old, &fewer)[0].1, "\"height\": the row was removed");
    }

    /// A check with these words and tolerances.
    fn table(rows: &[(&str, &str)]) -> Defined {
        let mut documents = documents::Documents::default();
        let rows: String = rows.iter().map(|(words, limit)| format!("| ABC-V1 | {words} | {limit} |\n")).collect();
        documents.add("docs/a.md", &format!("| ID | Expected | Tolerance |\n|---|---|---|\n{rows}"));
        documents.defined().remove("ABC-V1").unwrap()
    }

    #[test]
    fn each_tolerance_of_a_check_is_compared_with_itself() {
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
        let told = limit(&table(&old), &table(&[("Speed, m/s", "10%"), ("Height, m", "2%")])).unwrap();
        assert_eq!(told, "its limit went from \"2%\" (\"Speed\") to \"10%\" (\"Speed, m/s\")");
        assert!(limit(&table(&old), &table(&[("Fast", "10%"), ("High", "2%")])).is_some());
        for (words, tolerance, fine) in [("Off by at most 5 ms", "5 ms", true), ("Off by at most 5 ms", "50 ms", false), ("Off by at most 5 ms", "5 s", false)]
        {
            assert_eq!(limit(&table(&[("Off by at most 5 ms", "")]), &table(&[(words, tolerance)])).is_none(), fine);
        }
        for (words, old, new, fine) in [
            ("Length; 7 m", "0.05", "0.05 m", true),
            ("Speed, m/s", "5", "5 m/s", true),
            ("Speed, m/s", "5", "5 m", false),
            ("Speed, m/s", "5", "5 s", false),
            ("Speed, m/s", "5", "5 km/s", false),
            ("327; 325 K", "5", "5%", false),
            ("Length; 7 m", "5", "factor 5", false),
            ("Length; 7 m", "5", "factor 3", false),
            ("At most 0.5%", "", "5%", false),
            ("At most 1.5 m", "", "5 m", false),
            ("Below 10⁻¹²", "", "10⁻¹", false),
            ("At most 5 ms", "", "5 m", false),
            ("At most 5 ms", "", "5 ms", true),
            ("Below 10⁻¹²", "", "10⁻¹²", true),
            ("Speed by day and by night, m/s", "(5)", "(5 m/s)", true),
            ("Speed by day and by night, m/s", "(5)", "(5%)", false),
            ("The pump's delay, ms; 90", "5", "5 s", false),
            ("Stretch in the wind, mm; 90", "5", "5 in", false),
            ("Speed at 40% thrust, m/s; 1,661", "5", "5%", false),
            ("Share of the runs, %; 90", "5", "5%", true),
        ] {
            assert_eq!(limit(&table(&[(words, old)]), &table(&[(words, new)])).is_none(), fine, "{words}: {old} to {new}");
        }
    }

    #[test]
    fn rows_in_other_words_are_known_by_what_they_kept() {
        let old = table(&[("Speed, m/s; 1,661", "1%"), ("Height, km; 40", "2%")]);
        assert!(limit(&old, &table(&[("Speed; 1,661 m/s", "2%"), ("Height; 40 km", "1%")])).is_some());
        assert!(limit(&old, &table(&[("Height; 40 km", "2%"), ("Speed; 1,661 m/s", "1%")])).is_none());
        let old = table(&[("Shuts slowly at rest", "2%"), ("Shuts slowly in the wind", "5%")]);
        assert!(limit(&old, &table(&[("Shuts softly at rest", "5%"), ("Shuts softly in the wind", "2%")])).is_some());
        assert!(limit(&old, &table(&[("Shuts softly in the wind", "5%"), ("Shuts softly at rest", "2%")])).is_none());
        // Words that pair a row with the wrong one hide nothing.
        let old = table(&[("Speed at rest", "2%"), ("Speed in the wind", "5%")]);
        assert!(limit(&old, &table(&[("Speed in the calm", "4%"), ("Speed, strong wind", "1%")])).is_some());
        assert!(limit(&old, &table(&[("Speed when at rest", "1%"), ("Speed in a wind", "4%")])).is_none());
        // Rows before them that nothing can be compared with don't hide them.
        let old = table(&[("Mass; 5", "3%"), ("Force; 6", "4%"), ("Speed, m/s; 1,661", "1%"), ("Height, km; 40", "2%")]);
        assert!(limit(&old, &table(&[("Mass; 7", "3%"), ("Force; 8", "4%"), ("Speed; 1,661 m/s", "2%"), ("Height; 40 km", "1%")])).is_some());
    }
}
