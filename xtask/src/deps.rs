//! Compares every manifest with the table of who may depend on whom.

use std::process::Command;

use serde_json::Value;

use crate::table::{CAMPAIGN, CORE_LIBRARIES, FOUNDATIONS, MAY_NEED_STD, MAY_RUN_TESTS, NEVER, ONLY, OUTSIDE, PHYSICS, PROGRAMS, SHELL, TESTS};

pub struct Crate {
    pub name: String,
    /// Name, and whether it is one of ours.
    needs: Vec<(String, bool)>,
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
    let packages = all["packages"].as_array().ok_or("cargo metadata names no packages")?;
    let needs = |p: &Value| p["dependencies"].as_array().into_iter().flatten().map(|d| (text(&d["name"]), d["source"].is_null())).collect();
    Ok(packages.iter().map(|p| Crate { name: text(&p["name"]), needs: needs(p) }).collect())
}

/// Core crates that have to build where there is no standard library.
pub fn without_std(crates: &[Crate]) -> Vec<&str> {
    let bare = |c: &&Crate| matches!(place(&c.name), Some((Group::Foundation | Group::Physics, _, base)) if !MAY_NEED_STD.contains(&base));
    crates.iter().filter(bare).map(|c| c.name.as_str()).collect()
}

fn problems(crates: &[Crate]) -> Vec<String> {
    let mut found = Vec::new();
    for c in crates {
        if place(&c.name).is_none() {
            found.push(format!("{}: not in xtask/src/table.rs", c.name));
            continue;
        }
        for (need, ours) in &c.needs {
            if !allowed(&c.name, need, *ours) {
                found.push(format!("{}: may not depend on {need} (docs/tech/01, section 3)", c.name));
            }
        }
    }
    found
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
        problems(&[Crate { name: name.into(), needs: needs.iter().map(|(n, o)| ((*n).into(), *o)).collect() }]).len()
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
            ("helio-math", "helio-time"),
            ("helio-driver", "helio-game"),
            ("helio-game", "conformance-register"),
        ] {
            assert_eq!(found(from, &[(to, true)]), 1, "{from} on {to}");
        }
        assert_eq!(found("sim-orbit", &[("bevy", false)]), 1);
        assert_eq!(found("helio-unheard-of", &[]), 1);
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
