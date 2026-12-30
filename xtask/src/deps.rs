//! Compares every manifest with the table of who may depend on whom.

use std::process::Command;

use serde_json::Value;

use crate::table::{CAMPAIGN, CHECKER, CORE_LIBRARIES, FOUNDATIONS, MAY_NEED_STD, MAY_RUN_TESTS, NEVER, ONLY, OUTSIDE, PHYSICS, PROGRAMS, SHELL, TESTS};

pub struct Crate {
    pub name: String,
    /// The folder it stands in, from the root of the repository.
    folder: String,
    needs: Vec<Need>,
    /// Whether its manifest says that its tests take too long for `verify`.
    pub slow: bool,
}

struct Need {
    name: String,
    ours: bool,
    /// Only the crate's own tests need it, so it doesn't come along with the crate.
    for_tests: bool,
    /// The folder that the manifest names, if any.
    folder: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Group {
    Foundation,
    Physics,
    Campaign,
    Outside,
    Shell,
    Program,
    Tests,
}

const GROUPS: [(Group, &[&str]); 7] = [
    (Group::Foundation, FOUNDATIONS),
    (Group::Physics, PHYSICS),
    (Group::Campaign, CAMPAIGN),
    (Group::Outside, OUTSIDE),
    (Group::Shell, SHELL),
    (Group::Program, PROGRAMS),
    (Group::Tests, TESTS),
];

pub fn check() -> Vec<String> {
    match read() {
        Ok(crates) => problems(&crates),
        Err(e) => vec![e],
    }
}

/// Our crates as Cargo reads their manifests.
pub fn read() -> Result<Vec<Crate>, String> {
    let out = Command::new("cargo").args(["metadata", "--no-deps", "--format-version", "1"]).output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let all: Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let root = text(&all["workspace_root"]);
    let from_root = |path: &str| path.strip_prefix(&root).unwrap_or(path).trim_start_matches(['/', '\\']).replace('\\', "/");
    let packages = all["packages"].as_array().ok_or("cargo metadata names no packages")?;
    let need =
        |d: &Value| Need { name: text(&d["name"]), ours: d["source"].is_null(), for_tests: d["kind"] == "dev", folder: d["path"].as_str().map(from_root) };
    let one = |p: &Value| Crate {
        name: text(&p["name"]),
        folder: from_root(&text(&p["manifest_path"])).trim_end_matches("/Cargo.toml").to_owned(),
        needs: p["dependencies"].as_array().into_iter().flatten().map(need).collect(),
        slow: p["metadata"]["conformance"]["slow"] == true,
    };
    Ok(packages.iter().map(one).collect())
}

/// The simulation itself: foundations, physics and campaign.
pub fn core(crates: &[Crate]) -> impl Iterator<Item = &str> {
    crates.iter().map(|c| c.name.as_str()).filter(|name| is_core(name))
}

pub fn is_core(name: &str) -> bool {
    matches!(place(name), Some((Group::Foundation | Group::Physics | Group::Campaign, ..)))
}

/// Core crates that have to build where there is no standard library.
pub fn without_std(crates: &[Crate]) -> impl Iterator<Item = &str> {
    core(crates).filter(|name| place(name).is_some_and(|(_, _, base)| !MAY_NEED_STD.contains(&base)))
}

fn problems(crates: &[Crate]) -> Vec<String> {
    let mut found = Vec::new();
    for c in crates {
        if place(&c.name).is_none() {
            found.push(format!("{}: not in xtask/src/table.rs", c.name));
            continue;
        }
        if c.folder != home(&c.name) {
            found.push(format!("{}: stands in {} and belongs in {}", c.name, c.folder, home(&c.name)));
        }
        for need in &c.needs {
            if !allowed(&c.name, &need.name, need.ours) {
                found.push(format!("{}: may not depend on {} (docs/tech/01, section 3)", c.name, need.name));
            }
            if let Some(folder) = need.folder.as_ref().filter(|folder| **folder != home(&need.name)) {
                found.push(format!("{}: takes {} from {folder}, and that belongs in {}", c.name, need.name, home(&need.name)));
            }
            found.extend(brought(crates, &c.name, &need.name));
        }
    }
    found
}

/// What a crate must never know, if it comes along with one that the crate may need. That one could hand it on. A crate that only its
/// own tests need counts too, as it does when they need such a crate itself.
fn brought(crates: &[Crate], from: &str, need: &str) -> Vec<String> {
    let never = place(from).and_then(|(_, _, base)| NEVER.iter().find(|(name, _)| *name == base)).map_or(&[][..], |(_, never)| never);
    let mut seen = vec![need];
    let mut next = 0;
    while let Some(name) = seen.get(next) {
        let more = crates.iter().filter(|c| c.name == **name).flat_map(|c| &c.needs).filter(|n| n.ours && !n.for_tests).map(|n| n.name.as_str());
        let more: Vec<&str> = more.filter(|name| !seen.contains(name)).collect();
        seen.extend(more);
        next += 1;
    }
    let is_never = |name: &&&str| place(name).is_some_and(|(_, _, base)| never.contains(&base));
    seen[1..].iter().filter(is_never).map(|name| format!("{from}: may not depend on {name}, which comes with {need} (docs/tech/03, section 2)")).collect()
}

/// The folder of a crate of ours.
fn home(name: &str) -> String {
    if name == CHECKER.0 {
        return name.into();
    };
    name.strip_prefix("conformance-").map_or_else(|| format!("crates/{name}"), |folder| format!("conformance/{folder}"))
}

/// Group, order in it, and the crate's name in the table. `helio-render-plume` is a part of `helio-render`
/// and follows its rules.
fn place(name: &str) -> Option<(Group, usize, &'static str)> {
    let is = |base: &str| name.strip_prefix(base).is_some_and(|rest| rest.is_empty() || rest.starts_with('-'));
    let rows = GROUPS.iter().flat_map(|(group, names)| names.iter().enumerate().map(move |(i, base)| (*group, i, *base)));
    // `helio` is a program, not the family every crate belongs to.
    rows.filter(|(_, _, base)| if *base == "helio" { name == "helio" } else { is(base) }).max_by_key(|(_, _, base)| base.len())
}

fn allowed(from: &str, to: &str, ours: bool) -> bool {
    let Some((group, order, base)) = place(from) else { return false };
    if !ours {
        return group > Group::Campaign || CORE_LIBRARIES.contains(&to);
    }
    if from == CHECKER.0 || from == CHECKER.1 {
        return (from, to) == CHECKER;
    }
    let Some((to_group, to_order, to_base)) = place(to) else { return false };
    if base == to_base || to_group == Group::Tests && MAY_RUN_TESTS.contains(&base) {
        return true;
    }
    if let Some((_, only)) = ONLY.iter().find(|(name, _)| *name == base) {
        return to_group == Group::Foundation || only.contains(&to_base);
    }
    if NEVER.iter().any(|(name, never)| *name == base && never.contains(&to_base)) {
        return false;
    }
    match group {
        Group::Physics => to_group < group,
        Group::Program => to_group < group,
        _ => (to_group, to_order) < (group, order),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(name: &str, needs: &[(&str, bool)]) -> usize {
        let needs = needs.iter().map(|(name, ours)| Need { name: (*name).into(), ours: *ours, for_tests: false, folder: ours.then(|| home(name)) });
        problems(&[Crate { name: name.into(), folder: home(name), needs: needs.collect(), slow: false }]).len()
    }

    /// The four dependencies ARC-02 names, and their neighbors.
    #[test]
    fn refuses_what_the_design_forbids() {
        for (from, to) in [
            ("sim-orbit", "sim-propulsion"),
            ("helio-core", "helio-render"),
            ("helio-ui", "helio-seen"),
            ("helio-ui-console", "helio-seen"),
            ("helio-render", "helio-command"),
            ("helio-render-plume", "helio-core"),
            ("helio-tiles", "helio-core"),
            ("helio-tiles", "helio-command"),
            ("helio-view", "helio-command"),
            ("helio-seen", "helio-command"),
            ("helio-view-example", "helio-command"),
            ("helio-math", "helio-time"),
            ("helio-driver", "helio-game"),
            ("helio-game", "conformance-register"),
            ("xtask", "helio-units"),
            ("conformance-register", "helio-units"),
            ("xtask", "conformance-rules"),
            // A tool, and no part of `helio-content`.
            ("helio-content", "helio-content-tiles"),
            ("helio-core", "helio-content-tiles"),
            ("helio-driver", "helio-content-tiles"),
            ("helio-ui", "helio-content-tiles"),
            ("helio-game", "helio-content-tiles"),
        ] {
            assert_eq!(found(from, &[(to, true)]), 1, "{from} on {to}");
        }
        assert_eq!(found("sim-orbit", &[("bevy", false)]), 1);
        assert_eq!(found("helio-unheard-of", &[]), 1);
        let taken = Need { name: "conformance-register".into(), ours: true, for_tests: false, folder: Some("crates/helio-units".into()) };
        assert_eq!(problems(&[Crate { name: "xtask".into(), folder: "crates/helper".into(), needs: vec![taken], slow: false }]).len(), 2);
    }

    #[test]
    fn finds_what_comes_with_another_crate() {
        let one = |name: &str, needs: &[(&str, bool)]| {
            let need = |(name, for_tests): &(&str, bool)| Need { name: (*name).into(), ours: true, for_tests: *for_tests, folder: Some(home(name)) };
            Crate { name: name.into(), folder: home(name), needs: needs.iter().map(need).collect(), slow: false }
        };
        let procedure = |for_tests| one("helio-procedure", &[("helio-command", for_tests)]);
        let belief = || one("helio-belief", &[("helio-procedure", false)]);
        for (crates, wrong) in [
            (vec![one("helio-view", &[("helio-belief", false)]), belief(), procedure(false)], 1),
            (vec![one("helio-view-example", &[("helio-procedure", false)]), procedure(false)], 1),
            (vec![one("helio-view", &[("helio-belief", false)]), belief(), procedure(true)], 0),
            (vec![one("helio-ui", &[("helio-procedure", false)]), procedure(false)], 0),
        ] {
            assert_eq!(problems(&crates).len(), wrong, "{:?}", problems(&crates));
        }
    }

    #[test]
    fn allows_what_the_design_allows() {
        for (from, to) in [
            ("helio-core", "sim-propulsion"),
            ("helio-ui-console", "helio-ui"),
            ("helio-ui-console", "helio-command"),
            ("helio-render", "helio-seen"),
            ("helio-render", "helio-render-plume"),
            ("helio-audio", "helio-packets"),
            ("helio-driver", "helio-core"),
            ("helio-shot", "helio-render"),
            ("helio", "helio-core"),
            ("helio-content-tiles", "helio-terrain"),
            ("xtask", "conformance-register"),
            ("conformance-rules", "conformance-register"),
            ("conformance-ground", "sim-orbit"),
        ] {
            assert_eq!(found(from, &[(to, true)]), 0, "{from} on {to}");
        }
        assert_eq!(found("helio-math", &[("libm", false)]), 0);
        assert_eq!(found("helio-render", &[("wgpu", false)]), 0);
    }
}
