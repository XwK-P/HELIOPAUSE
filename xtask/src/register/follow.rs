//! Rows written by hand follow the words of their check.

use std::collections::BTreeSet;

use conformance_register::Row;

use super::history::Snapshot;
use super::pairs::cancel;
use super::rows::Placed;
use super::simulation;
use super::steps::{alone, sizes};
use crate::documents::Defined;

/// A number and its unit, if one is given with it.
type Amount = (f64, String);

/// Names the rows that stayed as they were although the words they come from hold another number now. Generated rows follow
/// by themselves. Where only a person can tell which row a number belongs to, it prints a note.
pub fn left_behind(before: &Snapshot, now: &Snapshot) -> Vec<String> {
    let mut found = Vec::new();
    for (id, is) in &now.defined {
        let Some(was) = before.defined.get(id) else { continue };
        let (lost, gained) = moved(in_words(was), in_words(is));
        if lost.is_empty() && gained.is_empty() {
            continue;
        }
        let kept: Vec<(&Placed, &Placed)> =
            now.rows.iter().filter(|((of, _), p)| of == id && p.file != simulation::FILE).filter_map(|(key, p)| Some((before.rows.get(key)?, p))).collect();
        let check = Check { id, place: &is.place, before, now, kept };
        let mut named = BTreeSet::new();
        check.tell_of_more(&lost);
        let problems = check.noted().into_iter().chain(check.short_of(&lost, &gained)).chain(check.untaken(was, is));
        for (rows, why) in problems {
            let new: Vec<&&Placed> = rows.iter().filter(|p| named.insert(p.name())).collect();
            if let [first, ..] = &new[..] {
                let quantities: Vec<String> = new.iter().map(|p| format!("\"{}\"", p.row.quantity)).collect();
                found.push(format!("{}: {id}, {}: {why}", first.file, quantities.join(", ")));
            }
        }
        for (_, row) in check.kept.iter().filter(|(old, new)| same(&old.row, &new.row) && !named.contains(&new.name())) {
            println!("note  {} stays as it was, and a number changed in the words of {id} in {}. Is it another one?", row.name(), is.place);
        }
    }
    found
}

struct Check<'a> {
    id: &'a str,
    place: &'a str,
    before: &'a Snapshot,
    now: &'a Snapshot,
    /// Rows written by hand, before and now.
    kept: Vec<(&'a Placed, &'a Placed)>,
}

type Stale<'a> = (Vec<&'a Placed>, String);

impl<'a> Check<'a> {
    /// Nobody but a person can say whether a note still fits.
    fn noted(&self) -> Vec<Stale<'a>> {
        let stale = self.kept.iter().filter(|(old, new)| new.row.note.is_some() && same(&old.row, &new.row));
        let why = format!(
            "a number changed in the words of {} in {}, and this row has a note. Correct the row, or say in its note how it follows from the new words",
            self.id, self.place
        );
        stale.map(|(_, new)| (vec![*new], why.clone())).collect()
    }

    /// The words lost a number more often than the rows did.
    fn short_of(&self, lost: &[Amount], gained: &[Amount]) -> Vec<Stale<'a>> {
        let held = |all: &Snapshot| all.rows.values().filter(|p| p.row.id == self.id).flat_map(|p| in_row(&p.row)).collect::<Vec<_>>();
        let (let_go, _) = moved(held(self.before), held(self.now));
        let holds = |row: &Row, n: f64| in_row(row).iter().filter(|(m, _)| *m == n).count();
        let mut found = Vec::new();
        for (n, unit) in lost.iter().map(|(n, unit)| (*n, unit)) {
            let times = |all: &[Amount]| all.iter().filter(|(m, _)| *m == n).count();
            // Who writes a new note has looked.
            let answered = self.kept.iter().filter(|(old, new)| old.row.note != new.row.note && holds(&new.row, n) > 0).count();
            let short = times(lost).saturating_sub(times(&let_go) + answered);
            let still: Vec<&Placed> =
                self.kept.iter().filter(|(old, new)| new.row.note.is_none() && holds(&old.row, n) > 0 && holds(&new.row, n) > 0).map(|(_, new)| *new).collect();
            if short > 0 && !still.is_empty() {
                let which = if still.len() > short { format!("{short} of these rows has") } else { "this has".into() };
                let what = match gained.iter().find(|(m, other)| *m == n && !unit.is_empty() && other != unit) {
                    Some((_, other)) => format!("{n} {unit} became {n} {other} in the words of {} in {}", self.id, self.place),
                    None => format!("{n} stands less often in the words of {} in {} than before", self.id, self.place),
                };
                found.push((still, format!("{what}, so {which} to follow. Correct it, or say in its note which number of the words it means")));
            }
        }
        found
    }

    /// Says when more rows let go of a number than the words did: one of them followed a change that wasn't its own.
    fn tell_of_more(&self, lost: &[Amount]) {
        let times = |row: &Row, n: f64| in_row(row).iter().filter(|(m, _)| *m == n).count();
        let mut numbers: Vec<f64> = lost.iter().map(|(n, _)| *n).collect();
        numbers.dedup();
        for n in numbers {
            let in_words = lost.iter().filter(|(m, _)| *m == n).count();
            let let_go: Vec<&str> =
                self.kept.iter().filter(|(old, new)| times(&old.row, n) > times(&new.row, n)).map(|(_, new)| new.row.quantity.as_str()).collect();
            if let_go.len() > in_words {
                println!(
                    "note  {}: {n} went from {} rows ({}), and in {} only {in_words} of its numbers did. Compare each row with its own words",
                    self.id,
                    let_go.len(),
                    let_go.join(", "),
                    self.place
                );
            }
        }
    }

    /// A tolerance changed to a number that no row has.
    fn untaken(&self, was: &Defined, is: &Defined) -> Vec<Stale<'a>> {
        let limits = |d: &Defined| d.parts.iter().map(|p| p.limit.clone()).collect::<Vec<_>>();
        let (mut old, mut new) = (limits(was), limits(is));
        cancel(&mut old, &mut new, |a, b| a == b);
        let held: Vec<f64> = self.now.rows.values().filter(|p| p.row.id == self.id).flat_map(|p| p.row.limit_numbers()).collect();
        let Some(n) = new.iter().filter(|_| !old.is_empty()).flat_map(|l| sizes(l)).find(|n| !held.contains(n)) else { return Vec::new() };
        let tolerates = |row: &Row| row.within.or(row.within_percent).or(row.within_factor).is_some();
        let still: Vec<&Placed> =
            self.kept.iter().filter(|(old, new)| new.row.note.is_none() && same(&old.row, &new.row) && tolerates(&new.row)).map(|(_, new)| *new).collect();
        vec![(
            still,
            format!(
                "the tolerance of {} in {} holds {n} now, which no row has. Correct the row it is about, or say in the note of this one which number of the words it means",
                self.id, self.place
            ),
        )]
    }
}

