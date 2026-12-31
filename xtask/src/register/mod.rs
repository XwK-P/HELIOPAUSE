//! Keeps `conformance/register` in line with the documents and with what it said before.

mod follow;
pub mod history;
pub mod index;
mod mentions;
mod pairs;
pub mod rows;
pub mod simulation;
mod steps;

use std::fs;

use crate::documents;

pub const FOLDER: &str = "conformance/register";
const HINT: &str = "Run: cargo xtask register --write";

/// Brings the two generated files in line with the documents.
pub fn write() -> Result<(), String> {
    let documents = documents::read()?;
    let problems = documents.problems();
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    let generated = simulation::generate(&documents, &simulation::read()?);
    simulation::tell(&generated);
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
    let mut found = documents.problems();
    found.extend(index::compare(&defined, &index));
    let generated = simulation::read()?;
    simulation::tell(&simulation::generate(&documents, &generated));
    found.extend(simulation::compare(&documents, &generated));
    let all = rows::read()?;
    found.extend(rows::problems(&all, &index, &defined));
    found.extend(mentions::problems(&defined)?);
    found.extend(history::problems(defined)?);
    Ok(found)
}
