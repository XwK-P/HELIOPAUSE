//! A change to what judges the code may not carry code (docs/tech/07, section 1). It reads the names of the changed files
//! and two versions of Cargo.lock and xtask/Cargo.toml, so it can judge a branch without running anything from it.

use std::collections::{BTreeMap, BTreeSet};

use crate::{files, lock};

/// Folders end with a slash.
const PROTECTED: [&str; 9] = ["conformance/", "oracles/", "packs/base/scenarios/", "baselines/", "goldens/", ".github/", "xtask/", ".cargo/", ".config/"];
const PROTECTED_FILES: [&str; 1] = ["clippy.toml"];
/// A library for xtask changes this together with the root Cargo.toml, so its tables of libraries are open. The rest of it
/// can point the program at other code, and is protected.
const MANIFEST: &str = "xtask/Cargo.toml";
const LIBRARIES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
const LOCK: &str = "Cargo.lock";

pub fn is_protected(path: &str) -> bool {
    // Some file systems don't tell Conformance/ from conformance/.
    let path = path.to_lowercase();
    path != MANIFEST.to_lowercase() && (PROTECTED_FILES.contains(&path.as_str()) || PROTECTED.iter().any(|folder| path.starts_with(folder)))
}

/// Compares the working tree with the commit of main it grew from.
pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let base = files::base()?;
    let [guard, lock, manifest] = &files::at(&base, &["xtask/src/guard.rs", LOCK, MANIFEST])?[..] else { return Err("git: no answer".into()) };
    if guard.is_none() {
        println!("note  main has no guard yet, so nothing is refused");
        return Ok(Vec::new());
    }
    // Without --no-renames a file moved out of a protected folder would show only under its new name.
    let listed = files::git(&["diff", "--name-only", "--no-renames", "-z", &base])?;
    let new = files::git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let changed: BTreeSet<&str> = listed.split('\0').chain(new.split('\0')).filter(|p| !p.is_empty()).collect();
    judge(&changed, |path| {
        let before = if path == LOCK { lock } else { manifest };
        // A manifest that is gone is one that changed.
        Ok((before.clone().unwrap_or_default(), if path == LOCK { files::read(path)? } else { files::read(path).unwrap_or_default() }))
    })
}

/// Judges a list of names, for the merge job. `versions` are files with two copies of Cargo.lock after `--locks`, and of
/// xtask/Cargo.toml after `--manifests`. None if the words can't be read.
pub fn check_files(list: &str, versions: &[&str]) -> Option<Vec<String>> {
    let mut given = BTreeMap::new();
    for words in versions.chunks(3) {
        let [option, before, now] = *words else { return None };
        given.insert(
            if option == "--locks" {
                LOCK
            } else if option == "--manifests" {
                MANIFEST
            } else {
                return None;
            },
            (before, now),
        );
    }
    let run = || {
        let names = files::read(list)?;
        judge(&names.lines().filter(|l| !l.is_empty()).collect(), |path| match given.get(path) {
            Some((before, now)) => Ok((files::read(before)?, files::read(now)?)),
            None => Err(format!("{path}: to judge it, give both versions with {}", if path == LOCK { "--locks" } else { "--manifests" })),
        })
    };
    Some(run().unwrap_or_else(|e| vec![e]))
}

/// Whether two versions of a manifest differ in more than the libraries they name.
fn points_elsewhere(before: &str, now: &str) -> Result<bool, String> {
    let rest = |text: &str| -> Result<toml::Table, String> {
        let mut table: toml::Table = toml::from_str(text).map_err(|e| format!("{MANIFEST}: {e}"))?;
        LIBRARIES.iter().for_each(|key| drop(table.remove(*key)));
        if let Some(targets) = table.get_mut("target").and_then(toml::Value::as_table_mut) {
            for target in targets.iter_mut().filter_map(|(_, target)| target.as_table_mut()) {
                LIBRARIES.iter().for_each(|key| drop(target.remove(*key)));
            }
            // One that only held libraries is as good as none.
            targets.retain(|_, target| target.as_table().is_none_or(|t| !t.is_empty()));
            if targets.is_empty() {
                table.remove("target");
            }
        }
        Ok(table)
    };
    Ok(rest(before)? != rest(now)?)
}

fn judge(changed: &BTreeSet<&str>, versions: impl Fn(&str) -> Result<(String, String), String>) -> Result<Vec<String>, String> {
    let manifest = changed.contains(MANIFEST) && {
        let (before, now) = versions(MANIFEST)?;
        points_elsewhere(&before, &now)?
    };
    let is_protected = |path: &str| is_protected(path) || manifest && path == MANIFEST;
    let Some(protected) = changed.iter().find(|p| is_protected(p)) else { return Ok(Vec::new()) };
    let carried = changed.iter().filter(|p| !is_protected(p) && !p.starts_with("docs/") && **p != LOCK);
    let mut found: Vec<String> =
        carried.map(|p| format!("{p}: goes in a pull request of its own, because this branch also touches {protected}, which is protected")).collect();
    if changed.contains(LOCK) {
        let (before, now) = versions(LOCK)?;
        let lost = lock::changed(&before, &now)?;
        found.extend(lost.iter().map(|l| format!("{LOCK}: {l} changed. Beside a protected path no library may")));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEFORE: &str = "[[package]]\nname='a'\nversion='1'\nsource='r'\nchecksum='x'\n[[package]]\nname='us'\nversion='1'\n";

    const TOOLS: &str = "[package]\nname='xtask'\n[dependencies]\na='1'\n[target.'cfg(unix)'.dependencies]\nb='1'\n";

    fn wrong(paths: &[&str], now: &str) -> usize {
        judge(&paths.iter().copied().collect(), |path| Ok(if path == LOCK { (BEFORE.into(), now.into()) } else { (TOOLS.into(), TOOLS.into()) })).unwrap().len()
    }

    #[test]
    fn the_manifest_of_xtask_is_open_for_libraries_only() {
        for (now, count) in [
            (TOOLS.replace("a='1'", "a='2'\nc='1'").replace("b='1'", "b='2'"), 0),
            (TOOLS.replace("name='xtask'", "name='xtask'\nbuild='../crates/x/build.rs'"), 1),
            (format!("{TOOLS}[[bin]]\nname='xtask'\npath='../crates/x/src/main.rs'"), 1),
            (format!("{TOOLS}[lib]\npath='../crates/x/src/lib.rs'"), 1),
            (String::new(), 1),
            (format!("{TOOLS}[target.'cfg(windows)'.dependencies]\nc='1'"), 0),
            (TOOLS.replace("[target.'cfg(unix)'.dependencies]\nb='1'\n", ""), 0),
        ] {
            let paths = ["xtask/Cargo.toml", "crates/x/src/main.rs"];
            assert_eq!(judge(&paths.into(), |_| Ok((TOOLS.into(), now.clone()))).unwrap().len(), count, "{now}");
        }
        assert!(judge(&["xtask/Cargo.toml", "xtask/src/x.rs"].into(), |_| Ok((TOOLS.into(), format!("{TOOLS}[lib]\nname='x'")))).unwrap().is_empty());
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
