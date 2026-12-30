//! The rules every crate is built under. The root Cargo.toml and a crate's own may be changed with code, so a copy of the
//! rules is kept here, where they may not.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::syntax::words;
use crate::table::MAY_BUILD;
use crate::{deps, files};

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
/// What the core may ask, and with which word. Our checks see it as it is built for a debug run, on Linux, and also without a
/// standard library. Code behind any other question is code that one of them can't see (docs/tech/02, section 14). An attribute
/// that only a debug build has could give a release the standard library.
const ASKING: [(&str, &[&str]); 3] = [("cfg", &["test", "debug_assertions"]), ("cfg_attr", &["test"]), ("cfg_select", &[])];
const UNSEEN: &str = "our checks would not see all of this code. The core may ask only for `test` or `debug_assertions`, each alone, in `cfg`, \
     and for `test` in `cfg_attr`. It takes in code with `mod` alone, without `include!` or a path, and gives none of these names \
     to something else";
const NO_SCRIPT: &str = "a crate of the core has no build script, because our checks would not see what it works out";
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
                if let Some(name) = core_crate(&path) {
                    found.extend(elsewhere(name, &table).map(|why| format!("{path}: {why}")));
                }
            } else if core_crate(&path).is_some_and(|name| path == format!("crates/{name}/build.rs") && !MAY_BUILD.contains(&name)) {
                found.push(format!("{path}: {NO_SCRIPT}"));
            } else if files::extension(&path) == "rs" {
                let text = files::read(&path)?;
                found.extend(switched_off(&text).into_iter().map(|line| format!("{path}:{line}: switches off a size limit. Make the function smaller")));
                if is_code_of_the_core(&path) {
                    found.extend(hidden(&text).into_iter().map(|line| format!("{path}:{line}: {UNSEEN}")));
                }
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

/// The crate of the core that a file of our repository belongs to.
fn core_crate(path: &str) -> Option<&str> {
    path.strip_prefix("crates/")?.split('/').next().filter(|name| deps::is_core(name))
}

/// Such as `crates/helio-math/src/lib.rs`. A crate's own tests in a folder beside `src` may do as they like.
fn is_code_of_the_core(path: &str) -> bool {
    core_crate(path).is_some() && path.split('/').nth(2) == Some("src")
}

/// What the manifest of a crate of the core may not say, because `src/lib.rs` and what it names with `mod` is all that we look at.
fn elsewhere(name: &str, manifest: &toml::Table) -> impl Iterator<Item = &'static str> {
    let builds = manifest.get("package").and_then(|package| package.get("build")).is_some_and(|build| build.as_bool() != Some(false));
    let library = manifest.contains_key("lib").then_some("a crate of the core has no [lib]. It is an ordinary library that starts at src/lib.rs");
    let script = (builds && !MAY_BUILD.contains(&name)).then_some(NO_SCRIPT);
    library.into_iter().chain(script)
}

