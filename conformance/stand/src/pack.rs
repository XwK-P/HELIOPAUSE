//! What the game made of `packs/base`.

use std::path::PathBuf;
use std::sync::OnceLock;

use helio_content::{Content, Problem};

use crate::doc::repository;

pub fn folder() -> PathBuf {
    repository().join("packs/base")
}

/// The base pack as the game reads it. A test that needs it stops if it can't be read.
pub fn base() -> &'static Content {
    static READ: OnceLock<Content> = OnceLock::new();
    READ.get_or_init(|| helio_content_load::load(&[&folder()]).unwrap_or_else(|problems| panic!("packs/base can't be read:\n{}", listed(&problems))))
}

pub fn listed(problems: &[Problem]) -> String {
    problems.iter().map(|p| format!("{}:{}: {}: {}\n", p.file, p.line, p.field, p.why)).collect()
}

/// The text of a file of the pack.
pub fn file(path: &str) -> String {
    let path = folder().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
