//! The files of the repository we stand in, and what git knows about them.

use std::path::Path;
use std::process::Command;
use std::{fs, io};

/// Every file below a folder, as sorted paths with `/`. A folder that isn't there has none.
pub fn below(top: &str) -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    if Path::new(top).is_dir() {
        walk(top.trim_end_matches('/'), &mut found)?;
    }
    found.sort();
    Ok(found)
}

fn walk(folder: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { return Err(io::Error::other(format!("{folder} holds a file whose name is not UTF-8"))) };
        let path = if folder == "." { name.to_owned() } else { format!("{folder}/{name}") };
        // What builds leave behind, and what the Mac's file window does.
        if matches!(path.as_str(), ".git" | "target" | "out") || name == ".DS_Store" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            walk(&path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

pub fn extension(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or("", |(_, e)| e)
}

pub fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

pub fn git(words: &[&str]) -> Result<String, String> {
    let out = Command::new("git").args(words).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", words.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    String::from_utf8(out.stdout).map_err(|_| format!("git {}: the answer is not UTF-8", words.join(" ")))
}

/// The commit of `main` that the present state grew from.
pub fn base() -> Result<String, String> {
    let main = ["origin/main", "main"].into_iter().find(|b| git(&["rev-parse", "--verify", "--quiet", &format!("{b}^{{commit}}")]).is_ok());
    let main = main.ok_or("git: there is no branch main to compare with. Fetch it first")?;
    Ok(git(&["merge-base", main, "HEAD"])?.trim().to_owned())
}

/// A file as it was at a commit, or None if it wasn't there.
pub fn at(commit: &str, path: &str) -> Result<Option<String>, String> {
    if git(&["ls-tree", "--name-only", commit, "--", path])?.trim().is_empty() {
        return Ok(None);
    }
    git(&["show", &format!("{commit}:{path}")]).map(Some)
}
