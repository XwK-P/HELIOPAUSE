//! Other people's libraries: a license we can sell under, an exact version, and a line that says why we use it.

use std::collections::BTreeSet;
use std::process::Command;

use serde_json::Value;

use crate::{documents, files, lock, spdx};

const THIRD_PARTY: &str = "/third_party/";
const DECISIONS: &str = "docs/decisions/README.md";

pub fn check() -> Vec<String> {
    let run = || {
        let mut found = lock::strangers(&files::read("Cargo.lock")?)?;
        found.extend(problems(&metadata()?, &recorded(&files::read(DECISIONS)?)));
        Ok(found)
    };
    run().unwrap_or_else(|e: String| vec![e])
}

/// Every package of the build, ours and others', as Cargo resolves them.
fn metadata() -> Result<Value, String> {
    let out = Command::new("cargo").args(["metadata", "--locked", "--format-version", "1"]).output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))
}

/// Name and version of each library with a line in the table of decisions: `` | `libm` 0.2.16 | ``.
fn recorded(text: &str) -> BTreeSet<(String, String)> {
    let rows = text.lines().filter(|l| l.trim_start().starts_with('|')).map(documents::cells);
    let mut found = BTreeSet::new();
    for row in rows {
        let [name, version] = row[0].split_whitespace().collect::<Vec<_>>()[..] else { continue };
        // A line without its reason is not a decision.
        if row.len() > 1 && row.iter().all(|cell| !cell.is_empty()) {
            found.insert((name.trim_matches('`').to_owned(), version.to_owned()));
        }
    }
    found
}

fn folder(package: &Value) -> &str {
    let manifest = package["manifest_path"].as_str().unwrap_or_default();
    manifest.strip_suffix("Cargo.toml").unwrap_or_default().trim_end_matches(['/', '\\'])
}

fn is_patched(package: &Value) -> bool {
    format!("{}/", folder(package)).replace('\\', "/").contains(THIRD_PARTY)
}

fn problems(all: &Value, recorded: &BTreeSet<(String, String)>) -> Vec<String> {
    let mut found = BTreeSet::new();
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let packages = all["packages"].as_array().map(Vec::as_slice).unwrap_or_default();
    if packages.is_empty() {
        return vec!["cargo metadata names no packages".into()];
    }
    for p in packages {
        let (name, version) = (text(&p["name"]), text(&p["version"]));
        // A library we patched lies in our repository and is still somebody else's.
        if !p["source"].is_null() || is_patched(p) {
            let license = text(&p["license"]);
            if license.is_empty() {
                found.insert(format!("{name} {version}: names no license"));
            } else if let Err(e) = spdx::allowed(&license) {
                found.insert(format!("{name} {version}: license {license}: {e}"));
            }
            continue;
        }
        for need in p["dependencies"].as_array().into_iter().flatten() {
            if need["source"].is_null() {
                // A patched library by its path. It has the version that its own manifest names.
                let there = packages.iter().find(|p| is_patched(p) && need["path"].as_str().is_some_and(|dir| folder(p) == dir));
                let library = there.map(|p| (text(&p["name"]), text(&p["version"])));
                found.extend(
                    library.filter(|l| !recorded.contains(l)).map(|(n, v)| format!("{n} {v}: no line in {DECISIONS} says why {name} uses this version")),
                );
                continue;
            }
            let (needed, wanted) = (text(&need["name"]), text(&need["req"]));
            match wanted.strip_prefix('=').map(str::trim).filter(|v| v.split('.').count() == 3 && !v.contains(['*', ','])) {
                None => {
                    found.insert(format!("{needed}: {name} asks for version \"{wanted}\". Only an exact one, such as \"=1.2.3\", stays the same everywhere"));
                }
                Some(exact) if !recorded.contains(&(needed.clone(), exact.to_owned())) => {
                    found.insert(format!("{needed} {exact}: no line in {DECISIONS} says why {name} uses this version"));
                }
                Some(_) => {}
            }
        }
    }
    found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_library_needs_a_license_an_exact_version_and_a_reason() {
        let recorded =
            recorded("| Library | License | Why |\n|---|---|---|\n| `good` 1.2.3 | MIT | Fast |\n| `bare` 1.0.0 | MIT | |\n| `old` 1.0.0 | MIT | Small |");
        let ours = |name: &str, req: &str| json!({"packages": [{"name": "us", "version": "1.0.0", "source": null, "dependencies": [{"name": name, "req": req, "source": "registry"}]}]});
        for (name, req, wrong) in
            [("good", "=1.2.3", 0), ("good", "^1.2.3", 1), ("good", "=1.2", 1), ("bare", "=1.0.0", 1), ("old", "=2.0.0", 1), ("new", "=1.0.0", 1)]
        {
            assert_eq!(problems(&ours(name, req), &recorded).len(), wrong, "{name} {req}");
        }
        let theirs = |license: Value| json!({"packages": [{"name": "x", "version": "1.0.0", "source": "registry", "license": license, "dependencies": []}]});
        assert_eq!(problems(&theirs(json!("MIT")), &recorded).len(), 0);
        assert_eq!(problems(&theirs(json!("GPL-3.0")), &recorded).len(), 1);
        assert_eq!(problems(&theirs(Value::Null), &recorded).len(), 1);
    }
}
