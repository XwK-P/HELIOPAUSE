//! A change to what judges the code may not carry code (docs/tech/07, section 1). It reads the names of the changed files
//! and two versions of three of them, so it can judge a branch without running anything from it.

use std::collections::BTreeSet;
use std::path::Path;

use crate::{files, lock};

/// Folders end with a slash.
const PROTECTED: [&str; 9] = ["conformance/", "oracles/", "packs/base/scenarios/", "baselines/", "goldens/", ".github/", "xtask/", ".cargo/", ".config/"];
const PROTECTED_FILES: [&str; 1] = ["clippy.toml"];
/// A library for xtask changes this together with the root manifest, so its tables of libraries are open. The rest of it can
/// point the program at other code, and is protected.
const MANIFEST: &str = "xtask/Cargo.toml";
const LIBRARIES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
/// Open but for what decides which code `cargo xtask` runs.
const ROOT: &str = "Cargo.toml";
const LOCK: &str = "Cargo.lock";
/// Those that count by what changed in them.
const READ: [&str; 3] = [MANIFEST, ROOT, LOCK];

fn is_protected(path: &str) -> bool {
    // Some file systems don't tell Conformance/ from conformance/, or cargo.toml from Cargo.toml.
    let small = path.to_lowercase();
    let twin = READ.iter().any(|own| own.to_lowercase() == small);
    !READ.contains(&path) && (twin || PROTECTED_FILES.contains(&small.as_str()) || PROTECTED.iter().any(|folder| small.starts_with(folder)))
}

/// Compares the working tree with the commit of main it grew from.
pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let base = files::base()?;
    let mut before = files::at(&base, &["xtask/src/guard.rs", MANIFEST, ROOT, LOCK])?;
    let guard = before.remove(0);
    if guard.is_none() {
        println!("note  main has no guard yet, so nothing is refused");
        return Ok(Vec::new());
    }
    // Without --no-renames a file moved out of a protected folder would show only under its new name.
    let listed = files::git(&["diff", "--name-only", "--no-renames", "-z", &base])?;
    let new = files::git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let changed: BTreeSet<&str> = listed.split('\0').chain(new.split('\0')).filter(|p| !p.is_empty()).collect();
    judge(&changed, |path| {
        let old = READ.iter().position(|own| *own == path).and_then(|i| before[i].clone());
        // One that is gone is one that changed.
        Ok((old.unwrap_or_default(), files::read(path).unwrap_or_default()))
    })
}

/// Judges a list of names, for the merge job. The two folders hold the three files of `READ` as they are on main and in the
/// change, at their usual paths. One that isn't in its folder is new or gone.
pub fn check_files(list: &str, folders: Option<(&str, &str)>) -> Vec<String> {
    let run = || {
        let text = files::read(list)?;
        let names: BTreeSet<&str> = text.lines().collect();
        let strange = |name: &str| name.is_empty() || name.contains('\t') || ["\"", "/", "./", "../"].iter().any(|start| name.starts_with(start));
        if let Some(name) = names.iter().find(|name| strange(name)) {
            return Err(format!(
                "{list}: \"{name}\" is not a path as Git names it. Make the list with: git -c core.quotePath=false diff --name-only --no-renames"
            ));
        }
        if names.is_empty() {
            return Err(format!("{list}: names no file"));
        }
        judge(&names, |path| {
            let (before, now) = folders
                .ok_or(format!("{path}: to judge it, give a folder with the version on main after --before, and one with the new version after --now"))?;
            let (before, now) = (Path::new(before).join(path), Path::new(now).join(path));
            if !before.exists() && !now.exists() {
                return Err(format!("{path}: is in the list, and neither folder holds it"));
            }
            let read = |file: &Path| if file.exists() { files::read(&file.to_string_lossy()) } else { Ok(String::new()) };
            Ok((read(&before)?, read(&now)?))
        })
    };
    run().unwrap_or_else(|e| vec![e])
}

/// What decides which code judges, and the rest, which is open.
fn parts(path: &str, text: &str) -> Result<[toml::Table; 2], String> {
    let mut table: toml::Table = toml::from_str(text).map_err(|e| format!("{path}: {e}"))?;
    if path == MANIFEST {
        let mut open = libraries(&mut table);
        if let Some(targets) = table.get_mut("target").and_then(toml::Value::as_table_mut) {
            for (name, target) in targets.iter_mut() {
                open.extend(target.as_table_mut().map(libraries).into_iter().flatten().map(|(key, value)| (format!("{name} {key}"), value)));
            }
            // One that only held libraries is as good as none.
            targets.retain(|_, target| target.as_table().is_none_or(|t| !t.is_empty()));
            if targets.is_empty() {
                table.remove("target");
            }
        }
        return Ok([table, open]);
    }
    // Which folders are packages, where the code that judges a value is, and what takes the place of another package.
    let mut kept = toml::Table::new();
    let mut take = |from: Option<&mut toml::Table>, keys: &[&str]| {
        let Some(from) = from else { return };
        kept.extend(keys.iter().filter_map(|key| from.remove_entry(*key)));
    };
    take(Some(&mut table), &["patch", "replace", "package"]);
    let mut workspace = table.get_mut("workspace").and_then(toml::Value::as_table_mut);
    take(workspace.as_deref_mut(), &["members", "exclude"]);
    take(workspace.and_then(|w| w.get_mut("dependencies")?.as_table_mut()), &["conformance-register"]);
    Ok([kept, table])
}