/// What the words of a check hold.
fn in_words(d: &Defined) -> Vec<Amount> {
    let bare = |text: &str| sizes(text).into_iter().map(|n| (n, String::new())).collect::<Vec<_>>();
    // Of `5%, rounded` the unit is `%`.
    let unit = |unit: &str| unit.split([',', ' ']).next().unwrap_or_default().to_owned();
    let limit = |text: &str| alone(text).map_or_else(|| bare(text), |(n, words)| vec![(n, unit(&words))]);
    d.parts.iter().flat_map(|p| bare(&p.rest).into_iter().chain(limit(&p.limit))).collect()
}

fn in_row(row: &Row) -> Vec<Amount> {
    let with = |n: Option<f64>, unit: &str| n.map(|n| (n, unit.to_owned()));
    let amounts = [
        with(row.expected, &row.unit),
        with(row.at_least, &row.unit),
        with(row.at_most, &row.unit),
        with(row.within, &row.unit),
        with(row.within_percent, "%"),
        with(row.within_factor, "factor"),
    ];
    amounts.into_iter().flatten().collect()
}

/// Which amounts are gone and which are new. One that only got its unit is neither.
fn moved(mut before: Vec<Amount>, mut now: Vec<Amount>) -> (Vec<Amount>, Vec<Amount>) {
    cancel(&mut before, &mut now, |a, b| a == b);
    cancel(&mut before, &mut now, |a, b| a.0 == b.0 && (a.1.is_empty() || b.1.is_empty()));
    (before, now)
}

fn same(old: &Row, new: &Row) -> bool {
    in_row(old) == in_row(new) && old.note == new.note
}

#[cfg(test)]
mod tests {
    use super::super::steps::tests::then;
    use super::*;

    #[test]
    fn a_row_doesnt_stay_behind_its_words() {
        let noted = "expected=0\nwithin=0\nnote='never'";
        let ten = "expected=7\nwithin_percent=10";
        let twenty = "expected=7\nwithin_percent=20";
        for (old, new, count) in [
            (then("2 m after 2 days", "", &["at_most=2"]), then("1 m after 2 days", "", &["at_most=2"]), 1),
            (then("2 m after 2 days", "", &["at_most=2"]), then("1 m after 2 days", "", &["at_most=2\nnote='The days'"]), 0),
            (then("2 m after 2 days", "", &["at_most=2"]), then("1 m after 2 days", "", &["at_most=1"]), 0),
            (then("5 m\n5 m", "", &["at_most=5", "at_least=5"]), then("5 m\n4 m", "", &["at_most=5", "at_least=4"]), 0),
            (then("5 m\n5 m", "", &["at_most=5", "at_least=5"]), then("4 m\n4 m", "", &["at_most=5", "at_least=4"]), 1),
            (then("60 m within 5 at 60 Hz", "", &["expected=60\nwithin=5"]), then("40 m within 3 at 60 Hz", "", &["expected=60\nwithin=3"]), 1),
            (then("Never", "2%", &[noted]), then("Never", "1%", &[noted]), 1),
            (then("Never", "2%", &[noted]), then("Never", "1%", &["expected=0\nwithin=0\nnote='never, also at 1%'"]), 0),
            (then("Never", "2%", &[noted]), then("Not once", "2%", &[noted]), 0),
            (then("7 m", "1 m", &["expected=7\nwithin=1"]), then("7 m", "1 mm", &["expected=7\nwithin=1"]), 1),
            (then("7 m", "1", &["expected=7\nwithin=1"]), then("7 m", "1 m", &["expected=7\nwithin=1"]), 0),
            (then("7 m", "10%, 20%", &[ten]), then("7 m", "5%, 10%", &[ten]), 1),
            (then("7 m\n7 m", "10%", &[ten, ten]), then("7 m\n7 m", "20%", &[ten, twenty]), 1),
            (then("7 m\n7 m", "10%", &[ten, ten]), then("7 m\n7 m", "20%", &[twenty, twenty]), 0),
        ] {
            assert_eq!(left_behind(&old, &new).len(), count);
        }
    }
}
