//! The rules every crate is built under. The root Cargo.toml and a crate's own may be changed with code, so a copy of the
//! rules is kept here, where they may not.

use proc_macro2::{TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::files;
use crate::syntax::words;

const FILE: &str = "Cargo.toml";
const RULES: &str = r#"
[rust]
unsafe_code = "deny"
unused_must_use = "deny"

[clippy]
too_many_lines = "warn"
cognitive_complexity = "warn"
"#;
/// Rules that code may not switch off for itself, and the groups that hold them. (An unsafe block needs
/// `allow(unsafe_code)`, which shows by itself.)
const KEPT: [&str; 7] = ["too_many_lines", "cognitive_complexity", "all", "pedantic", "nursery", "complexity", "warnings"];
const LEVELS: [&str; 2] = ["allow", "expect"];
/// Clippy takes its thresholds from the nearest of these files. Ours is at the root, and protected.
const SETTINGS: [&str; 2] = ["clippy.toml", ".clippy.toml"];
/// What decides for a folder and those below it which programs `cargo` runs. The guard protects it everywhere else.
/// A file called `.cargo` is a link to such a folder.
const STEERING: [&str; 5] = ["/.cargo/config.toml", "/.cargo/config", "/.cargo", "/rust-toolchain.toml", "/rust-toolchain"];
/// The only package of its name.
const OURS: &str = "xtask/Cargo.toml";

pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

fn problems() -> Result<Vec<String>, String> {
    let read = |path: &str| -> Result<toml::Table, String> { toml::from_str(&files::read(path)?).map_err(|e| format!("{path}: {e}")) };
    let rules: toml::Table = toml::from_str(RULES).map_err(|e| e.to_string())?;
    let root = read(FILE)?;
    let given = root.get("workspace").and_then(|w| w.get("lints")).and_then(toml::Value::as_table);
    let mut found = weaker(&rules, given.unwrap_or(&toml::Table::new()));
    for path in files::below(".").map_err(|e| e.to_string())? {
        if path != SETTINGS[0] && path.rsplit('/').next().is_some_and(|name| SETTINGS.contains(&name)) {
            found.push(format!("{path}: Clippy's settings are the clippy.toml at the root. Delete this one"));
        }
        found.extend(misleads(&path, || read(&path).ok()).map(|why| format!("{path}: {why}")));
    }
    for top in ["crates", "conformance", "xtask"] {
        for path in files::below(top).map_err(|e| format!("{top}: {e}"))? {
            if path.ends_with("/Cargo.toml") {
                let table = read(&path)?;
                let follows = table.get("lints").and_then(|l| l.get("workspace")).and_then(toml::Value::as_bool) == Some(true);
                if !follows && table.contains_key("package") {
                    found.push(format!("{path}: needs [lints] workspace = true"));
                }
            } else if files::extension(&path) == "rs" {
                found.extend(
                    switched_off(&files::read(&path)?).into_iter().map(|line| format!("{path}:{line}: switches off a size limit. Make the function smaller")),
                );
            }
        }
    }
    Ok(found)
}

/// Whether `cargo xtask` could start something else than our checks because of a file, in its folder or one that leads there.
fn misleads(path: &str, manifest: impl Fn() -> Option<toml::Table>) -> Option<&'static str> {
    // A Mac or Windows finds a file in capitals too.
    let low = path.to_ascii_lowercase();
    if low.starts_with(files::THIRD_PARTY) && STEERING.iter().any(|end| low.ends_with(end)) {
        return Some("counts only for a cargo that is started in there, and could give `cargo xtask` another meaning. Delete it from the copy");
    }
    // A manifest that can't be read starts nothing.
    let named = |t: toml::Table| t.get("package").or(t.get("project")).and_then(|p| p.get("name")).and_then(toml::Value::as_str) == Some("xtask");
    (path != OURS && low.rsplit('/').next() == Some("cargo.toml") && manifest().is_some_and(named))
        .then_some("only our checks may be called xtask, or `cargo xtask` could start this instead. Give it another name, or delete it from a copy")
}

/// The workspace may have more rules than the copy, and stricter ones. So a new one goes into Cargo.toml first.
fn weaker(rules: &toml::Table, given: &toml::Table) -> Vec<String> {
    let level = |rule: &toml::Value| {
        let word = rule.get("level").unwrap_or(rule).as_str().unwrap_or_default().to_owned();
        ["allow", "warn", "deny", "forbid"].iter().position(|l| *l == word)
    };
    let mut found = Vec::new();
    for (tool, wanted) in rules.iter().filter_map(|(tool, table)| Some((tool, table.as_table()?))) {
        let given = given.get(tool).and_then(toml::Value::as_table);
        for (name, rule) in wanted {
            if given.and_then(|g| g.get(name)).and_then(level) < level(rule) {
                found.push(format!("{FILE}: the rule {tool}.{name} is weaker than in xtask/src/lints.rs, or missing"));
            }
        }
        let groups = given.into_iter().flatten().filter(|(name, rule)| KEPT.contains(&name.as_str()) && level(rule) == Some(0));
        found.extend(groups.map(|(name, _)| format!("{FILE}: {tool}.{name} switches off a size limit")));
    }
    found
}

