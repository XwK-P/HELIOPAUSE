//! A change to what judges the code may not carry code (docs/tech/07, section 1). It reads the names of the changed files
//! and two versions of three of them, so it can judge a branch without running anything from it.

use std::collections::BTreeSet;

use crate::{files, lock, table, workflows};

/// Folders end with a slash.
const PROTECTED: [&str; 9] = ["conformance/", "oracles/", "packs/base/scenarios/", "baselines/", "goldens/", ".github/", "xtask/", ".cargo/", ".config/"];
/// In any folder of ours: which program answers to `cargo`, and to `cargo xtask`, hangs on these, and on the last one how
/// Git merges a file and what it writes to disk.
const PROTECTED_ANYWHERE: [&str; 4] = [".cargo", "rust-toolchain", "rust-toolchain.toml", ".gitattributes"];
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
    // The folder itself, or one that holds it, is a path when a link stands in its place.
    let below = format!("{small}/");
    let named = PROTECTED_FILES.contains(&small.as_str()) || PROTECTED.iter().any(|folder| below.starts_with(folder) || folder.starts_with(&below));
    // Other people's code brings files of its own, and nobody starts cargo there.
    let steers = !small.starts_with(files::THIRD_PARTY) && small.split('/').any(|part| PROTECTED_ANYWHERE.contains(&part));
    !READ.contains(&path) && (twin || named || steers)
}

/// Compares the working tree with the commit of main it grew from.
pub fn check() -> Vec<String> {
    problems(None).unwrap_or_else(|e| vec![e])
}

/// The same for a commit that was fetched and isn't checked out, for the merge job.
pub fn check_commit(commit: &str) -> Vec<String> {
    problems(Some(commit)).unwrap_or_else(|e| vec![e])
}

fn problems(commit: Option<&str>) -> Result<Vec<String>, String> {
    if files::at(files::main()?, &["xtask/src/guard.rs"])? == [None] {
        println!("note  main has no guard yet, so nothing is refused");
        return Ok(Vec::new());
    }
    let base = files::base(commit.unwrap_or("HEAD"))?;
    let change = Change::between(&base, commit)?;
    let steps = steps(commit)?;
    let mut read = READ.to_vec();
    read.extend(steps.iter().map(|(path, _)| path.as_str()));
    let odd = files::odd(commit, &read)?;
    if !odd.is_empty() {
        // What Git keeps of a link is where it leads to, and that says nothing about what is read there.
        return Ok(odd.iter().map(|path| format!("{path}: has to be a plain file")).collect());
    }
    let mut found = judge(&change.paths(), |path| change.versions(path))?;
    found.extend(steps.iter().flat_map(|(path, text)| workflows::problems(path, text)));
    Ok(found)
}

/// Every workflow file, not only the changed ones: a stricter rule holds for them all.
fn steps(commit: Option<&str>) -> Result<Vec<(String, String)>, String> {
    let paths = match commit {
        None => files::below(workflows::FOLDER).map_err(|e| format!("{}: {e}", workflows::FOLDER))?,
        Some(commit) => {
            let listed = files::git(&["ls-tree", "-r", "-z", "--name-only", "--full-tree", commit, "--", workflows::FOLDER])?;
            listed.split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
        }
    };
    let names: Vec<&str> = paths.iter().map(String::as_str).collect();
    let texts = commit.map_or_else(|| Ok(names.iter().map(|path| files::own(path)).collect()), |commit| files::at(commit, &names))?;
    Ok(paths.iter().cloned().zip(texts.into_iter().map(Option::unwrap_or_default)).collect())
}

/// The names of the files that differ between two states, and both versions of the three that count by what changed in them.
struct Change {
    listed: String,
    before: Vec<Option<String>>,
    now: Vec<Option<String>>,
}

impl Change {
    /// From a commit to another, or to the working tree.
    fn between(base: &str, commit: Option<&str>) -> Result<Change, String> {
        // Without --no-renames a file moved out of a protected folder would show only under its new name.
        let words = ["diff", "--name-only", "--no-renames", "--ignore-submodules=none", "-z", base];
        let mut listed = files::git(&words.into_iter().chain(commit).collect::<Vec<_>>())?;
        if commit.is_none() {
            listed += &files::git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
        }
        let now = commit.map_or_else(|| Ok(READ.map(files::own).to_vec()), |commit| files::at(commit, &READ))?;
        Ok(Change { listed, before: files::at(base, &READ)?, now })
    }

    fn paths(&self) -> BTreeSet<&str> {
        self.listed.split('\0').filter(|path| !path.is_empty()).collect()
    }

    /// One that is gone is one that changed.
    fn versions(&self, path: &str) -> (String, String) {
        let i = READ.iter().position(|own| *own == path);
        let of = |all: &[Option<String>]| i.and_then(|i| all[i].clone()).unwrap_or_default();
        (of(&self.before), of(&self.now))
    }
}

