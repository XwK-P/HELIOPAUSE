//! Works out the core version (docs/tech/07, section 4): a fingerprint of the core's source, of the locked libraries and of the
//! compiler. A test fired again from its commands gives the same bits only in the same version.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use helio_math::digest::Digest;

/// These decide nothing that the core computes.
const LEFT_OUT: [&str; 3] = ["tests", "examples", "SPEC.md"];

fn main() {
    let own = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo says where the crate is"));
    let crates = own.parent().expect("it stands among the others");
    let mut digest = Digest::default();
    for name in core_crates(crates) {
        digest.text(&name);
        take(&crates.join(&name), &mut digest);
    }
    let lock = crates.join("../Cargo.lock");
    println!("cargo::rerun-if-changed={}", lock.display());
    digest.text(&read(&lock));
    for line in compiler() {
        digest.text(&line);
    }
    println!("cargo::rustc-env=HELIO_CORE_VERSION={:016x}", digest.finish());
}

/// Every crate of ours that this one is built from, itself included.
fn core_crates(crates: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::from(["helio-core".to_owned()]);
    let mut left = vec!["helio-core".to_owned()];
    while let Some(name) = left.pop() {
        let manifest = read(&crates.join(name).join("Cargo.toml"));
        let needs = manifest.split("\n[").find_map(|table| table.strip_prefix("dependencies]")).unwrap_or_default();
        for need in needs.lines().filter_map(|line| line.split(['.', ' ', '=']).next()) {
            if crates.join(need).join("Cargo.toml").exists() && !need.is_empty() && found.insert(need.to_owned()) {
                left.push(need.to_owned());
            }
        }
    }
    found
}

/// All files of a crate, by their names.
fn take(place: &Path, digest: &mut Digest) {
    println!("cargo::rerun-if-changed={}", place.display());
    let mut entries: Vec<PathBuf> = fs::read_dir(place).expect("it is there").map(|entry| entry.expect("it can be read").path()).collect();
    entries.sort();
    for entry in entries {
        let name = entry.file_name().unwrap_or_default().to_string_lossy().into_owned();
        if LEFT_OUT.contains(&name.as_str()) {
            continue;
        }
        digest.text(&name);
        if entry.is_dir() {
            take(&entry, digest);
        } else {
            let bytes = fs::read(&entry).expect("it can be read");
            digest.word(bytes.len() as u64);
            for part in bytes.chunks(8) {
                digest.word(part.iter().fold(0, |sum, byte| sum << 8 | u64::from(*byte)));
            }
        }
    }
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Which compiler it is, without the machine that it runs on.
fn compiler() -> Vec<String> {
    let rustc = std::env::var_os("RUSTC").expect("Cargo names the compiler");
    let said = Command::new(rustc).arg("-vV").output().expect("the compiler answers").stdout;
    let said = String::from_utf8(said).expect("it writes text");
    said.lines().filter(|line| line.starts_with("release:") || line.starts_with("commit-hash:")).map(str::to_owned).collect()
}
