//! No step back from `main` without a line in docs/decisions/checks.md.

use std::collections::BTreeMap;

use conformance_register::{Row, State};

use super::index::{self, Index};
use super::{FOLDER, rows};
use crate::{files, ids, numbers};

const DECISIONS: &str = "docs/decisions/checks.md";

#[derive(Default)]
struct Snapshot {
    index: Index,
    rows: BTreeMap<(String, String), Row>,
    decisions: String,
}

pub fn problems() -> Result<Vec<String>, String> {
    let (before, now) = (at(&files::base()?)?, now()?);
    let told = |id: &str| {
        let new = now.decisions.lines().filter(|line| line.starts_with('|') && !before.decisions.lines().any(|b| b == *line));
        new.flat_map(ids::all).any(|named| ids::means(named, id))
    };
    let steps = steps_back(&before, &now);
    Ok(steps.into_iter().filter(|(id, _)| !told(id)).map(|(id, what)| format!("{FOLDER}: {id}: {what}, and no new line in {DECISIONS} names it")).collect())
}

fn now() -> Result<Snapshot, String> {
    let rows = rows::read()?.into_iter().map(|p| p.row).collect();
    Ok(snapshot(index::read()?, rows, files::read(DECISIONS).unwrap_or_default()))
}

fn at(commit: &str) -> Result<Snapshot, String> {
    let index = files::at(commit, index::FILE)?.map_or(Ok(Index::new()), |text| index::parse(&text))?;
    let listing = files::git(&["ls-tree", "-r", "--name-only", commit, "--", FOLDER])?;
    let mut all = Vec::new();
    for path in listing.lines().filter(|p| rows::holds_rows(p)) {
        all.extend(rows::parse(path, &files::at(commit, path)?.unwrap_or_default())?);
    }
    Ok(snapshot(index, all.into_iter().map(|p| p.row).collect(), files::at(commit, DECISIONS)?.unwrap_or_default()))
}

fn snapshot(index: Index, rows: Vec<Row>, decisions: String) -> Snapshot {
    Snapshot { index, rows: rows.into_iter().map(|r| ((r.id.clone(), r.quantity.clone()), r)).collect(), decisions }
}

/// Id and what happened to it.
fn steps_back(before: &Snapshot, now: &Snapshot) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (id, old) in &before.index {
        match now.index.get(id) {
            None => found.push((id.clone(), "it was removed".into())),
            Some(new) if !old.limit.is_empty() && old.limit != new.limit && !tightened(&old.limit, &new.limit) => {
                found.push((id.clone(), format!("its limit went from \"{}\" to \"{}\"", old.limit, new.limit)));
            }
            Some(_) => {}
        }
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

/// Whether two limits read the same but for numbers that got smaller. Any other change of words needs a person.
fn tightened(old: &str, new: &str) -> bool {
    let shape = |text: &str| text.replace(|c: char| c.is_ascii_digit() || c == '.' || c == ',', "");
    let floor = ["least", "above", "more", "over", "≥", ">"].iter().any(|w| old.to_lowercase().contains(w));
    let (before, after) = (numbers::all(old), numbers::all(new));
    !floor && shape(old) == shape(new) && before.len() == after.len() && before.iter().zip(&after).all(|(b, a)| (0.0..=*b).contains(a))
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
            ("5% on speed, 10 m", "5% on speed, 9 m", true),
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
