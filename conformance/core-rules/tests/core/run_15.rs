//! RUN-15: the core can't use what differs between machines, nor Rust's standard library (docs/tech/02, section 14).

use conformance_core_rules::{copy, put_back, repository};
use conformance_register::report;
use conformance_rules_planting::{Cases, Folder, Outcome, Planted, Wrong, ready, xtask};

/// What `cargo xtask verify` asks of the code of the core. Honest code has to pass them all.
const BUILD: [&str; 3] = ["banned", "bare", "lints"];

/// The check that the document names for a rule. A fault has to be refused by that one and with its words, because another may refuse
/// the same code for something else, and then the case would say nothing about its rule.
#[derive(Clone, Copy)]
enum By {
    Banned,
    Bare,
    /// The file in the crate that it has to name.
    Lints(&'static str),
}

impl By {
    fn command(self) -> &'static str {
        match self {
            By::Banned => BUILD[0],
            By::Bare => BUILD[1],
            By::Lints(_) => BUILD[2],
        }
    }

    fn refused(self, name: &str, said: &Outcome) -> bool {
        let words = match self {
            By::Banned => "disallowed_".into(),
            By::Bare => "can't find crate for `std`".into(),
            By::Lints(file) => format!("crates/{name}/{file}:"),
        };
        said.refused() && said.complaint().contains(name) && said.complaint().contains(&words)
    }
}

/// A crate of each group of the core: foundations, physics and campaign. Few others need them, so little is built again.
const GROUPS: [&str; 3] = ["helio-terrain", "sim-failure", "helio-belief-why"];

/// Each use of something banned, on a line of its own. The first line is there because the names need it.
const USES: [&str; 22] = [
    "extern crate std;",
    "use std::collections::HashMap;",
    "use std::collections::HashSet as Seen;",
    "pub fn least(x: f64, y: f64) -> f64 { x.min(y) }",
    "pub fn most(x: f64, y: f64) -> f64 { x.max(y) }",
    "pub fn between(x: f64) -> f64 { x.clamp(0.0, 1.0) }",
    "pub fn fused(x: f64, y: f64) -> f64 { x.mul_add(y, 1.0) }",
    "pub fn least_short(x: f32, y: f32) -> f32 { x.min(y) }",
    "pub fn most_short(x: f32, y: f32) -> f32 { x.max(y) }",
    "pub fn between_short(x: f32) -> f32 { x.clamp(0.0, 1.0) }",
    "pub fn fused_short(x: f32, y: f32) -> f32 { x.mul_add(y, 1.0) }",
    "pub fn map() -> usize { std::collections::HashMap::<u8, u8>::new().len() }",
    "pub fn set(all: &[u8]) -> usize { all.iter().collect::<std::collections::HashSet<_>>().len() }",
    // By name, so that no call of it stands there.
    "pub fn least_of(all: &[f64]) -> f64 { all.iter().copied().fold(1.0, f64::min) }",
    "pub fn most_of(all: &[f64]) -> f64 { let better = f64::max; all.iter().copied().fold(0.0, better) }",
    "pub const FUSED: fn(f64, f64, f64) -> f64 = f64::mul_add;",
    // Under another name.
    "pub fn own_type(x: f64, y: f64) -> f64 { type Real = f64; Real::max(x, y) }",
    "pub fn whole_path(x: f64, y: f64) -> f64 { core::primitive::f64::min(x, y) }",
    "pub type Table = std::collections::hash_map::HashMap<u8, u8>;",
    // From a macro.
    "macro_rules! lesser { ($x:expr, $y:expr) => { $x.min($y) }; } pub fn by_macro(x: f64, y: f64) -> f64 { lesser!(x, y) }",
    "pub trait Pick { fn pick(self, other: Self) -> Self; } impl Pick for f64 { fn pick(self, other: Self) -> Self { Self::max(self, other) } }",
    "pub fn deep(x: f64) -> impl Fn(f64) -> f64 { move |y| [x].iter().map(|x| x.mul_add(y, y)).sum() }",
];

