//! Every check a change must pass, in order of cost. It goes on after a failure, so one run finds them all.

use std::process::Command;
use std::time::Instant;

use crate::{advisories, conform, deps, fetch, guard, libraries, licenses, limits, lints, register, report, scripts, size, tuned};

const BARE: &str = "x86_64-unknown-none";
const WEB: &str = "wasm32-unknown-unknown";
/// The browser version. Clippy looks at our crates below it too, in the form they have there.
const BROWSER: &str = "helio-web";

pub fn run(fast: bool) -> bool {
    let mut results = vec![
        step("written in one style", || cargo(&["fmt", "--all", "--check"])),
        step("depends only on what it may", || report(&deps::check())),
        step("every crate under the same rules", || report(&lints::check())),
        step("small enough to read", || report(&size::check())),
        step("nothing protected changed beside code", || report(&guard::check())),
        step("register agrees with the documents", || report(&register::check())),
        step("no limit inside a test", || report(&limits::check())),
        step("no case tests what it tuned", || report(&tuned::check())),
        step("every shipped file has a license", || report(&licenses::check())),
        step("every library has a license and a reason", || report(&libraries::check())),
        step("reference data has checksums", || report(&fetch::check())),
        step("core builds without a standard library", bare_core),
        step("core uses nothing that is banned", banned_core),
    ];
    // These read texts, which are the same on every system, and not every machine has Python.
    if cfg!(target_os = "linux") {
        results.push(step("the plan of our work fits together", || show("python3", &["-B", "docs/production/checks/plan.py"])));
        results.push(step("the design documents agree with each other", || report(&scripts::quick())));
    }
    if !fast {
        results.push(step("no known vulnerability", || report(&advisories::check(advisories::SERVICE))));
        results.push(step("no warnings", || cargo(&["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"])));
        let words = ["clippy", "--package", BROWSER, "--lib", "--target", WEB, "--locked", "--", "-D", "warnings"];
        match deps::read() {
            Ok(crates) if !crates.iter().any(|c| c.name == BROWSER) => {}
            Ok(_) => results.push(step("no warnings in the browser version", || cargo(&words))),
            Err(e) => results.push(step("no warnings in the browser version", || report(&[e]))),
        }
    }
    results.push(step("tests", unit_tests));
    if !fast {
        results.push(step("acceptance tests", || conform::run(&[], conform::Pace::Quick, false)));
    }
    let failed = results.iter().filter(|passed| !**passed).count();
    println!("{}", if failed == 0 { "verify: all passed".into() } else { format!("verify: {failed} of {} failed", results.len()) });
    failed == 0
}

fn step(name: &str, check: impl FnOnce() -> bool) -> bool {
    let start = Instant::now();
    let passed = check();
    println!("{}  {name}, {:.1} s", if passed { "pass" } else { "FAIL" }, start.elapsed().as_secs_f32());
    passed
}

fn cargo(words: &[&str]) -> bool {
    show("cargo", words)
}

/// Runs a program and shows what it said only if it failed.
fn show(program: &str, words: &[&str]) -> bool {
    let out = match Command::new(program).args(words).output() {
        Ok(out) => out,
        Err(e) => return report(&[format!("{program}: {e}")]),
    };
    if !out.status.success() {
        eprint!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }
    out.status.success()
}

/// Our own tests. The packages of tests that report are left to `conform`.
fn unit_tests() -> bool {
    let reporting = match conform::packages() {
        Ok(reporting) => reporting,
        Err(e) => return report(&[e]),
    };
    let mut words = vec!["test", "--workspace", "--locked", "--quiet"];
    words.extend(reporting.iter().flat_map(|name| ["--exclude", name]));
    cargo(&words)
}

pub fn bare_core() -> bool {
    let crates = match deps::read() {
        Ok(crates) => crates,
        Err(e) => return report(&[e]),
    };
    let mut words = vec!["check", "--quiet", "--locked", "--target", BARE];
    words.extend(deps::without_std(&crates).flat_map(|name| ["--package", name]));
    cargo(&words)
}

/// clippy.toml has the list (docs/tech/02, section 14). `-F` can't be taken back by a line in the code. A crate's own tests may use
/// what they like.
pub fn banned_core() -> bool {
    let crates = match deps::read() {
        Ok(crates) => crates,
        Err(e) => return report(&[e]),
    };
    let mut words = vec!["clippy", "--quiet", "--locked", "--lib"];
    words.extend(deps::core(&crates).flat_map(|name| ["--package", name]));
    words.extend(["--", "-F", "clippy::disallowed_methods", "-F", "clippy::disallowed_types"]);
    cargo(&words)
}
