//! What the game made of `packs/base`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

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
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A copy of the base pack in a folder of its own, for a test that changes a file. It goes when this is dropped.
pub struct Copy {
    top: PathBuf,
}

impl Copy {
    pub fn new() -> Copy {
        static COPIES: AtomicU32 = AtomicU32::new(0);
        let name = format!("helio-stand-{}-{}", std::process::id(), COPIES.fetch_add(1, Ordering::Relaxed));
        let copy = Copy { top: std::env::temp_dir().join(name) };
        copied(&folder(), &copy.folder()).unwrap_or_else(|e| panic!("the base pack can't be copied to {}: {e}", copy.top.display()));
        copy
    }

    pub fn folder(&self) -> PathBuf {
        self.top.join("base")
    }

    pub fn write(&self, path: &str, text: &str) {
        let path = self.folder().join(path);
        fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }

    /// What the game makes of it.
    pub fn load(&self) -> Result<Content, Vec<Problem>> {
        helio_content_load::load(&[&self.folder()])
    }
}

impl Default for Copy {
    fn default() -> Copy {
        Copy::new()
    }
}

impl Drop for Copy {
    fn drop(&mut self) {
        // A folder that stays behind harms nobody.
        fs::remove_dir_all(&self.top).unwrap_or_else(|e| println!("{}: {e}", self.top.display()));
    }
}

fn copied(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if from.is_dir() {
            copied(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}
