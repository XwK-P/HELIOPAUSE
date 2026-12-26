//! No file or crate too long to read at once (docs/tech/07, section 9). Clippy holds functions to their limits.

use std::fs;
use std::path::{Path, PathBuf};

const FILE: usize = 800;
const CRATE: usize = 10_000;

pub fn check() -> Vec<String> {
    let mut found = Vec::new();
    let crates = fs::read_dir("crates").into_iter().flatten().flatten().map(|d| d.path());
    for folder in crates.chain([PathBuf::from("xtask")]) {
        let files = source_files(&folder);
        let long = files.iter().filter(|(_, lines)| *lines > FILE);
        found.extend(long.map(|(path, lines)| format!("{}: {lines} lines, over {FILE}", path.display())));
        let total: usize = files.iter().map(|f| f.1).sum();
        if total > CRATE {
            found.push(format!("{}: {total} lines, over {CRATE}. Split off a {}-<part>", folder.display(), folder.display()));
        }
    }
    found
}

fn source_files(folder: &Path) -> Vec<(PathBuf, usize)> {
    let mut files = Vec::new();
    for path in fs::read_dir(folder).into_iter().flatten().flatten().map(|d| d.path()) {
        if path.is_dir() {
            files.extend(source_files(&path));
        } else if path.extension().is_some_and(|e| e == "rs" || e == "wgsl") {
            let lines = fs::read_to_string(&path).unwrap_or_default().lines().count();
            files.push((path, lines));
        }
    }
    files
}
