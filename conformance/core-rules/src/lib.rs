//! What the tests of the core's own rules are made with: copies of our repository in which something is planted.

use std::path::Path;

use conformance_rules_planting::{Folder, Planted};

/// What Cargo and the checks of the core read of our repository, and not its documents.
const PARTS: [&str; 8] = ["Cargo.toml", "Cargo.lock", "clippy.toml", "rust-toolchain.toml", "crates", "conformance", "xtask", "packs"];

/// The top folder of our repository, as it stands now and not as it was committed.
pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("this crate is two folders deep")
}

/// A copy of it in which nothing has been built.
///
/// # Panics
/// If the temporary folder can't be written, because then nothing here can be measured.
pub fn copy() -> Folder {
    let folder = Folder::new();
    folder.take(repository(), &PARTS).expect("our repository can be copied");
    folder
}

/// Puts these files and folders back as our repository has them. One that it doesn't have goes.
pub fn put_back(folder: &Folder, paths: &[&str]) -> Planted {
    folder.take(repository(), paths)
}

/// Adds a line below the heading of a crate's libraries.
pub fn depend(folder: &Folder, name: &str, line: &str) -> Planted {
    folder.swap(&format!("crates/{name}/Cargo.toml"), "\n[dependencies]\n", &format!("\n[dependencies]\n{line}\n"))
}
