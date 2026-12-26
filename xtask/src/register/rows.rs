//! The rows of the register, from every file in it.

use std::collections::{BTreeMap, HashMap};

use conformance_register::Row;

use super::FOLDER;
use super::index::{self, Index};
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
            let mut missing = missing(&row.limit_numbers(), &d.words);
            // The error of a miss stands in a column that says how it went.
            missing.extend(self::missing(row.error.as_slice(), &d.all));
            found.extend(missing.iter().map(|n| {
                format!("{name}: {n} doesn't stand in the words of {} in {}. Correct it, or add a note that says where it comes from", row.id, d.place)
            }));
        }
    }
    found
}

/// Those of a row's numbers that its document doesn't name.
fn missing(numbers: &[f64], words: &str) -> Vec<f64> {
    let there = numbers::all(words);
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs();
    numbers.iter().copied().filter(|n| !there.iter().any(|t| same(*n, *t))).collect()
}
