//! TST-04: what the core calculates with decides its version, and nothing else does (docs/tech/07, section 3). The other half of the
//! check, the recorded results, is in `conformance/same-bits/tests`.

use std::env;
use std::process::Command;

use conformance_core_rules::{copy, put_back, repository};
use conformance_register::report;
use conformance_rules_planting::{Folder, Planted};

/// A crate that only `helio-core` itself needs, so that it is found in one manifest or not at all.
const NEEDED_ONCE: &str = "helio-sched";
/// Any code will do.
const CODE: &str = "\n/// Planted.\npub const PLANTED: u8 = 1;\n";

/// A copy in which one case follows another.
struct Bench {
    folder: Folder,
    /// The version of our repository as it stands.
    ours: String,
    /// What was wrong, in words.
    kept: Vec<String>,
    moved: Vec<String>,
}

#[test]
fn the_core_version_follows_what_decides_its_results() {
    let folder = copy();
    let ours = core_version(&folder, None).expect("the core of our repository has a version");
    let mut bench = Bench { folder, ours, kept: Vec::new(), moved: Vec::new() };
    source(&mut bench);
    source_in_odd_places(&mut bench);
    lock(&mut bench);
    let another = core_version(&bench.folder, Some(env!("CARGO_BIN_EXE_another-rustc")));
    bench.has_to_change("another compiler", another);
    nothing_that_counts(&mut bench);
    for line in bench.kept.iter().chain(&bench.moved) {
        println!("{line}");
    }
    report("TST-04", "changes of the core's source, the lock file or the compiler that keep the core version", bench.kept.len() as f64);
    report("TST-04", "changes of something else that change the core version", bench.moved.len() as f64);
}

impl Bench {
    fn has_to_change(&mut self, case: &str, version: Result<String, String>) {
        self.differs_from(&self.ours.clone(), case, version);
    }

    fn differs_from(&mut self, before: &str, case: &str, version: Result<String, String>) {
        match version {
            Ok(version) if version != before => {}
            Ok(_) => self.kept.push(format!("the core version stayed: {case}")),
            Err(e) => self.kept.push(format!("the core version is not known: {case}: {e}")),
        }
    }

    /// Plants something, reads the version and puts these files and folders back.
    fn version_with(&self, paths: &[&str], change: impl Fn(&Folder) -> Planted) -> Result<String, String> {
        change(&self.folder)?;
        let version = core_version(&self.folder, None);
        put_back(&self.folder, paths)?;
        version
    }

    fn has_to_stay(&mut self, case: &str, version: Result<String, String>) {
        match version {
            Ok(version) if version == self.ours => {}
            Ok(_) => self.moved.push(format!("the core version changed: {case}")),
            Err(e) => self.moved.push(format!("the core version is not known: {case}: {e}")),
        }
    }
}

/// What the build works out for the core of this copy. The compiler is that of this machine, or the program named.
fn core_version(folder: &Folder, compiler: Option<&str>) -> Result<String, String> {
    let words = ["check", "--quiet", "--locked", "--offline", "--package", "helio-core", "--message-format", "json"];
    let mut cargo = cargo(folder, &words);
    if let Some(program) = compiler {
        cargo.env("RUSTC", program);
    }
    let said = output(&mut cargo)?;
    let variables = said.lines().filter(|line| line.contains("\"build-script-executed\"")).map(|line| {
        let message: serde_json::Value = serde_json::from_str(line).map_err(|e| format!("Cargo: {e}"))?;
        let all = message["env"].as_array().cloned().ok_or("Cargo names no variables")?;
        Ok(all.into_iter().find(|pair| pair[0] == "HELIO_CORE_VERSION").and_then(|pair| pair[1].as_str().map(String::from)))
    });
    let found = variables.collect::<Result<Vec<Option<String>>, String>>()?;
    found.into_iter().find_map(|version| version).ok_or_else(|| "the build of helio-core works out no version".into())
}

fn cargo(folder: &Folder, words: &[&str]) -> Command {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    // What is built there stays there.
    cargo.args(words).current_dir(folder.path()).env_remove("CARGO_TARGET_DIR").env_remove("CARGO_BUILD_TARGET_DIR");
    cargo
}

fn output(command: &mut Command) -> Result<String, String> {
    let out = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&out.stderr).into_owned()) }
}

/// Every crate of ours that the core is built from, as Cargo itself names them.
fn crates_of_the_core(folder: &Folder) -> Result<Vec<String>, String> {
    let words = ["tree", "--quiet", "--locked", "--offline", "--package", "helio-core", "--edges", "normal", "--prefix", "none", "--format", "{p}"];
    let said = output(&mut cargo(folder, &words))?;
    let mut names: Vec<String> = said.lines().filter_map(|line| line.split(' ').next()).map(String::from).collect();
    names.sort();
    names.dedup();
    names.retain(|name| repository().join("crates").join(name).is_dir());
    if names.contains(&NEEDED_ONCE.into()) {
        Ok(names)
    } else {
        Err(format!("helio-core doesn't need {NEEDED_ONCE} any more. Name another crate in this test"))
    }
}