fn holds_kept(tokens: &TokenStream) -> bool {
    words(tokens).iter().any(|w| KEPT.contains(&w.as_str()))
}

/// Whether an `allow(...)` or `expect(...)` somewhere in the tokens, as in a `cfg_attr`, holds a kept rule.
fn lowers(tokens: &TokenStream) -> bool {
    let mut after_level = false;
    for token in tokens.clone() {
        if let TokenTree::Group(group) = &token
            && (after_level && holds_kept(&group.stream()) || lowers(&group.stream()))
        {
            return true;
        }
        after_level = matches!(&token, TokenTree::Ident(i) if LEVELS.iter().any(|l| i == l));
    }
    false
}

/// The lines where a file switches off one of the kept rules.
fn switched_off(text: &str) -> Vec<usize> {
    struct Attributes(Vec<usize>);
    impl<'ast> Visit<'ast> for Attributes {
        fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
            let Ok(list) = a.meta.require_list() else { return };
            let here = LEVELS.iter().any(|l| a.path().is_ident(l)) && holds_kept(&list.tokens);
            if here || lowers(&list.tokens) {
                self.0.push(a.span().start().line);
            }
        }
    }
    let mut found = Attributes(Vec::new());
    // A file that can't be read as Rust doesn't build either.
    if let Ok(file) = syn::parse_file(text) {
        found.visit_file(&file);
    }
    found.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_limit_stays_on_however_it_is_switched_off() {
        for (attribute, off) in [
            ("#[allow(clippy::too_many_lines)]", true),
            ("#[expect(\n    clippy::cognitive_complexity,\n    reason = \"x\"\n)]", true),
            ("#[allow(clippy::pedantic)]", true),
            ("#[cfg_attr(test, allow(clippy::all))]", true),
            ("#[allow(unsafe_code)]", false),
            ("#[cfg_attr(all(unix, test), allow(dead_code))]", false),
            ("/// To allow all of it\n#[inline]", false),
        ] {
            assert_eq!(!switched_off(&format!("{attribute}\nfn f() {{}}")).is_empty(), off, "{attribute}");
        }
    }

    #[test]
    fn nothing_else_answers_to_the_name_of_the_checks() {
        for (path, manifest, wrong) in [
            ("tools/Cargo.toml", "[workspace]\n[package]\nname = 'xtask'", true),
            ("tools/Cargo.toml", "[package]\nname = 'xtask'\nworkspace = '../third_party/w'", true),
            ("third_party/w/tools/Cargo.toml", "[package]\nname = 'xtask'", true),
            ("third_party/w/cargo.toml", "[project]\nname = 'xtask'", true),
            ("xtask/Cargo.toml", "[package]\nname = 'xtask'", false),
            ("prototypes/patch/Cargo.toml", "[workspace]\n[package]\nname = 'patch'", false),
            ("third_party/w/Cargo.toml", "[workspace]\nmembers = ['xtask']", false),
            ("third_party/w/templates/Cargo.toml", "name = {{ name }}", false),
            ("third_party/w/.cargo/config.toml", "", true),
            ("third_party/w/.cargo/config", "", true),
            ("third_party/w/.cargo", "", true),
            ("third_party/w/rust-toolchain", "", true),
            ("third_party/w/docs/config.toml", "", false),
            ("third_party/w/.cargo/config_fast_builds.toml", "", false),
        ] {
            assert_eq!(misleads(path, || toml::from_str(manifest).ok()).is_some(), wrong, "{path}: {manifest}");
        }
    }

    #[test]
    fn the_workspace_may_be_stricter_and_never_weaker() {
        let table = |text: &str| toml::from_str::<toml::Table>(text).unwrap();
        let rules = table("[clippy]\ntoo_many_lines = 'warn'");
        for (given, wrong) in [
            ("[clippy]\ntoo_many_lines = 'warn'\ndbg_macro = 'allow'\n[rust]\nx = 'deny'", 0),
            ("[clippy]\ntoo_many_lines = { level = 'deny', priority = 1 }", 0),
            ("[clippy]\ntoo_many_lines = 'allow'", 2),
            ("[clippy]\ntoo_many_lines = 'warn'\npedantic = { level = 'allow', priority = 1 }", 1),
            ("[rust]", 1),
        ] {
            assert_eq!(weaker(&rules, &table(given)).len(), wrong, "{given}");
        }
    }
}
