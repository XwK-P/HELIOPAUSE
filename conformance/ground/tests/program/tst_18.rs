//! TST-18: a clean clone and one `xtask fetch` bring every file that isn't in Git.

use std::path::{Path, PathBuf};
use std::process::Command;

use conformance_ground::program::repository;
use conformance_register::report;
use sha2::{Digest, Sha256};

/// A clone in a folder of its own, deleted with this value.
struct Clone(PathBuf);

impl Clone {
    fn new() -> Clone {
        let folder = std::env::temp_dir().join(format!("helio-clean-clone-{}", std::process::id()));
        let clone = Clone(folder);
        run(Command::new("git").args(["clone", "--quiet", "--no-hardlinks"]).arg(repository()).arg(&clone.0));
        clone
    }
}

impl Drop for Clone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(command: &mut Command) {
    let status = command.status().unwrap_or_else(|e| panic!("{command:?}: {e}"));
    if !status.success() {
        panic!("{command:?}: {status}");
    }
}

/// The lists of files to fetch, anywhere below a folder.
fn lists(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry.expect("the clone can be read").path();
        if path.is_dir() {
            found.extend(lists(&path));
        } else if path.ends_with("fetch.toml") {
            found.push(path);
        }
    }
    found
}

fn checksum(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect())
}

/// What is wrong with the files of one list.
fn wrong(list: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(list).expect("the list can be read");
    let table: toml::Table = text.parse().expect("the list is TOML");
    let files = table["file"].as_array().expect("the list holds files");
    let is_wrong = |file: &&toml::Value| {
        let name = file["name"].as_str().expect("a file has a name");
        checksum(&list.with_file_name("data").join(name)).as_deref() != file["sha256"].as_str()
    };
    files.iter().filter(is_wrong).map(ToString::to_string).collect()
}

#[test]
fn a_clean_clone_fetches_everything() {
    let clone = Clone::new();
    let xtask = std::env::var_os("XTASK").expect("cargo xtask conform says where xtask is. Run the tests with it");
    // It says itself what it couldn't get, and the files are counted below.
    let _ = Command::new(xtask).arg("--in").arg(&clone.0).arg("fetch").status().expect("xtask starts");
    let lists: Vec<PathBuf> = ["oracles", "corpus"].into_iter().flat_map(|top| lists(&clone.0.join(top))).collect();
    let wrong: Vec<String> = lists.iter().flat_map(|list| wrong(list)).collect();
    println!("{} lists, wrong: {wrong:?}", lists.len());
    report("TST-18", "files that a clean clone doesn't reproduce", if lists.is_empty() { f64::NAN } else { wrong.len() as f64 });
}
