//! Ids that somebody names and nobody defines.

use std::collections::BTreeSet;

use super::index::Index;
use crate::{comments, files, ids};

const PLACES: [&str; 5] = ["docs", "crates", "conformance", "packs", "xtask"];

pub fn problems(index: &Index) -> Result<Vec<String>, String> {
    let areas: BTreeSet<&str> = index.keys().map(|id| ids::area(id)).collect();
    // An id of a subject that has no document yet can't be judged.
    let unknown = |id: &str| areas.contains(ids::area(id)) && !index.keys().any(|known| ids::means(id, known));
    let mut found = Vec::new();
    for path in PLACES.iter().map(|top| files::below(top)).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?.concat() {
        let text = match files::extension(&path) {
            "md" => files::read(&path)?,
            "rs" | "wgsl" | "toml" | "py" => files::read(&path)?,
            _ => continue,
        };
        // In code only comments count, because a test of these checks has to hold wrong ids.
        let parts = if matches!(files::extension(&path), "md" | "toml") { vec![(1, text)] } else { comments::blocks(&path, &text) };
        let named: BTreeSet<&str> = parts.iter().flat_map(|(_, part)| ids::all(part)).filter(|id| unknown(id)).collect();
        found.extend(named.iter().map(|id| format!("{path}: names {id}, which no document defines")));
    }
    Ok(found)
}
