//! No file or crate too long to read at once (docs/tech/07, section 9). Clippy holds functions to their limits.

use std::path::{Path, PathBuf};
use std::{fs, io};

const FILE: usize = 800;
const CRATE: usize = 10_000;

pub fn check() -> Vec<String> {
    measure().unwrap_or_else(|e| vec![format!("the size check could not read the code: {e}")])
}

fn measure() -> io::Result<Vec<String>> {
    let mut folders = vec![PathBuf::from("xtask")];
    for top in ["crates", "conformance"] {
        for entry in fs::read_dir(top).map_err(|e| io::Error::other(format!("{top}: {e}")))? {
            folders.extend(Some(entry?.path()).filter(|path| path.is_dir()));
        }
    }
    let mut found = Vec::new();
    for folder in folders {
        let files = source_files(&folder)?;
        let long = files.iter().filter(|(_, lines)| *lines > FILE);
        found.extend(long.map(|(path, lines)| format!("{}: {lines} lines, over {FILE}", path.display())));
        let total: usize = files.iter().map(|f| f.1).sum();
        if total > CRATE {
            found.push(format!("{}: {total} lines, over {CRATE}. Split off a {}-<part>", folder.display(), folder.display()));
        }
    }
    Ok(found)
}

fn source_files(folder: &Path) -> io::Result<Vec<(PathBuf, usize)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(source_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs" || e == "wgsl") {
            let lines = fs::read_to_string(&path)?.lines().count();
            files.push((path, lines));
        }
    }
    Ok(files)
}
