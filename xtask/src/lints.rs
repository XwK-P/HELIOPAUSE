//! The rules every crate is built under. The root Cargo.toml and a crate's own may be changed with code, so a copy of the
//! rules is kept here, where they may not.

use crate::files;

const FILE: &str = "Cargo.toml";
const RULES: &str = r#"
[rust]
unsafe_code = "deny"
unused_must_use = "deny"

[clippy]
too_many_lines = "warn"
cognitive_complexity = "warn"

[cargo]
unused_workspace_dependencies = "allow"
"#;
/// Rules that code may not switch off for itself. (An unsafe block needs `allow(unsafe_code)`, which shows by itself.)
const KEPT: [&str; 2] = ["too_many_lines", "cognitive_complexity"];

pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let read = |path: &str| -> Result<toml::Table, String> { toml::from_str(&files::read(path)?).map_err(|e| format!("{path}: {e}")) };
    let rules: toml::Table = toml::from_str(RULES).map_err(|e| e.to_string())?;
    let mut found = Vec::new();
    if read(FILE)?.get("workspace").and_then(|w| w.get("lints")).and_then(toml::Value::as_table) != Some(&rules) {
        found.push(format!("{FILE}: [workspace.lints] differs from the copy in xtask/src/lints.rs, which is the rule"));
    }
    for top in ["crates", "conformance", "xtask"] {
        for path in files::below(top).map_err(|e| format!("{top}: {e}"))? {
            if path.ends_with("/Cargo.toml") {
                let table = read(&path)?;
                let follows = table.get("lints").and_then(|l| l.get("workspace")).and_then(toml::Value::as_bool) == Some(true);
                if !follows && table.contains_key("package") {
                    found.push(format!("{path}: needs [lints] workspace = true"));
                }
            } else if files::extension(&path) == "rs" && path != "xtask/src/lints.rs" {
                let text = files::read(&path)?;
                let off = text.lines().enumerate().filter(|(_, l)| l.contains("allow(") && KEPT.iter().any(|k| l.contains(k)));
                found.extend(off.map(|(i, _)| format!("{path}:{}: switches off a size limit. Make the function smaller", i + 1)));
            }
        }
    }
    Ok(found)
}