/// Code of each crate, and a table of numbers.
fn source(bench: &mut Bench) {
    let names = crates_of_the_core(&bench.folder).expect("Cargo names the crates of the core");
    for name in &names {
        let path = format!("crates/{name}/src/lib.rs");
        let version = bench.version_with(&[&path], |f| f.add(&path, CODE));
        bench.has_to_change(&path, version);
    }
    println!("the core is built from {} crates", names.len());
    let table = "crates/sim-propulsion/tables/lox_alcohol.bin";
    let version = bench.version_with(&[table], |f| {
        let mut bytes = std::fs::read(f.path().join(table)).map_err(|e| format!("{table}: {e}"))?;
        // One bit of the first number.
        *bytes.first_mut().ok_or("the table is empty")? ^= 1;
        f.write_bytes(table, &bytes)
    });
    bench.has_to_change("one bit of a table", version);
}

/// Where the build could look past it. Each case makes a place first, whose version is the one to compare with.
fn source_in_odd_places(bench: &mut Bench) {
    let manifest = "crates/helio-core/Cargo.toml";
    let code = format!("crates/{NEEDED_ONCE}/src/lib.rs");
    let tables: [(&str, String); 2] = [
        ("a table of its own", format!("\n[dependencies.{NEEDED_ONCE}]\nworkspace = true\n")),
        (
            "the table of some systems",
            format!(
                "\n[target.'cfg(not(windows))'.dependencies]\n{NEEDED_ONCE}.workspace = true\n\n[target.'cfg(windows)'.dependencies]\n{NEEDED_ONCE}.workspace = true\n"
            ),
        ),
    ];
    for (title, table) in tables {
        let named = |f: &Folder| {
            f.swap(manifest, &format!("\n{NEEDED_ONCE}.workspace = true"), "")?;
            f.add(manifest, &table)
        };
        let before = bench.version_with(&[manifest], named);
        let after = bench.version_with(&[manifest, &code], |f| named(f).and_then(|()| f.add(&code, CODE)));
        compare(bench, &format!("{code}, which helio-core needs by {title} in its manifest"), before, after);
    }
    // At the top of a crate folders of these names are no part of what it calculates. Below `src` they are.
    let folder = format!("crates/{NEEDED_ONCE}/src");
    for name in ["examples", "tests"] {
        let file = format!("{folder}/planted/{name}/mod.rs");
        let made = |f: &Folder| {
            f.add(&code, "pub mod planted;\n")?;
            f.write(&format!("{folder}/planted/mod.rs"), &format!("//! Planted.\npub mod {name};\n"))?;
            f.write(&file, "//! Planted.\n")
        };
        let before = bench.version_with(&[&folder], made);
        let after = bench.version_with(&[&folder], |f| made(f).and_then(|()| f.add(&file, CODE)));
        compare(bench, &format!("{file}, a module of the core"), before, after);
    }
}

fn compare(bench: &mut Bench, case: &str, before: Result<String, String>, after: Result<String, String>) {
    match before {
        Ok(before) => bench.differs_from(&before, case, after),
        Err(e) => bench.differs_from("", case, Err(e)),
    }
}

/// A crate that the core doesn't need, and a line that changes nothing for Cargo.
fn lock(bench: &mut Bench) {
    let version = bench.version_with(&["Cargo.lock", "crates/helio-planted"], |f| {
        let manifest = f.read("crates/helio-tiles/Cargo.toml")?;
        f.write("crates/helio-planted/Cargo.toml", &manifest.replace("helio-tiles", "helio-planted"))?;
        f.write("crates/helio-planted/src/lib.rs", "//! Planted.\n")?;
        // Cargo sorts them by name.
        f.swap(
            "Cargo.lock",
            "[[package]]\nname = \"helio-procedure\"",
            "[[package]]\nname = \"helio-planted\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"helio-procedure\"",
        )
    });
    bench.has_to_change("a package more in the lock file", version);
    let version = bench.version_with(&["Cargo.lock"], |f| f.add("Cargo.lock", "# Planted.\n"));
    bench.has_to_change("a remark in the lock file", version);
}

fn nothing_that_counts(bench: &mut Bench) {
    let version = bench.version_with(&["packs/base"], |f| {
        let first = f.files_in("packs/base")?.into_keys().next().ok_or("packs/base is empty")?;
        f.add(&format!("packs/base/{first}"), "\n")?;
        f.write("packs/base/families/planted.toml", "name = \"Planted\"\n")
    });
    bench.has_to_stay("packs/base", version);
    let version = bench.version_with(&["crates/helio-tiles"], |f| f.add("crates/helio-tiles/src/lib.rs", CODE));
    bench.has_to_stay("a crate that the core isn't built from", version);
    bench.has_to_stay("the same in another folder, built from nothing", core_version(&copy(), None));
    let back = core_version(&bench.folder, None);
    bench.has_to_stay("everything put back", back);
}