/// The lines where code asks for something else than `ASKING` allows, in an attribute, in `cfg!` or in a macro, or takes in code
/// from another file than `mod` does. So does a line that uses one of these names in another way, as in `use core::cfg as ask`.
fn hidden(text: &str) -> Vec<usize> {
    /// `gives` says that the tokens are an attribute or what a function or a macro is given, and no block of code.
    fn look(tokens: TokenStream, gives: bool, lines: &mut Vec<usize>) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        let is = |at: usize, sign: char| matches!(tokens.get(at), Some(TokenTree::Punct(one)) if one.as_char() == sign);
        for (at, token) in tokens.iter().enumerate() {
            let is_set = is(at + 1, '=') && !is(at + 2, '=') && !is(at + 2, '>');
            let wrong = match token {
                TokenTree::Group(group) => {
                    let is_called = at > 0 && is(at - 1, '!');
                    look(group.stream(), is_called || group.delimiter() != Delimiter::Brace, lines);
                    // `#[$name = ...]` could be a path too.
                    group.delimiter() == Delimiter::Bracket && is_named_by_a_macro(&group.stream())
                }
                // `r#cfg` is the same name.
                TokenTree::Ident(name) => match name.to_string().trim_start_matches("r#") {
                    "include" => true,
                    "path" => gives && is_set,
                    name => {
                        let next = tokens.get(at + 1 + usize::from(is(at + 1, '!')));
                        ASKING.iter().any(|(asking, asked)| *asking == name && !next.is_some_and(|next| is_one(next, asked)))
                    }
                },
                _ => false,
            };
            if wrong {
                lines.push(token.span().start().line);
            }
        }
    }
    fn is_named_by_a_macro(attribute: &TokenStream) -> bool {
        let signs = attribute.clone().into_iter().take(4).map(|token| if let TokenTree::Punct(sign) = token { sign.as_char() } else { ' ' });
        matches!(signs.collect::<Vec<_>>()[..], ['$', ' ', '=', next] if next != '=')
    }
    fn is_one(token: &TokenTree, asked: &[&str]) -> bool {
        matches!(token, TokenTree::Group(group) if asked.contains(&group.stream().to_string().split(',').next().unwrap_or_default().trim()))
    }
    let mut lines = Vec::new();
    // A file that can't be read as Rust doesn't build either.
    if let Ok(tokens) = text.parse() {
        look(tokens, false, &mut lines);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_core_has_no_code_that_a_check_can_not_see() {
        for (code, is_hidden) in [
            ("#[cfg(test)]\nmod tests {}", false),
            ("fn f() {\n    #[cfg(debug_assertions)]\n    g();\n}", false),
            ("#[cfg_attr(test, derive(Debug))]\nstruct S;", false),
            ("/// #[cfg(windows)]\nconst S: &str = \"cfg(windows)\";", false),
            ("#[cfg(not(test))]\nfn f() {}", true),
            ("#[cfg(not(debug_assertions))]\nfn f() {}", true),
            ("#[cfg(not(clippy))]\nfn f() {}", true),
            ("#[cfg(any(test, windows))]\nfn f() {}", true),
            ("#[cfg(feature = \"std\")]\nextern crate std;", true),
            ("#[cfg_attr(windows, allow(dead_code))]\nfn f() {}", true),
            ("fn f() -> bool {\n    cfg!(target_os = \"none\")\n}", true),
            ("macro_rules! m {\n    () => {\n        #[cfg(unix)]\n        fn f() {}\n    };\n}", true),
            ("#![cfg(unix)]", true),
            ("cfg_select! {\n    unix => {}\n    _ => {}\n}", true),
            ("use core::cfg as ask;", true),
            ("#[cfg(any(test, debug_assertions))]\nfn f() {}", true),
            ("#[r#cfg(unix)]\nfn f() {}", true),
            ("#![cfg_attr(debug_assertions, no_std)]", true),
            ("#[path = \"../more/x.rs\"]\nmod x;", true),
            ("include!(\"x.inc\");", true),
            ("use core::include as more;", true),
            ("static DATA: &[u8] = include_bytes!(\"../tables/x.bin\");", false),
            ("fn f(mut path: &str) {\n    path = \"x\";\n}", false),
            ("fn f(path: &str) -> [bool; 2] {\n    [path == \"x\", path == \"y\"]\n}", false),
            ("at!(path = \"../more/x.rs\");", true),
            ("at! { mod x, path = \"../more/x.rs\" }", true),
            ("macro_rules! at {\n    ($name:ident, $file:literal) => {\n        #[$name = $file]\n        mod x;\n    };\n}", true),
            ("macro_rules! at {\n    ($(#[$note:meta])* $x:expr) => {\n        $(#[$note])*\n        const X: [u8; 2] = [$x, 1];\n    };\n}", false),
        ] {
            assert_eq!(!hidden(code).is_empty(), is_hidden, "{code}");
        }
        for (path, is_core) in [
            ("crates/helio-math/src/lib.rs", true),
            ("crates/helio-belief-why/src/deep/tests/mod.rs", true),
            ("crates/helio-math/tests/own.rs", false),
            ("crates/helio-core/build.rs", false),
            ("crates/helio-render/src/lib.rs", false),
            ("xtask/src/lints.rs", false),
        ] {
            assert_eq!(is_code_of_the_core(path), is_core, "{path}");
        }
        for (name, manifest, wrong) in [
            ("helio-math", "[package]\nname = 'helio-math'\nbuild = false", 0),
            ("helio-math", "[package]\nbuild = 'more/build.rs'", 1),
            ("helio-core", "[package]\nbuild = 'build.rs'", 0),
            ("helio-math", "[lib]\npath = 'more/lib.rs'", 1),
            ("helio-math", "[lib]\nproc-macro = true\n[package]\nbuild = 'build.rs'", 2),
        ] {
            assert_eq!(elsewhere(name, &toml::from_str(manifest).unwrap()).count(), wrong, "{name}: {manifest}");
        }
    }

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