/// Takes the tables of libraries out. An empty one is as good as none.
fn libraries(from: &mut toml::Table) -> toml::Table {
    let taken = LIBRARIES.iter().filter_map(|key| from.remove_entry(*key));
    taken.filter(|(_, libraries)| libraries.as_table().is_none_or(|t| !t.is_empty())).collect()
}

fn judge(changed: &BTreeSet<&str>, versions: impl Fn(&str) -> Result<(String, String), String>) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut protected: BTreeSet<&str> = changed.iter().copied().filter(|path| is_protected(path)).collect();
    for path in [MANIFEST, ROOT].into_iter().filter(|path| changed.contains(path)) {
        let (before, now) = versions(path)?;
        let ([judging, open], [judging_now, open_now]) = (parts(path, &before)?, parts(path, &now)?);
        if judging == judging_now {
            continue;
        }
        protected.insert(path);
        if open != open_now {
            found.push(format!("{path}: changes what decides which code judges, which is protected, and more. Make two pull requests of that"));
        }
    }
    let Some(first) = protected.first() else { return Ok(Vec::new()) };
    let carried = changed.iter().filter(|p| !protected.contains(*p) && !p.starts_with("docs/") && **p != LOCK);
    found.extend(carried.map(|p| format!("{p}: goes in a pull request of its own, because this branch also touches {first}, which is protected")));
    if changed.contains(LOCK) {
        let (before, now) = versions(LOCK)?;
        if now.is_empty() {
            found.push(format!("{LOCK}: is gone, and a protected path can't travel with that"));
        }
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
        let versions = |path: &str| if path == LOCK { (BEFORE.into(), now.into()) } else { (TOOLS.into(), TOOLS.into()) };
        judge(&paths.iter().copied().collect(), |path| Ok(versions(path))).unwrap().len()
    }

    #[test]
    fn the_manifest_of_xtask_is_open_for_libraries_only() {
        for (now, count) in [
            (TOOLS.replace("a='1'", "a='2'\nc='1'").replace("b='1'", "b='2'"), 0),
            (TOOLS.replace("name='xtask'", "name='xtask'\nbuild='../crates/x/build.rs'"), 1),
            (format!("{TOOLS}[[bin]]\nname='xtask'\npath='../crates/x/src/main.rs'"), 1),
            (format!("{TOOLS}[lib]\npath='../crates/x/src/lib.rs'"), 1),
            (String::new(), 2),
            (format!("{TOOLS}c='1'\n[lib]\npath='../crates/x/src/lib.rs'"), 2),
            (format!("{TOOLS}[target.'cfg(windows)'.dependencies]\nc='1'"), 0),
            (TOOLS.replace("[target.'cfg(unix)'.dependencies]\nb='1'\n", ""), 0),
        ] {
            let paths = ["xtask/Cargo.toml", "crates/x/src/main.rs"];
            assert_eq!(judge(&paths.into(), |_| Ok((TOOLS.into(), now.clone()))).unwrap().len(), count, "{now}");
        }
        assert!(judge(&["xtask/Cargo.toml", "xtask/src/x.rs"].into(), |_| Ok((TOOLS.into(), format!("{TOOLS}[lib]\nname='x'")))).unwrap().is_empty());
    }

    #[test]
    fn the_root_manifest_is_open_but_for_what_decides_which_code_judges() {
        const ROOT_TEXT: &str = "[workspace]\nmembers=['crates/*','xtask']\n[workspace.dependencies]\nconformance-register={path='conformance/register'}\na='1'\n[profile.dev]\nopt-level=1\n";
        for (now, count) in [
            (ROOT_TEXT.replace("a='1'", "a='2'\nb='1'").replace("opt-level=1", "opt-level=2"), 0),
            (ROOT_TEXT.replace("'conformance/register'", "'crates/x'"), 1),
            (ROOT_TEXT.replace(",'xtask'", ""), 1),
            (ROOT_TEXT.replace("[workspace.dep", "exclude=['xtask']\n[workspace.dep"), 1),
            (format!("{ROOT_TEXT}[patch.crates-io]\na={{path='crates/x'}}"), 1),
            (format!("{}[patch.crates-io]\na={{path='crates/x'}}", ROOT_TEXT.replace("a='1'", "a='2'")), 2),
        ] {
            assert_eq!(judge(&["Cargo.toml", "crates/x/src/lib.rs"].into(), |_| Ok((ROOT_TEXT.into(), now.clone()))).unwrap().len(), count, "{now}");
        }
    }

    #[test]
    fn a_list_that_git_wrote_otherwise_is_refused() {
        let folder = std::env::temp_dir().join(format!("guard-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let list = folder.join("list");
        for (text, count) in [
            ("crates/a.rs\n.gitignore\n", 0),
            ("crates/a.rs\ngoldens/a.txt\n", 1),
            ("", 1),
            ("crates/a.rs\n\"goldens/K\\303\\241rm.txt\"\n", 1),
            ("M\tcrates/a.rs\n", 1),
            ("./crates/a.rs\n", 1),
            ("Cargo.toml\ncrates/a.rs\n", 1),
        ] {
            std::fs::write(&list, text).unwrap();
            assert_eq!(check_files(&list.to_string_lossy(), None).len(), count, "{text}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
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
            (&["xtask/cargo.toml", "crates/x/src/lib.rs"], 1),
            (&["XTASK/Cargo.toml", "crates/x/src/lib.rs"], 1),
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
