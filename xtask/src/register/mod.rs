//! Keeps `conformance/register` in line with the documents and with what it said before.

mod history;
pub mod index;
mod mentions;
pub mod rows;
mod simulation;

use std::fs;

use crate::documents;

pub const FOLDER: &str = "conformance/register";
const HINT: &str = "Run: cargo xtask register --write";

/// Brings the two generated files in line with the documents.
pub fn write() -> Result<(), String> {
    let documents = documents::read()?;
    if !documents.problems.is_empty() {
        return Err(documents.problems.join("\n"));
    }
    let generated = simulation::generate(&documents, &simulation::read()?);
    for row in &generated.unread {
        eprintln!("not a row yet: {row}");
    }
    let save = |path: &str, text: String| fs::write(path, text).map_err(|e| format!("{path}: {e}"));
    save(index::FILE, index::text(&documents.defined()))?;
    save(simulation::FILE, simulation::text(&generated.rows))
}

pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let documents = documents::read()?;
    let defined = documents.defined();
    let index = index::read()?;
    let mut found = documents.problems.clone();
    found.extend(index::compare(&defined, &index));
    found.extend(simulation::compare(&documents, &simulation::read()?));
    let all = rows::read()?;
    found.extend(rows::problems(&all, &index, &defined));
    found.extend(mentions::problems(&index)?);
    found.extend(history::problems()?);
    Ok(found)
}