/// What differs between two commits, and which of it is protected.
pub struct Between {
    pub changed: BTreeSet<String>,
    pub protected: BTreeSet<String>,
}

pub fn between(before: &str, now: &str) -> Result<Between, String> {
    let change = Change::between(before, Some(now))?;
    let changed = change.paths();
    let odd = files::odd(Some(now), &READ)?;
    let mut protected = touched(&changed.iter().copied().filter(|path| !odd.contains(path)).collect(), |path| change.versions(path))?.protected;
    protected.extend(changed.iter().filter(|path| odd.contains(path)));
    let own = |paths: &BTreeSet<&str>| paths.iter().map(|path| (*path).to_owned()).collect();
    Ok(Between { protected: own(&protected), changed: own(&changed) })
}

/// What differs in the code of others that the program that judges is built from. It is open, so that a library and the code
/// that needs it can come together, but it runs wherever this program does.
pub fn rebuilt(before: &str, now: &str) -> Result<Vec<String>, String> {
    let change = Change::between(before, Some(now))?;
    let (was, is) = change.versions(MANIFEST);
    let mut found = Vec::new();
    if parts(MANIFEST, &was)?[1] != parts(MANIFEST, &is)?[1] {
        found.push(format!("the libraries in {MANIFEST}"));
    }
    let (was, is) = change.versions(LOCK);
    found.extend(lock::new_judging(&was, &is)?);
    Ok(found)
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

/// Takes the tables of libraries out. The line of the crate that judges a value stays, and an empty table is as good as none.
fn libraries(from: &mut toml::Table) -> toml::Table {
    let mut open = toml::Table::new();
    for key in LIBRARIES {
        let Some(mut libraries) = from.remove(key) else { continue };
        let own = libraries.as_table_mut().and_then(|all| all.remove_entry(table::CHECKER.1));
        from.extend(own.map(|own| (key.to_owned(), toml::Value::Table([own].into_iter().collect()))));
        if libraries.as_table().is_none_or(|all| !all.is_empty()) {
            open.insert(key.to_owned(), libraries);
        }
    }
    open
}

/// The libraries that the `[patch]` tables of a manifest replace.
fn patched(parts: &toml::Table) -> Vec<String> {
    let places = parts.get("patch").and_then(toml::Value::as_table).into_iter().flat_map(toml::Table::values);
    let entries = places.filter_map(toml::Value::as_table).flatten();
    entries.map(|(key, entry)| entry.get("package").and_then(toml::Value::as_str).unwrap_or(key).to_owned()).collect()
}

/// What a change touches of the protected paths.
#[derive(Default)]
struct Touched<'a> {
    protected: BTreeSet<&'a str>,
    /// Manifests that change in both of their parts.
    mixed: Vec<&'a str>,
    /// Libraries that a changed `[patch]` replaces.
    replaced: Vec<String>,
}

fn touched<'a>(changed: &BTreeSet<&'a str>, versions: impl Fn(&str) -> (String, String)) -> Result<Touched<'a>, String> {
    let mut found = Touched { protected: changed.iter().copied().filter(|path| is_protected(path)).collect(), ..Touched::default() };
    for path in [MANIFEST, ROOT].into_iter().filter(|path| changed.contains(path)) {
        let (before, now) = versions(path);
        let ([judging, open], [judging_now, open_now]) = (parts(path, &before)?, parts(path, &now)?);
        if judging == judging_now {
            continue;
        }
        found.protected.insert(path);
        if judging.get("patch") != judging_now.get("patch") {
            found.replaced.extend([&judging, &judging_now].into_iter().flat_map(patched));
        }
        if open != open_now {
            found.mixed.push(path);
        }
    }
    Ok(found)
}

