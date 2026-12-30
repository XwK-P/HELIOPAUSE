//! The scripts that hold the documents against each other (docs/tech/07, section 7).

use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, io, iter, thread};

use crate::files;

/// The folders whose documents have such scripts, in folders named `checks`.
const DOCUMENTS: [&str; 3] = ["docs/design/", "docs/direction/", "docs/simulation/"];
/// These take minutes, and no number makes them fail. So only the night runs them, and sees whether they still run.
const NIGHT: [&str; 3] = ["docs/simulation/", "docs/design/articles/checks/check_engine_and_tank.py", "docs/design/articles/checks/check_families.py"];
/// Libraries that not every machine has. A script that asks for one of them is left out there, and named.
const RARE: [&str; 2] = ["numpy", "scipy"];
/// How our scripts begin the line of a check that failed.
const FAILED: [&str; 2] = ["FAIL", "BAD"];

/// Those that can fail because of a number. Together they take half a minute.
pub fn quick() -> Vec<String> {
    check(|path| !at_night(path))
}

pub fn all() -> Vec<String> {
    check(|_| true)
}

fn check(wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let mut paths = match find() {
        Ok(paths) => paths,
        Err(e) => return vec![format!("could not look for the scripts of the documents: {e}")],
    };
    paths.retain(|path| wanted(path));
    if paths.is_empty() {
        return vec!["found no script that checks the documents".into()];
    }
    // GitHub's machines get the libraries from .github/ready.sh. A script left out there would be a check that nobody misses.
    run(&paths, env::var_os("GITHUB_ACTIONS").is_none())
}

fn find() -> io::Result<Vec<String>> {
    let mut found = Vec::new();
    for top in DOCUMENTS {
        found.extend(files::below(top)?.into_iter().filter(|path| is_check(path)));
    }
    Ok(found)
}

fn at_night(path: &str) -> bool {
    NIGHT.iter().any(|these| path.starts_with(these))
}

fn is_check(path: &str) -> bool {
    path.rsplit_once("/checks/").is_some_and(|(_, name)| name.starts_with("check_") && name.ends_with(".py") && !name.contains('/'))
}

/// As many at once as there are cores, because each takes a whole one.
fn run(paths: &[String], may_leave_out: bool) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mine = iter::from_fn(|| paths.get(next.fetch_add(1, Ordering::Relaxed)));
        mine.map(|path| (path, judge(Command::new("python3").args(["-B", path]).env("OPENBLAS_NUM_THREADS", "1").output()))).collect::<Vec<_>>()
    };
    let mut problems = Vec::new();
    let mut ends = thread::scope(|s| {
        let running: Vec<_> = (0..thread::available_parallelism().map_or(1, usize::from)).map(|_| s.spawn(work)).collect();
        running.into_iter().flat_map(|one| one.join().unwrap_or_default()).collect::<Vec<_>>()
    });
    if ends.len() < paths.len() {
        problems.push("a thread that runs the scripts broke down".into());
    }
    ends.sort_by_key(|(path, _)| *path);
    for (path, end) in ends {
        match end {
            End::Passed => {}
            End::LeftOut(library) if may_leave_out => println!("      left out, because this machine has no {library}: {path}"),
            End::LeftOut(library) => problems.push(format!("{path}: this machine has no {library}")),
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

    #[test]
    fn the_night_has_those_that_no_number_makes_fail() {
        assert!(at_night("docs/simulation/checks/check_07_crew.py"));
        assert!(at_night("docs/design/articles/checks/check_families.py"));
        assert!(!at_night("docs/design/procedures/checks/check_first_flight.py"));
    }
}
