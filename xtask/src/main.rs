//! The project's own checks. `cargo xtask` lists them.

mod advisories;
mod candidate;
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
mod scripts;
mod size;
mod spdx;
mod store;
mod syntax;
mod table;
mod touched;
mod tuned;
mod verify;
mod workflows;

use std::process::ExitCode;

use conform::{Pace, Part};
use sha2::{Digest, Sha256};

const HELP: &str = "\
cargo xtask verify                  every check a change must pass
cargo xtask verify --fast           the checks that take seconds
cargo xtask conform [ID ...]        run acceptance tests and judge them by the register
cargo xtask conform --quick         only those that `verify` runs
cargo xtask conform --slow          only those that it leaves out, because their package says that it is slow
cargo xtask conform --slow=2/3      the second of three parts of these, for three machines side by side
cargo xtask conform --settle        also set targets that pass now to passing
cargo xtask register --write        bring the register in line with the documents
cargo xtask fetch [folder]          bring reference data, from the store or its address, and check it

One check alone:
  deps        who may depend on whom
  lints       every crate keeps the size limits and the other rules of the workspace
  size        no file or crate too long
  bare        the core builds where there is no standard library
  banned      the core uses nothing of the list in clippy.toml
  guard       no protected path beside code
  register    the register says what the documents say, and nothing got looser unseen
  limits      no limit inside an acceptance test
  tuned       no case tests a number it was used to pick
  scripts     the scripts of the design documents pass (Linux, Python 3.11 or newer). With --all also those for the night
  licenses    every shipped file has an entry in the license ledger (--fingerprints prints their sha256)
  libraries   every library has a good license, an exact version and a reason
  advisories  no library has a known vulnerability (asks osv.dev)

For the merge job, which runs them from main:
  guard <commit>                    judges a commit that was fetched, without checking it out
  candidate <commit> <message>      makes the merge of a commit with main, without checking it out, and judges it
  settle <results> ...              sets targets to passing that passed on every machine that measured them
  touched                           every commit on main that touched a protected path

HELIO_STORE names another store than ~/.cache/heliopause/fetched for what `fetch` brought once.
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
                [] => conform::run(&ids, Pace::All, false),
                ["--settle"] => conform::run(&ids, Pace::All, true),
                ["--quick"] if ids.is_empty() => conform::run(&[], Pace::Quick, false),
                [slow] if ids.is_empty() && slow.starts_with("--slow") => conform::run(&[], Pace::Slow(Part::from(slow)?), false),
                _ => return None,
            }
        }
        ["fetch"] => fetch::run(None),
        ["fetch", folder] => fetch::run(Some(folder)),
        ["register", "--write"] => done(register::write()),
        ["licenses", "--fingerprints"] => done(licenses::fingerprints()),
        ["advisories", "--from", service] => report(&advisories::check(service)),
        ["guard", commit] => report(&guard::check_commit(commit)),
        ["candidate", commit, message, agreed @ ..] if agreed.iter().all(|word| candidate::AGREED.contains(word)) => {
            report(&candidate::run(commit, message, agreed))
        }
        ["settle", results @ ..] if !results.is_empty() => report(&conform::settle(results)),
        ["touched"] => done(touched::list()),
        ["bare"] => verify::bare_core(),
        ["banned"] => verify::banned_core(),
        ["scripts", "--all"] => report(&scripts::all()),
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
        "scripts" => scripts::quick,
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