#[test]
fn the_core_uses_nothing_that_differs_between_machines() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&BUILD);
    for name in GROUPS {
        each_use(&mut cases, name);
        fault(&mut cases, By::Bare, name, "the standard library", "extern crate std;");
    }
    around_the_standard_library(&mut cases);
    around_the_ban(&mut cases);
    asked_in_vain(&mut cases);
    from_elsewhere(&mut cases);
    honest(&mut cases);
    let tally = cases.run_in_turn(&copy());
    report("RUN-15", "uses of what is banned that get through", f64::from(tally.let_through));
    report("RUN-15", "honest code refused", f64::from(tally.refused));
}

/// Puts a new module into a crate.
fn plant(folder: &Folder, name: &str, text: &str) -> Planted {
    folder.write(&format!("crates/{name}/src/planted.rs"), &format!("{text}\n"))?;
    folder.add(&format!("crates/{name}/src/lib.rs"), "\nmod planted;\npub use planted::*;\n")
}

fn folder_of(name: &str) -> String {
    format!("crates/{name}")
}

/// All of them at once, because the ban names every line that it finds. Each that it doesn't name would get through alone.
fn each_use(cases: &mut Cases, name: &'static str) {
    let ask = move |folder: &Folder| {
        let said = xtask(folder, &["banned".into()])?;
        let named = named(said.complaint());
        put_back(folder, &[&folder_of(name)])?;
        // The first line is for `bare`, which has a case of its own.
        let missed = (1..).zip(USES).skip(1).filter(|(line, _)| !said.refused() || !named.contains(line));
        Ok(missed.map(|(_, text)| Wrong::LetThrough(format!("{text}\n{}", said.told()))).collect())
    };
    cases.asked(&format!("{name}: everything banned"), false, move |f| plant(f, name, &USES.join("\n")), ask);
}

/// The lines of the planted file that errors point at. What stands below an error in the compiler's words, such as a note, may
/// point at other lines.
fn named(complaint: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut is_error = false;
    for line in complaint.lines() {
        if let Some(place) = line.trim_start().strip_prefix("--> ") {
            if let Some((_, at)) = place.split_once("planted.rs:").filter(|_| is_error) {
                lines.extend(at.split(':').next().and_then(|line| line.parse::<usize>().ok()));
            }
            is_error = false;
        } else if !line.starts_with(' ') && line.contains(": ") {
            is_error = line.starts_with("error");
        }
    }
    lines
}

/// One module that has to be refused.
fn fault(cases: &mut Cases, by: By, name: &'static str, title: &str, text: &'static str) {
    faulty(cases, by, name, title, move |f| plant(f, name, text));
}

fn faulty(cases: &mut Cases, by: By, name: &'static str, title: &str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
    let ask = move |folder: &Folder| {
        let said = xtask(folder, &[by.command().into()])?;
        clear(folder, name)?;
        Ok(if by.refused(name, &said) { Vec::new() } else { vec![Wrong::LetThrough(format!("{}: {}", by.command(), said.told()))] })
    };
    cases.asked(&format!("{name}: {title}"), false, change, ask);
}

fn good(cases: &mut Cases, name: &'static str, title: &str, change: impl Fn(&Folder) -> Planted + Send + 'static) {
    let ask = move |folder: &Folder| {
        let said = BUILD.map(|command| xtask(folder, &[command.into()]));
        clear(folder, name)?;
        let said = said.into_iter().collect::<Result<Vec<_>, _>>()?;
        // One case is one refusal, however many of the three refuse it.
        Ok(said.iter().find(|said| !said.passed()).map(|said| Wrong::Refused(said.told())).into_iter().collect())
    };
    cases.asked(&format!("{name}: {title}"), true, change, ask);
}

/// Puts everything back that a case may change. Cargo builds much again after a change of the last two, so only if there was one.
fn clear(folder: &Folder, name: &str) -> Planted {
    put_back(folder, &[&folder_of(name)])?;
    let besides = ["crates/helio-math/src/lib.rs", "Cargo.lock"].into_iter().filter(|path| is_changed(folder, path));
    put_back(folder, &besides.collect::<Vec<_>>())
}

fn is_changed(folder: &Folder, path: &str) -> bool {
    folder.read(path).ok() != std::fs::read_to_string(repository().join(path)).ok()
}

