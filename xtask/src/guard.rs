//! A change to what judges the code may not carry code (docs/tech/07, section 1). It reads the names of the changed files
//! and two versions of Cargo.lock, so it can judge a branch without running anything from it.

use std::collections::BTreeSet;

use crate::{files, lock};

/// Folders end with a slash.
const PROTECTED: [&str; 9] = ["conformance/", "oracles/", "packs/base/scenarios/", "baselines/", "goldens/", ".github/", "xtask/", ".cargo/", ".config/"];
const PROTECTED_FILES: [&str; 1] = ["clippy.toml"];
/// A library for xtask changes this together with the root Cargo.toml.
const OPEN: [&str; 1] = ["xtask/Cargo.toml"];
const LOCK: &str = "Cargo.lock";

pub fn is_protected(path: &str) -> bool {
    // Some file systems don't tell Conformance/ from conformance/.
    let path = path.to_lowercase();
    !OPEN.map(str::to_lowercase).contains(&path) && (PROTECTED_FILES.contains(&path.as_str()) || PROTECTED.iter().any(|folder| path.starts_with(folder)))
}

/// Compares the working tree with the commit of main it grew from.
pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let base = files::base()?;
    let [guard, before] = &files::at(&base, &["xtask/src/guard.rs", LOCK])?[..] else { return Err("git: no answer".into()) };
    if guard.is_none() {
        println!("note  main has no guard yet, so nothing is refused");
        return Ok(Vec::new());
    }
    // Without --no-renames a file moved out of a protected folder would show only under its new name.
    let listed = files::git(&["diff", "--name-only", "--no-renames", "-z", &base])?;
    let new = files::git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let changed: BTreeSet<&str> = listed.split('\0').chain(new.split('\0')).filter(|p| !p.is_empty()).collect();
    judge(&changed, || Ok((before.clone().unwrap_or_default(), files::read(LOCK)?)))
}

/// Judges a list of names and two copies of Cargo.lock from files, for the merge job.
pub fn check_files(list: &str, locks: Option<(&str, &str)>) -> Vec<String> {
    let run = || {
        let names = files::read(list)?;
        judge(&names.lines().filter(|l| !l.is_empty()).collect(), || match locks {
            Some((before, now)) => Ok((files::read(before)?, files::read(now)?)),
            None => Err("Cargo.lock: to judge it beside a protected path, give both versions with --locks".into()),
        })
    };
    run().unwrap_or_else(|e| vec![e])
}

fn judge(changed: &BTreeSet<&str>, locks: impl FnOnce() -> Result<(String, String), String>) -> Result<Vec<String>, String> {
    let Some(protected) = changed.iter().find(|p| is_protected(p)) else { return Ok(Vec::new()) };
    let carried = changed.iter().filter(|p| !is_protected(p) && !p.starts_with("docs/") && **p != LOCK);
    let mut found: Vec<String> =
        carried.map(|p| format!("{p}: goes in a change of its own, because this one also touches {protected}, which is protected")).collect();
    if changed.contains(LOCK) {
        let (before, now) = locks()?;
        let lost = lock::changed(&before, &now)?;
        found.extend(lost.iter().map(|l| format!("{LOCK}: {l} changed or went away. Beside a protected path no library may")));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEFORE: &str = "[[package]]\nname='a'\nversion='1'\nsource='r'\nchecksum='x'\n[[package]]\nname='us'\nversion='1'\n";

    fn wrong(paths: &[&str], now: &str) -> usize {
        judge(&paths.iter().copied().collect(), || Ok((BEFORE.into(), now.into()))).unwrap().len()
    }

    #[test]
    fn protected_paths_travel_with_documents_and_the_lock_file_only() {
        for (paths, count) in [
            (&["conformance/a.rs", "crates/x/src/lib.rs"][..], 1),
            (&["xtask/build.rs", "Cargo.toml"], 1),
            (&["Conformance/a.rs", "README.md"], 1),
            (&["clippy.toml", "xtask/Cargo.toml"], 1),
            (&[".cargo/config.toml", ".gitignore"], 1),
            (&["packs/base/scenarios/a.toml", "packs/base/families/b.toml"], 1),
            (&["conformance/a.rs", "docs/a.md", "Cargo.lock", "xtask/src/x.rs"], 0),
            (&["xtask/Cargo.toml", "Cargo.toml", "Cargo.lock", "crates/x/src/lib.rs"], 0),
            (&["conformancer/a.rs", "crates/clippy.toml"], 0),
        ] {
            assert_eq!(wrong(paths, BEFORE), count, "{paths:?}");
        }
    }

    #[test]
    fn beside_a_protected_path_the_lock_file_may_only_grow() {
        let more = format!("{BEFORE}[[package]]\nname='b'\nversion='1'\nsource='r'\nchecksum='y'\n");
        let both = ["conformance/a.rs", "Cargo.lock"];
        assert_eq!(wrong(&both, &more.replace("name='us'\nversion='1'", "name='us'\nversion='2'")), 0);
        assert_eq!(wrong(&both, &BEFORE.replace("version='1'\nsource", "version='2'\nsource")), 1);
        assert_eq!(wrong(&both, &BEFORE.replace("'x'", "'z'")), 1);
        assert_eq!(wrong(&["Cargo.lock"], ""), 0);
    }
}
