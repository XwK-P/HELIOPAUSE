//! The scripts that hold the design documents against each other (docs/tech/07, section 7).

use std::process::{Command, Output};
use std::{io, thread};

use crate::files;

/// The folders whose documents have such scripts, in folders named `checks`.
const DOCUMENTS: [&str; 2] = ["docs/design/", "docs/direction/"];
/// Libraries that not every machine has. A script that asks for one of them is left out there, and named.
const RARE: [&str; 2] = ["numpy", "scipy"];
/// How our scripts begin the line of a check that failed.
const FAILED: [&str; 2] = ["FAIL", "BAD"];

pub fn check() -> Vec<String> {
    match find() {
        Ok(paths) if paths.is_empty() => vec!["found no script that checks the design documents".into()],
        Ok(paths) => run(&paths),
        Err(e) => vec![format!("could not look for the scripts of the design documents: {e}")],
    }
}

fn find() -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for top in DOCUMENTS {
        found.extend(files::below(top)?.into_iter().filter(|path| is_check(path)));
    }
    Ok(found)
}

fn is_check(path: &str) -> bool {
    path.rsplit_once("/checks/").is_some_and(|(_, name)| name.starts_with("check_") && name.ends_with(".py") && !name.contains('/'))
}

/// All at once, because each takes one core and the longest decides.
fn run(paths: &[String]) -> Vec<String> {
    let ends: Vec<End> = thread::scope(|s| {
        let running: Vec<_> = paths.iter().map(|path| s.spawn(move || Command::new("python3").args(["-B", path]).output())).collect();
        running.into_iter().map(|one| one.join().map_or_else(|_| End::Failed("its thread broke down".into()), judge)).collect()
    });
    let mut problems = Vec::new();
    for (path, end) in paths.iter().zip(ends) {
        match end {
            End::Passed => {}
            End::LeftOut(library) => println!("      left out, because this machine has no {library}: {path}"),
            End::Failed(why) => problems.push(format!("{path}: {why}")),
        }
    }
    problems
}

#[derive(Debug, PartialEq)]
enum End {
    Passed,
    LeftOut(&'static str),
    Failed(String),
}

fn judge(out: io::Result<Output>) -> End {
    let out = match out {
        Ok(out) if out.status.success() => return End::Passed,
        Ok(out) => out,
        Err(e) => return End::Failed(format!("python3: {e}")),
    };
    let (said, complained) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let last = complained.lines().rfind(|line| !line.trim().is_empty()).unwrap_or("it says nothing");
    // What failed before the library was missed still counts.
    let failed: Vec<&str> = said.lines().filter(|line| FAILED.iter().any(|word| line.trim_start().starts_with(word))).collect();
    match missing(last) {
        Some(library) if failed.is_empty() => End::LeftOut(library),
        _ if failed.is_empty() => End::Failed(format!("{}. {last}", out.status)),
        _ => End::Failed(format!("{} failed\n  {}", failed.len(), failed.join("\n  "))),
    }
}

/// The rare library whose absence ended a script, from Python's last words.
fn missing(last: &str) -> Option<&'static str> {
    let name = last.strip_prefix("ModuleNotFoundError: No module named '")?.strip_suffix('\'')?;
    RARE.into_iter().find(|rare| name.split('.').next() == Some(rare))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How a script ends that says the first text, complains with the second, and gives back a number.
    #[cfg(unix)]
    fn end(said: &str, complained: &str, number: u8) -> End {
        let shell = format!("printf '%s' \"$1\"; printf '%s' \"$2\" >&2; exit {number}");
        judge(Command::new("sh").args(["-c", &shell, "sh", said, complained]).output())
    }

    #[cfg(unix)]
    const NO_SCIPY: &str = "Traceback (most recent call last):\nModuleNotFoundError: No module named 'scipy'\n";

    #[test]
    #[cfg(unix)]
    fn a_script_counts_by_how_it_ends() {
        assert_eq!(end("all pass", "", 0), End::Passed);
        assert_eq!(end("pass  one\nFAIL  two\n", "", 1), End::Failed("1 failed\n  FAIL  two".into()));
        assert_eq!(end("good  one\nBAD   two\n", "", 1), End::Failed("1 failed\n  BAD   two".into()));
        let End::Failed(why) = end("", "Traceback:\nIndexError: list index out of range\n", 1) else { panic!("an error counts as failed") };
        assert!(why.ends_with("IndexError: list index out of range"), "{why}");
    }

    #[test]
    #[cfg(unix)]
    fn only_a_rare_library_excuses_and_only_if_nothing_failed() {
        assert_eq!(end("pass  one\n", NO_SCIPY, 1), End::LeftOut("scipy"));
        assert_eq!(end("FAIL  one\n", NO_SCIPY, 1), End::Failed("1 failed\n  FAIL  one".into()));
    }

    #[test]
    fn a_library_is_known_by_its_whole_name() {
        assert_eq!(missing("ModuleNotFoundError: No module named 'scipy.optimize'"), Some("scipy"));
        assert_eq!(missing("ModuleNotFoundError: No module named 'scipyx'"), None);
        assert_eq!(missing("ModuleNotFoundError: No module named 'check_schedule'"), None);
    }

    #[test]
    fn only_checks_are_run() {
        assert!(is_check("docs/design/sites/checks/check_agency.py"));
        assert!(!is_check("docs/direction/checks/measure_recording.py"));
        assert!(!is_check("docs/design/sites/check_agency.py"));
        assert!(!is_check("docs/design/sites/checks/old/check_agency.py"));
    }
}