fn judge(changed: &BTreeSet<&str>, versions: impl Fn(&str) -> (String, String)) -> Result<Vec<String>, String> {
    let Touched { protected, mixed, replaced } = touched(changed, &versions)?;
    let both = |path| format!("{path}: changes what decides which code judges, which is protected, and more. Make two pull requests of that");
    let mut found: Vec<String> = mixed.into_iter().map(both).collect();
    let (locked, lock) = if changed.contains(LOCK) { versions(LOCK) } else { Default::default() };
    found.extend(lock::strangers(&lock)?.into_iter().map(|what| format!("{LOCK}: {what}")));
    let Some(first) = protected.first() else { return Ok(found) };
    let carried = changed.iter().filter(|p| !protected.contains(*p) && !p.starts_with("docs/") && **p != LOCK);
    found.extend(carried.map(|p| format!("{p}: goes in a pull request of its own, because this branch also touches {first}, which is protected")));
    if changed.contains(LOCK) && lock.is_empty() {
        found.push(format!("{LOCK}: is gone, and a protected path can't travel with that"));
    }
    // What a new [patch] replaces changes with it.
    let lost = lock::changed(&locked, &lock)?.into_iter().filter(|(library, _)| !replaced.contains(library));
    found.extend(lost.map(|(_, what)| format!("{LOCK}: {what} changed. Beside a protected path no library may")));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEFORE: &str = "[[package]]\nname='a'\nversion='1'\nsource='registry+https://github.com/rust-lang/crates.io-index'\nchecksum='x'\n[[package]]\nname='us'\nversion='1'\n";

    const TOOLS: &str = "[package]\nname='xtask'\n[dependencies]\na='1'\nconformance-register.workspace=true\n[target.'cfg(unix)'.dependencies]\nb='1'\n";

    fn wrong(paths: &[&str], now: &str) -> usize {
        let versions = |path: &str| if path == LOCK { (BEFORE.into(), now.into()) } else { (TOOLS.into(), TOOLS.into()) };
        judge(&paths.iter().copied().collect(), versions).unwrap().len()
    }

    #[test]
    fn the_manifest_of_xtask_is_open_for_libraries_only() {
        for (now, count) in [
            (TOOLS.replace("a='1'", "a='2'\nc='1'").replace("b='1'", "b='2'"), 0),
            (TOOLS.replace("name='xtask'", "name='xtask'\nbuild='../crates/x/build.rs'"), 1),
            (format!("{TOOLS}[[bin]]\nname='xtask'\npath='../crates/x/src/main.rs'"), 1),
            (format!("{TOOLS}[lib]\npath='../crates/x/src/lib.rs'"), 1),
            (String::new(), 2),
            (TOOLS.replace("register.workspace=true", "register={git='x'}"), 1),
            (format!("{TOOLS}c='1'\n[lib]\npath='../crates/x/src/lib.rs'"), 2),
            (format!("{TOOLS}[target.'cfg(windows)'.dependencies]\nc='1'"), 0),
            (TOOLS.replace("[target.'cfg(unix)'.dependencies]\nb='1'\n", ""), 0),
        ] {
            let paths = ["xtask/Cargo.toml", "crates/x/src/main.rs"];
            assert_eq!(judge(&paths.into(), |_| (TOOLS.into(), now.clone())).unwrap().len(), count, "{now}");
        }
        assert!(judge(&["xtask/Cargo.toml", "xtask/src/x.rs"].into(), |_| (TOOLS.into(), format!("{TOOLS}[lib]\nname='x'"))).unwrap().is_empty());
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
            assert_eq!(judge(&["Cargo.toml", "crates/x/src/lib.rs"].into(), |_| (ROOT_TEXT.into(), now.clone())).unwrap().len(), count, "{now}");
        }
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
            (&["crates/x/.cargo/config.toml", "crates/x/src/lib.rs"], 1),
            (&["rust-toolchain.toml", "crates/x/src/lib.rs"], 1),
            (&[".config", "crates/x/src/lib.rs"], 1),
            (&["packs/base", "crates/x/src/lib.rs"], 1),
            (&["packs/base/families/a.toml", "crates/x/src/lib.rs"], 0),
            (&["third_party/x/rust-toolchain.toml", "crates/x/src/lib.rs"], 0),
        ] {
            assert_eq!(wrong(paths, BEFORE), count, "{paths:?}");
        }
    }

    #[test]
    fn beside_a_protected_path_the_lock_file_may_only_grow() {
        let more = format!("{BEFORE}[[package]]\nname='b'\nversion='1'\nsource='registry+https://github.com/rust-lang/crates.io-index'\nchecksum='y'\n");
        let both = ["conformance/a.rs", "Cargo.lock"];
        assert_eq!(wrong(&both, &more.replace("name='us'\nversion='1'", "name='us'\nversion='2'")), 0);
        assert_eq!(wrong(&both, &BEFORE.replace("version='1'\nsource", "version='2'\nsource")), 1);
        assert_eq!(wrong(&both, &BEFORE.replace("'x'", "'z'")), 1);
        assert_eq!(wrong(&["Cargo.lock"], ""), 0);
        assert_eq!(wrong(&both, ""), 1);
    }

    #[test]
    fn a_new_patch_changes_the_library_it_replaces() {
        let now = BEFORE.replace("source='registry+https://github.com/rust-lang/crates.io-index'\nchecksum='x'\n", "");
        let with = |patch: &str| {
            let versions = |path: &str| if path == LOCK { (BEFORE.into(), now.clone()) } else { (String::new(), format!("[patch.crates-io]\n{patch}")) };
            judge(&["Cargo.toml", "Cargo.lock"].into(), versions).unwrap().len()
        };
        assert_eq!([with("a={path='third_party/a'}"), with("x={package='a', path='third_party/a'}"), with("b={path='third_party/b'}")], [0, 0, 1]);
    }
}