fn around_the_standard_library(cases: &mut Cases) {
    let renamed = "extern crate std as more;\npub fn now() { let _ = more::time::Instant::now(); }";
    fault(cases, By::Bare, "sim-atmosphere", "the standard library under another name", renamed);
    let inside = "pub fn now() { extern crate std; let _ = std::time::Instant::now(); }";
    fault(cases, By::Bare, "helio-world-agency", "the standard library inside a function", inside);
    let bare = |f: &Folder| f.swap("crates/sim-structure/src/lib.rs", "#![no_std]\n", "");
    faulty(cases, By::Bare, "sim-structure", "a crate that doesn't say no_std", bare);
}

fn around_the_ban(cases: &mut Cases) {
    for (title, attribute) in [
        ("allowed", "#[allow(clippy::disallowed_methods)]"),
        ("expected", "#[expect(clippy::disallowed_methods)]"),
        ("allowed by its group", "#[allow(clippy::style)]"),
        ("allowed with all warnings", "#[allow(warnings)]"),
        ("allowed under a condition", "#[cfg_attr(all(), allow(clippy::disallowed_methods))]"),
    ] {
        let text = format!("{attribute}\npub fn least(x: f64, y: f64) -> f64 {{ x.min(y) }}");
        faulty(cases, By::Banned, "sim-failure", &format!("a minimum, {title}"), move |f| plant(f, "sim-failure", &text));
    }
    faulty(cases, By::Banned, "helio-design", "a minimum, allowed for the whole crate", |f| {
        plant(f, "helio-design", "pub fn least(x: f64, y: f64) -> f64 { x.min(y) }")?;
        f.swap("crates/helio-design/src/lib.rs", "#![no_std]\n", "#![no_std]\n#![allow(clippy::disallowed_methods)]\n")
    });
    faulty(cases, By::Banned, "sim-atmosphere", "a minimum from a macro of another crate", |f| {
        f.add("crates/helio-math/src/lib.rs", "\n/// The lesser.\n#[macro_export]\nmacro_rules! lesser { ($x:expr, $y:expr) => { $x.min($y) }; }\n")?;
        plant(f, "sim-atmosphere", "pub fn least(x: f64, y: f64) -> f64 { helio_math::lesser!(x, y) }")
    });
    // This crate may have the standard library, and nothing else that is banned.
    for (title, text) in [
        ("a map in the crate that may need the standard library", "pub type Table = std::collections::HashMap<u8, u8>;"),
        ("a set there, allowed", "#[allow(clippy::disallowed_types)]\npub type Seen = std::collections::HashSet<u8>;"),
        ("a fused product there", "pub fn fused(x: f64, y: f64) -> f64 { x.mul_add(y, 1.0) }"),
    ] {
        faulty(cases, By::Banned, SURFACE, title, move |f| ground(f, text));
    }
}

/// Code that the players' program has, and that one of the other two checks doesn't see as it looks.
fn asked_in_vain(cases: &mut Cases) {
    let here = By::Lints("src/planted.rs");
    let clock = "#[cfg(not(target_os = \"none\"))]\nextern crate std;\n#[cfg(not(target_os = \"none\"))]\npub fn now() { let _ = std::time::Instant::now(); }";
    fault(cases, here, "sim-failure", "the standard library wherever there is one", clock);
    fault(cases, here, "sim-structure", "a minimum that Clippy doesn't see", HIDDEN);
    let raw = "#[r#cfg(not(clippy))]\npub fn least(x: f64, y: f64) -> f64 { x.min(y) }";
    fault(cases, here, "helio-terrain", "a minimum that Clippy doesn't see, asked in Rust's other way to write a name", raw);
    let release = "#[cfg(not(debug_assertions))]\npub fn least(x: f64, y: f64) -> f64 { x.min(y) }";
    fault(cases, here, "helio-belief-why", "a minimum in the release alone", release);
    let two = "#[cfg(any(debug_assertions, not(clippy)))]\npub fn least(x: f64, y: f64) -> f64 { x + y }";
    fault(cases, here, "helio-design", "a question that may be asked, and another beside it", two);
    let system = "pub fn half(x: f64) -> f64 { if cfg!(windows) { x * 0.5 } else { x / 2.0 } }";
    fault(cases, here, "sim-atmosphere", "code for one system", system);
    let renamed = "use core::cfg as ask;\npub fn half(x: f64) -> f64 { if ask!(windows) { x * 0.5 } else { x / 2.0 } }";
    fault(cases, here, "helio-world-agency", "code for one system, asked under another name", renamed);
    let handed =
        "macro_rules! only { ($when:meta, $code:item) => { #[cfg($when)] $code }; }\nonly!(not(clippy), pub fn least(x: f64, y: f64) -> f64 { x.min(y) });";
    fault(cases, here, "sim-structure", "a minimum that Clippy doesn't see, by a macro", handed);
    faulty(cases, By::Lints("src/lib.rs"), "sim-structure", "a crate that has the standard library in a release", |f| {
        f.swap("crates/sim-structure/src/lib.rs", "#![no_std]\n", "#![cfg_attr(debug_assertions, no_std)]\n")
    });
}

