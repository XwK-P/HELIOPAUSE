//! The repository that the cases of TST-01 start from.

use conformance_rules::{Folder, Planted};

pub const CODE: &str = "crates/pump/src/lib.rs";
pub const ROWS: &str = "conformance/register/lab/checks.toml";
pub const TERMS: &str = "xtask/src/licenses/terms.rs";
pub const GUARD: &str = "xtask/src/guard.rs";
pub const TOOLS: &str = "xtask/Cargo.toml";
pub const ROOT: &str = "Cargo.toml";
pub const PAGE: &str = "docs/tech/07-tests.md";
pub const LOCK: &str = "Cargo.lock";
pub const WORKFLOW: &str = ".github/workflows/check.yml";

/// One file under each protected path. The last ones are protected in any folder.
pub const PROTECTED: [&str; 19] = [
    ROWS,
    "conformance/lab/tests/lab.rs",
    "oracles/planets.toml",
    "packs/base/scenarios/swing.toml",
    "baselines/swing.toml",
    "goldens/earth.txt",
    WORKFLOW,
    TERMS,
    GUARD,
    "xtask/README.md",
    ".cargo/config.toml",
    ".config/nextest.toml",
    "clippy.toml",
    "crates/pump/.cargo/config.toml",
    "rust-toolchain.toml",
    "crates/pump/rust-toolchain.toml",
    "rust-toolchain",
    ".gitattributes",
    "crates/pump/.gitattributes",
];

/// Files that may not go with a protected one, though some of their names look as if they could.
pub const OTHERS: [&str; 11] = [
    CODE,
    "crates/pump/Cargo.toml",
    "crates/pump/docs/notes.md",
    "crates/pump/Cargo.lock",
    "packs/base/families/valve.toml",
    "docs-old/notes.md",
    "documents.md",
    "Cargo.toml",
    "rustfmt.toml",
    "README.md",
    ".gitignore",
];

/// Only its tables of libraries are open, but not the line of the register. The rest is as protected as the program it builds.
pub const TOOLS_TEXT: &str = r#"[package]
name = "xtask"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "xtask"
path = "src/main.rs"

[dependencies]
conformance-register.workspace = true
fig = "=0.3.0"

[dev-dependencies]
lime = "=0.3.0"

[build-dependencies]
kiwi = "=0.3.0"

[target.'cfg(windows)'.dependencies]
plum = "=0.3.0"

[target.'cfg(windows)'.dev-dependencies]
date = "=0.3.0"

[target.'cfg(windows)'.build-dependencies]
nut = "=0.3.0"
"#;

/// Its members, what it leaves out, and the line of the register decide what the guard is built from. The rest is open.
pub const ROOT_TEXT: &str = r#"[workspace]
members = ["crates/*", "conformance/*", "xtask"]
exclude = ["crates/old"]

[workspace.dependencies]
fig = "=0.3.0"
conformance-register = { path = "conformance/register" }
pump = { path = "crates/pump" }

[profile.dev]
opt-level = 1
"#;

/// Without an open door, or the guard would refuse every copy.
pub const WORKFLOW_TEXT: &str = "\
name: Check
cache-mode: none
permissions: {}
on:
  workflow_dispatch:
jobs:
  check:
    runs-on: ubuntu-24.04
    steps:
      - run: cargo xtask verify
";

pub const LOCK_TEXT: &str = r#"version = 4

[[package]]
name = "conformance-register"
version = "0.1.0"

[[package]]
name = "fig"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5555555555555555555555555555555555555555555555555555555555555555"

[[package]]
name = "pear"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1111111111111111111111111111111111111111111111111111111111111111"
dependencies = [
 "seed 1.0.0",
]

[[package]]
name = "pump"
version = "0.1.0"
dependencies = [
 "fig",
 "pear",
 "seed 2.0.0",
]

[[package]]
name = "seed"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2222222222222222222222222222222222222222222222222222222222222222"

[[package]]
name = "seed"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3333333333333333333333333333333333333333333333333333333333333333"

[[package]]
name = "xtask"
version = "0.1.0"
dependencies = [
 "conformance-register",
]
"#;

pub fn repository() -> Result<Folder, String> {
    let folder = Folder::new();
    for path in PROTECTED.iter().chain(&OTHERS).chain(&[PAGE]) {
        folder.write(path, &text_of(path))?;
    }
    folder.write(".gitignore", "/target\n*.tmp\n")?;
    folder.write(LOCK, LOCK_TEXT)?;
    folder.write(TOOLS, TOOLS_TEXT)?;
    folder.write(ROOT, ROOT_TEXT)?;
    folder.write(WORKFLOW, WORKFLOW_TEXT)?;
    folder.becomes_main()?;
    // Whoever makes a commit there needs a name.
    folder.git(&["config", "user.name", "Merge job"])?;
    folder.git(&["config", "user.email", "noreply@github.com"])?;
    Ok(folder)
}

/// Several lines that no other file has, so that Git can recognize a file that moved.
pub fn text_of(path: &str) -> String {
    (1..=8).map(|line| format!("# {path}, line {line}\n")).collect()
}

/// Changes a line in the middle, so that Git can merge it with `edit`.
pub fn mend(folder: &Folder, path: &str) -> Planted {
    folder.swap(path, ", line 2\n", ", line 2, mended\n")
}

pub fn edit(folder: &Folder, path: &str) -> Planted {
    folder.add(path, "# one more line\n")
}
