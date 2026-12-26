//! Ids that somebody names and nobody defines.

use std::collections::{BTreeMap, BTreeSet};

use crate::documents::Defined;
use crate::{files, ids};

const PLACES: [&str; 5] = ["docs", "crates", "conformance", "packs", "xtask"];
/// It names checks that are gone.
const HISTORY: &str = "docs/decisions/checks.md";

pub fn problems(defined: &BTreeMap<String, Defined>) -> Result<Vec<String>, String> {
    let areas: BTreeSet<&str> = defined.keys().map(|id| ids::area(id)).collect();
    // An id of a subject that has no document yet can't be judged.
    let unknown = |id: &str| areas.contains(ids::area(id)) && !defined.keys().any(|known| ids::means(id, known));
    let mut found = Vec::new();
    for path in PLACES.iter().map(|top| files::below(top)).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?.concat() {
        let kind = files::extension(&path);
        // The design scripts beside the documents number their own steps.
        let script = path.starts_with("docs/") && kind == "py";
        if path == HISTORY || script || !matches!(kind, "md" | "rs" | "wgsl" | "toml" | "py") {
            continue;
        }
        let text = files::read(&path)?;
        let named: BTreeSet<&str> = ids::all(&text).into_iter().filter(|id| unknown(id)).collect();
        found.extend(named.iter().map(|id| format!("{path}: names {id}, which no document defines")));
    }
    Ok(found)
}