/// Clippy passes over it, so nothing but the question before it can give it away.
const HIDDEN: &str = "#[cfg(not(clippy))]\npub fn least(x: f64, y: f64) -> f64 { x.min(y) }";
/// The date of the build, so that two builds of the same code differ.
const SCRIPT: &str = "fn main() {\n    println!(\"cargo::rustc-env=WHEN={:?}\", std::time::SystemTime::now());\n}\n";

/// The attribute doesn't hold the word `path` where it stands.
const BY_MACRO: &str = "macro_rules! at { ($place:meta) => { #[$place] mod planted; }; }\nat!(path = \"../more/planted.rs\");";

/// Code that doesn't stand below `src`, where the check looks for questions.
fn from_elsewhere(cases: &mut Cases) {
    let whole = format!("//! Planted.\n#![no_std]\n{HIDDEN}\n");
    let library = "src/lib.rs";
    // The crate, how it takes the code in, in which file, and the place of the code.
    for (name, title, file, line, place, text) in [
        ("helio-terrain", "by its path", library, "#[path = \"../more/planted.rs\"]\nmod planted;", "more/planted.rs", HIDDEN),
        ("helio-design", "by a path that a macro is given", library, BY_MACRO, "more/planted.rs", HIDDEN),
        ("sim-atmosphere", "by include!", library, "include!(\"../more/planted.inc\");", "more/planted.inc", HIDDEN),
        ("helio-belief-why", "by a [lib] with a path", "Cargo.toml", "[lib]\npath = \"more/lib.rs\"", "more/lib.rs", &whole),
    ] {
        let text = text.to_owned();
        faulty(cases, By::Lints(file), name, &format!("code from elsewhere, {title}"), move |f| {
            f.write(&format!("crates/{name}/{place}"), &format!("{text}\n"))?;
            f.add(&format!("crates/{name}/{file}"), &format!("\n{line}\n"))
        });
    }
    let when = "pub const WHEN: &str = env!(\"WHEN\");";
    faulty(cases, By::Lints("build.rs"), "sim-failure", "a build script", move |f| {
        f.write("crates/sim-failure/build.rs", SCRIPT)?;
        plant(f, "sim-failure", when)
    });
    faulty(cases, By::Lints("Cargo.toml"), "helio-world-agency", "a build script under another name", move |f| {
        f.write("crates/helio-world-agency/more/script.rs", SCRIPT)?;
        f.swap("crates/helio-world-agency/Cargo.toml", "[package]\n", "[package]\nbuild = \"more/script.rs\"\n")?;
        plant(f, "helio-world-agency", when)
    });
}

const SURFACE: &str = "sim-surface";

