//! The rows of the register, from every file in it.

use std::collections::{BTreeMap, HashMap};

use conformance_register::Row;

use super::index::{self, Index};
use super::{FOLDER, HINT, simulation};
use crate::documents::Defined;
use crate::{files, numbers};

pub struct Placed {
    pub file: String,
    pub row: Row,
}

impl Placed {
    pub fn name(&self) -> String {
        format!("{}: {}, \"{}\"", self.file, self.row.id, self.row.quantity)
    }
}

/// Whether a file of the register holds rows.
pub fn holds_rows(path: &str) -> bool {
    path != index::FILE && files::extension(path) == "toml" && !path.ends_with("/Cargo.toml")
}

pub fn parse(file: &str, text: &str) -> Result<Vec<Placed>, String> {
    let rows = conformance_register::rows(text).map_err(|e| format!("{file}: {e}"))?;
    Ok(rows.into_iter().map(|row| Placed { file: file.to_owned(), row }).collect())
}

pub fn read() -> Result<Vec<Placed>, String> {
    let mut all = Vec::new();
    for path in files::below(FOLDER).map_err(|e| format!("{FOLDER}: {e}"))?.iter().filter(|p| holds_rows(p)) {
        all.extend(parse(path, &files::read(path)?)?);
    }
    Ok(all)
}

pub fn problems(all: &[Placed], index: &Index, defined: &BTreeMap<String, Defined>) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen: HashMap<(&str, &str), &str> = HashMap::new();
    for placed in all {
        let (row, name) = (&placed.row, placed.name());
        found.extend(row.problems().into_iter().map(|p| format!("{name} {p}")));
        if !index.contains_key(&row.id) {
            found.push(format!("{name}: no document defines this id"));
        }
        if let Some(other) = seen.insert((&row.id, &row.quantity), &placed.file) {
            found.push(format!("{name}: also in {other}"));
        }
        if row.note.as_ref().is_none_or(|n| n.trim().is_empty())
            && let Some(d) = defined.get(&row.id)
        {
            found.extend(missing(row, d).iter().map(|(n, place)| {
                let advice = match placed.file == simulation::FILE {
                    true if n.starts_with("the error") => "If the document has a new one, write that in `error` here, which may be edited",
                    true => HINT,
                    false => "Correct it, or add a note that says where it comes from",
                };
                format!("{name}: {n} doesn't stand in the {place} of {} in {}. {advice}", row.id, d.place)
            }));
        }
    }
    found
}

/// Those of a row's numbers that its document doesn't name, and where they should stand.
fn missing(row: &Row, d: &Defined) -> Vec<(String, String)> {
    let (tolerance, called) = if d.limit.is_empty() { (&d.promised, "words".into()) } else { (&d.limit, format!("tolerance \"{}\"", d.limit)) };
    let anywhere = [(row.expected, &d.promised), (row.at_least, &d.promised), (row.at_most, &d.promised)];
    let near = |n: f64, there: f64| (n - there).abs() <= 1e-9 * n.abs();
    let mut found = Vec::new();
    for (n, words) in anywhere.into_iter().filter_map(|(n, words)| Some((n?, words))) {
        if !numbers::all(words).iter().any(|there| near(n, *there)) {
            found.push((n.to_string(), "words".into()));
        }
    }
    let in_percent = row.unit.starts_with('%') || row.unit.starts_with("percent");
    for (n, percent) in [(row.within, false), (row.within_factor, false), (row.within_percent, true)] {
        let Some(n) = n else { continue };
        let fits = |is: bool| is == percent || is && in_percent && row.within.is_some();
        if !numbers::marked(tolerance).iter().any(|(there, is)| near(n, *there) && fits(*is)) {
            found.push((format!("{n}{}", if percent { "%" } else { "" }), called.clone()));
        }
    }
    // The error of a miss stands in a column that says how it went, with a sign or without, and is measured as the tolerance.
    if let Some(n) = row.error {
        let percent = row.within_percent.is_some();
        if !numbers::marked(&d.all).iter().any(|(there, is)| near(n, there.abs()) && (*is || !percent)) {
            found.push((format!("the error {n}{}", if percent { "%" } else { "" }), "words".into()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tolerance_stands_in_its_own_column_and_with_its_percent_sign() {
        let row = |keys: &str| {
            let text = format!("[[check]]\nid='ABC-V1'\nquantity='q'\nsource='s'\nvenue='component test'\nstate='target'\nexpected=7\n{keys}");
            conformance_register::rows(&text).unwrap().remove(0)
        };
        let d = |limit: &str| Defined { promised: format!("7 km after 1 day | {limit}"), limit: limit.into(), ..Defined::default() };
        for (keys, limit, stands) in [
            ("within=1\nunit='m'", "1 m", true),
            ("within=1\nunit='m'", "2 m", false),
            ("within=1\nunit='m'", "", true),
            ("within=2\nunit='m'", "2%", false),
            ("within=2\nunit='%'", "2%", true),
            ("within_percent=2\nunit='m'", "2%", true),
            ("within_percent=2\nunit='m'", "two percent", true),
            ("within_percent=2\nunit='m'", "2 m", false),
            ("within_factor=2\nunit='m'", "factor 2", true),
            ("within_factor=2\nunit='%'", "2%", false),
            ("within_percent=15\nunit='m'", "15, 30%", true),
            ("within=2\nunit='percent'", "2 percent", true),
        ] {
            assert_eq!(missing(&row(keys), &d(limit)).is_empty(), stands, "{keys} {limit}");
        }
        let missed = |keys: &str, all: &str| {
            let miss = Row { state: conformance_register::State::Miss, error: Some(6.9), ..row(keys) };
            missing(&miss, &Defined { all: all.into(), ..d("5%, 5 m") }).is_empty()
        };
        assert!(missed("within_percent=5\nunit='m'", "miss: −6.9%") && missed("within=5\nunit='m'", "6.9 m short"));
        assert!(!missed("within_percent=5\nunit='m'", "6.9 m short"));
    }
}
