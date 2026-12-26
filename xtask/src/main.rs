//! The project's own checks. `cargo xtask` lists them.

mod advisories;
mod comments;
mod conform;
mod deps;
mod documents;
mod fetch;
mod files;
mod guard;
mod ids;
mod libraries;
mod licenses;
mod limits;
mod lints;
mod lock;
mod numbers;
mod register;
mod size;
mod spdx;
mod syntax;
mod table;
mod tuned;
mod verify;

use std::process::ExitCode;

use sha2::{Digest, Sha256};

const HELP: &str = "\
cargo xtask verify                  every check a change must pass
cargo xtask verify --fast           the checks that take seconds
cargo xtask conform [ID ...]        run acceptance tests and judge them by the register
cargo xtask conform --settle        also set targets that pass now to passing
cargo xtask register --write        bring the register in line with the documents
cargo xtask fetch [folder]          download reference data and check it

One check alone:
  deps        who may depend on whom
  lints       every crate keeps the size limits and the other rules of the workspace
  size        no file or crate too long
  guard       no protected path beside code
  register    the register says what the documents say, and nothing got looser unseen
  limits      no limit inside an acceptance test
  tuned       no case tests a number it was used to pick
  licenses    every shipped file has an entry in the license ledger (--fingerprints prints their sha256)
  libraries   every library has a good license, an exact version and a reason
  advisories  no library has a known vulnerability (asks osv.dev)

guard --files <list> [--before <folder> --now <folder>] judges a list of changed files, one name on each line. The folders
hold Cargo.toml, Cargo.lock and xtask/Cargo.toml as they are on main and in the change, those of them that the list names.
--in <folder>, before the other words, checks that folder instead of this repository.";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    // Every check reads the whole repository, wherever it was started from.
    // Cargo says where that is each time it runs us. A path compiled in would be that of another copy if two share a build.
    let ours = std::env::var("CARGO_MANIFEST_DIR").map(|xtask| format!("{xtask}/.."));
    let (folder, words) = match (&words[..], &ours) {
        (["--in", folder, rest @ ..] | [rest @ .., "--in", folder], _) => (*folder, rest),
        (words, Ok(folder)) => (folder.as_str(), words),
        _ => {
            eprintln!("Run it as cargo xtask, or name a folder with --in");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = std::env::set_current_dir(folder) {
        eprintln!("{folder}: {e}");
        return ExitCode::from(2);
    }
    match command(words) {
        Some(true) => ExitCode::SUCCESS,
        Some(false) => ExitCode::from(1),
        None => {
            eprintln!("{HELP}");
            ExitCode::from(2)
        }
    }
}

/// Whether it passed, or None if there is no such command.
fn command(words: &[&str]) -> Option<bool> {
    let done = |result: Result<(), String>| report(&result.err().into_iter().collect::<Vec<_>>());
    Some(match words {
        ["verify"] => verify::run(false),
        ["verify", "--fast"] => verify::run(true),
        ["conform", rest @ ..] => {
            let (options, ids): (Vec<&str>, Vec<&str>) = rest.iter().partition(|w| w.starts_with('-'));
            match options[..] {
                [] => conform::run(&ids, false),
                ["--settle"] => conform::run(&ids, true),
                _ => return None,
            }
        }
        ["fetch"] => fetch::run(None),
        ["fetch", folder] => fetch::run(Some(folder)),
        ["register", "--write"] => done(register::write()),
        ["licenses", "--fingerprints"] => done(licenses::fingerprints()),
        ["advisories", "--from", service] => report(&advisories::check(service)),
        ["guard", "--files", list] => report(&guard::check_files(list, None)),
        ["guard", "--files", list, "--before", before, "--now", now] => report(&guard::check_files(list, Some((before, now)))),
        [name] => report(&single(name)?()),
        _ => return None,
    })
}

fn single(name: &str) -> Option<fn() -> Vec<String>> {
    Some(match name {
        "deps" => deps::check,
        "lints" => lints::check,
        "size" => size::check,
        "guard" => guard::check,
        "register" => register::check,
        "limits" => limits::check,
        "tuned" => tuned::check,
        "licenses" => licenses::check,
        "libraries" => libraries::check,
        "advisories" => || advisories::check(advisories::SERVICE),
        _ => return None,
    })
}

/// Prints what is wrong and says whether nothing was.
fn report(problems: &[String]) -> bool {
    for p in problems {
        eprintln!("{p}");
    }
    problems.is_empty()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of some bytes, as 64 digits.
fn fingerprint(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_fingerprint_is_what_every_other_tool_calls_sha256() {
        assert_eq!(super::fingerprint(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