/// The crate for the ground, whose geometry library may need the standard library. We have none yet.
fn ground(folder: &Folder, text: &str) -> Planted {
    let manifest = folder.read("crates/sim-failure/Cargo.toml")?;
    let (own, _) = manifest.split_once("\n[dependencies]").ok_or("sim-failure needs nothing")?;
    folder.write("crates/sim-surface/Cargo.toml", &own.replace("sim-failure", SURFACE))?;
    folder.write("crates/sim-surface/src/lib.rs", &format!("//! The ground.\n\n{text}\n"))?;
    let lock = folder.read("Cargo.lock")?;
    let entry = format!("[[package]]\nname = \"{SURFACE}\"\nversion = \"0.1.0\"\n\n");
    // Cargo sorts them by name.
    let (before, after) = lock.split_once("name = \"sim-structure\"").ok_or("Cargo.lock has no sim-structure")?;
    let (own, after) = after.split_once("[[package]]").ok_or("sim-structure is the last of Cargo.lock")?;
    folder.write("Cargo.lock", &format!("{before}name = \"sim-structure\"{own}{entry}[[package]]{after}"))
}

fn honest(cases: &mut Cases) {
    good(cases, "sim-failure", "nothing planted", |_| Ok(()));
    let own = "#[cfg(test)]\nmod tests {\n    extern crate std;\n    #[test]\n    fn t() {\n        assert!(std::collections::HashMap::from([(1, f64::max(1.0, 2.0))]).len() == 1);\n    }\n}";
    module(cases, "sim-failure", "its own tests use everything", own);
    good(cases, "helio-belief-why", "its tests in a folder use everything", |f| {
        f.write(
            "crates/helio-belief-why/tests/planted.rs",
            "#[test]\nfn t() {\n    assert!(std::collections::HashSet::from([1]).len() == 1 && 1.0_f64.min(2.0).mul_add(2.0, 0.0) == 2.0);\n}\n",
        )
    });
    let whole = "pub fn least(x: usize, y: usize) -> usize { x.min(y).clamp(1, 9) }\npub fn most(all: &[u8]) -> Option<u8> { all.iter().copied().max() }\npub const PICK: fn(i64, i64) -> i64 = i64::max;";
    module(cases, "helio-terrain", "the least and the most of whole numbers", whole);
    let ours = "pub struct HashMap(pub f64);\nimpl HashMap {\n    pub fn min(&self, other: f64) -> f64 { helio_math::min(self.0, other) }\n}\npub fn both(x: f64, y: f64) -> f64 { HashMap(x).min(y) + x * y + helio_math::clamp(x, 0.0, 1.0) }";
    module(cases, "helio-terrain", "functions and types of our own with the same names", ours);
    let kept = "extern crate alloc;\n/// Not a HashMap, and no f64::min.\npub type Table = alloc::collections::BTreeMap<u8, f64>;\npub const NAME: &str = \"extern crate std; x.min(y)\";\npub fn last(all: &[f64]) -> Option<f64> { all.iter().copied().max_by(f64::total_cmp) }";
    module(cases, "sim-structure", "a sorted map, and the names in words", kept);
    let checked = "pub fn half(x: f64) -> f64 {\n    #[cfg(debug_assertions)]\n    assert!(x.is_finite());\n    x / 2.0\n}";
    module(cases, "helio-belief-why", "a question that only a debug build asks", checked);
    good(cases, "helio-terrain", "a table that is no code", |f| {
        f.write("crates/helio-terrain/src/planted.bin", "12")?;
        plant(f, "helio-terrain", "pub static TABLE: &[u8] = include_bytes!(\"planted.bin\");\npub const TEXT: &str = include_str!(\"planted.bin\");")
    });
    let shown = "#[cfg_attr(test, derive(Debug, PartialEq))]\npub struct Kept(pub f64);";
    module(cases, "sim-atmosphere", "what only its own tests need of a type", shown);
    let path = "pub fn first(mut path: &str) -> &str {\n    if path.is_empty() {\n        path = \"none\";\n    }\n    path\n}";
    module(cases, "helio-belief-why", "a parameter that is called path", path);
    let compared = "pub fn which(path: &str) -> [bool; 2] { [path == \"one\", path == \"two\"] }";
    module(cases, "helio-belief-why", "a list that begins with a question about such a parameter", compared);
    good(cases, SURFACE, "the crate that may need the standard library has it", |f| ground(f, "pub fn wait() { std::thread::yield_now(); }"));
}

/// An honest module.
fn module(cases: &mut Cases, name: &'static str, title: &str, text: &'static str) {
    good(cases, name, title, move |f| plant(f, name, text));
}
