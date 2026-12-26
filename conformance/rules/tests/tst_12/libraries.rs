//! Licenses, exact versions and decision records.
//!
//! The planted workspace has two crates of ours. `pump` uses the library `pear`, which uses the library `seed`.

use conformance_rules::{Cases, Folder, Planted};

const DECISIONS: &str = "docs/decisions/README.md";
const PUMP: &str = "crates/pump/Cargo.toml";
const ROOT: &str = "Cargo.toml";
const PEAR: &str = "vendor/pear/Cargo.toml";
const SEED: &str = "vendor/seed/Cargo.toml";

pub fn repository() -> Result<Folder, String> {
    let folder = Folder::new();
    let own = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"GPL-3.0-or-later\"\npublish = false\n{more}")
    };
    folder.write(ROOT, "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n\n[workspace.dependencies]\npear = \"=1.0.1\"\n")?;
    folder.write(PUMP, &own("pump", "\n[dependencies]\npear.workspace = true\nvalve = { path = \"../valve\" }\n"))?;
    folder.write("crates/pump/src/lib.rs", "")?;
    folder.write("crates/valve/Cargo.toml", &own("valve", ""))?;
    folder.write("crates/valve/src/lib.rs", "")?;
    folder.write(
        ".cargo/config.toml",
        "[source.crates-io]\nreplace-with = \"vendored\"\n\n[source.vendored]\ndirectory = \"vendor\"\n\n[net]\noffline = true\n",
    )?;
    // A library may ask for a range. Only our own manifests must be exact.
    vendor(&folder, "pear", "1.0.1", "license = \"MIT\"\n\n[dependencies]\nseed = \"1.0.0\"\n")?;
    vendor(&folder, "seed", "1.0.0", "license = \"MIT OR Apache-2.0\"\n")?;
    let head = "# Libraries we use\n\n| Library | License | Used by | Why this one | Without it |\n|---|---|---|---|---|\n";
    folder.write(DECISIONS, &format!("{head}{}{}", record("pear", "1.0.1"), record("seed", "1.0.0")))?;
    folder.lock()?;
    Ok(folder)
}

fn library(folder: &Folder, at: &str, name: &str, version: &str, more: &str) -> Planted {
    folder.write(&format!("{at}/Cargo.toml"), &format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\n{more}"))?;
    folder.write(&format!("{at}/src/lib.rs"), "")
}

/// A library as Cargo would download it.
fn vendor(folder: &Folder, name: &str, version: &str, more: &str) -> Planted {
    let at = format!("vendor/{name}");
    library(folder, &at, name, version, more)?;
    folder.write(&format!("{at}/.cargo-checksum.json"), "{\"files\":{}}")
}

fn record(name: &str, version: &str) -> String {
    format!("| `{name}` {version} | MIT | `pump` only | It is small | We would write it |\n")
}

pub fn add(cases: &mut Cases) {
    licenses(cases);
    records(cases);
    versions(cases);
    everywhere(cases);
    patched(cases);
    for_tests_only(cases);
    cases.honest("nothing planted", |_| Ok(()));
}

fn licenses(cases: &mut Cases) {
    let with = |path: &'static str, from: &'static str, to: String| {
        move |f: &Folder| -> Planted {
            f.swap(path, from, &to)?;
            f.lock()
        }
    };
    for (name, license) in [
        ("a disallowed license", "GPL-3.0-only"),
        ("another disallowed license", "AGPL-3.0-or-later"),
        ("a license nobody has heard of", "Pear-1.0"),
        ("two licenses that both hold, one disallowed", "MIT AND GPL-3.0-only"),
        ("the same the other way round", "GPL-3.0-only AND MIT"),
        ("a choice that never avoids the disallowed one", "GPL-3.0-only AND (MIT OR Apache-2.0)"),
        ("a choice between two that are both disallowed", "GPL-3.0-only OR AGPL-3.0-only"),
        ("an empty license", ""),
    ] {
        let line = format!("license = \"{license}\"\n");
        cases.fault(&format!("a library with {name}"), &["pear"], with(PEAR, "license = \"MIT\"\n", line.clone()));
        cases.fault(&format!("a library of a library with {name}"), &["seed"], with(SEED, "license = \"MIT OR Apache-2.0\"\n", line));
    }
    cases.fault("a library with no license", &["pear"], with(PEAR, "license = \"MIT\"\n", String::new()));
    cases.fault("a library of a library with no license", &["seed"], with(SEED, "license = \"MIT OR Apache-2.0\"\n", String::new()));
    for (name, license) in [
        ("a choice with an allowed license first", "MIT OR GPL-3.0-only"),
        ("a choice with an allowed license last", "GPL-3.0-only OR MIT"),
        ("a choice inside brackets", "MIT AND (GPL-3.0-only OR Apache-2.0)"),
        ("AND, which binds more tightly than OR", "MIT OR Apache-2.0 AND GPL-3.0-only"),
        ("two allowed licenses that both hold", "MIT AND Apache-2.0"),
    ] {
        let line = format!("license = \"{license}\"\n");
        cases.honest(&format!("a library with {name}"), with(PEAR, "license = \"MIT\"\n", line));
    }
}

fn records(cases: &mut Cases) {
    let instead = |new: String| move |f: &Folder| f.swap(DECISIONS, &record("pear", "1.0.1"), &new);
    cases.fault("a library without a record", &["pear"], instead(String::new()));
    for (name, library, version) in [
        ("an earlier version", "pear", "1.0.0"),
        ("a version that starts with this one", "pear", "1.0.10"),
        ("a version without its last number", "pear", "1.0"),
        ("a library whose name starts with this one", "pear-tree", "1.0.1"),
        ("a library whose name ends with this one", "red-pear", "1.0.1"),
    ] {
        cases.fault(&format!("a library with a record for {name}"), &["pear"], instead(record(library, version)));
    }
    let row = record("pear", "1.0.1");
    for cell in ["MIT", "`pump` only", "It is small", "We would write it"] {
        let without = row.replace(&format!("| {cell} |"), "| |");
        cases.fault(&format!("a library whose row leaves out {cell:?}"), &["pear", DECISIONS], instead(without));
    }
    cases.fault("a library that is only named in another's row", &["pear"], |f| {
        f.swap(DECISIONS, &record("pear", "1.0.1"), "")?;
        f.swap(DECISIONS, "| It is small |", "| It is smaller than `pear` 1.0.1 |")
    });
    cases.honest("no record for a library that only another library uses", |f| f.swap(DECISIONS, &record("seed", "1.0.0"), ""));
    cases.honest("a record for a second version beside the right one", |f| f.add(DECISIONS, &record("pear", "1.0.0")));
    cases.honest("text under the table", |f| f.add(DECISIONS, "\nNext to try: `plum` 2.0.0.\n"));
}

fn versions(cases: &mut Cases) {
    for version in ["1.0.1", "^1.0.1", "~1.0.1", "1", "=1.0", ">=1.0.1", ">=1.0.1, <1.0.2", "*"] {
        cases.fault(&format!("the version {version:?} for the whole workspace"), &["pear", ROOT, PUMP], move |f| {
            f.swap(ROOT, "\"=1.0.1\"", &format!("\"{version}\""))?;
            f.lock()
        });
    }
    for (name, from, to) in [
        ("in one crate", "pear.workspace = true", "pear = \"1.0.1\""),
        ("written as a table", "pear.workspace = true", "pear = { version = \"1.0.1\", default-features = false }"),
        ("for tests", "[dependencies]", "[dev-dependencies]\npear = \"1.0.1\"\n\n[dependencies]"),
        ("for the build", "[dependencies]", "[build-dependencies]\npear = \"1.0.1\"\n\n[dependencies]"),
        ("on one system", "[dependencies]", "[target.'cfg(windows)'.dependencies]\npear = \"1.0.1\"\n\n[dependencies]"),
        ("under another name", "pear.workspace = true", "fruit = { package = \"pear\", version = \"1.0.1\" }"),
    ] {
        cases.fault(&format!("a version that is not exact, {name}"), &["pear", PUMP], move |f| {
            f.swap(PUMP, from, to)?;
            f.lock()
        });
    }
    for (name, to) in [("in one crate", "pear = \"=1.0.1\""), ("under another name", "fruit = { package = \"pear\", version = \"=1.0.1\" }")] {
        cases.honest(&format!("an exact version, {name}"), move |f| {
            f.swap(PUMP, "pear.workspace = true", to)?;
            f.lock()
        });
    }
}

/// Libraries of others that we changed and keep in third_party/. Cargo sees no difference between them and our crates.
fn patched(cases: &mut Cases) {
    type Use = fn(&Folder, &str) -> Planted;
    let depend = |f: &Folder, license: &str| {
        library(f, "third_party/plum", "plum", "2.0.0", &format!("license = \"{license}\"\n"))?;
        f.swap(PUMP, "[dependencies]", "[dependencies]\nplum = { path = \"../../third_party/plum\", version = \"=2.0.0\" }")?;
        f.add(DECISIONS, &record("plum", "2.0.0"))
    };
    let replace = |f: &Folder, license: &str| {
        library(f, "third_party/pear", "pear", "1.0.1", &format!("license = \"{license}\"\n\n[dependencies]\nseed = \"1.0.0\"\n"))?;
        f.add(ROOT, "\n[patch.crates-io]\npear = { path = \"third_party/pear\" }\n")
    };
    let ways: [(&str, &str, Use); 2] = [("a path of one crate", "plum", depend), ("a patch for the whole workspace", "pear", replace)];
    for (way, name, plant) in ways {
        for outside in [false, true] {
            let whose = if outside { ", kept out of the workspace" } else { "" };
            let planted = move |f: &Folder, license: &str| {
                plant(f, license)?;
                if outside {
                    f.swap(ROOT, "members = [\"crates/*\"]", "members = [\"crates/*\"]\nexclude = [\"third_party\"]")?;
                }
                f.lock()
            };
            cases.fault(&format!("a library in third_party/ with a disallowed license, used by {way}{whose}"), &[name], move |f| planted(f, "GPL-3.0-only"));
            cases.fault(&format!("a library in third_party/ without a record, used by {way}{whose}"), &[name], move |f| {
                planted(f, "MIT")?;
                let version = if name == "pear" { "1.0.1" } else { "2.0.0" };
                f.swap(DECISIONS, &record(name, version), "")
            });
            cases.honest(&format!("a library in third_party/ in order, used by {way}{whose}"), move |f| planted(f, "MIT"));
        }
    }
}

/// A library that only a test crate uses. Its version stands in the root manifest, like that of any other.
fn for_tests_only(cases: &mut Cases) {
    const LAB: &str = "conformance/lab/Cargo.toml";
    let uses_plum = |f: &Folder, version: &str, license: &str| {
        vendor(f, "plum", "2.0.0", &format!("license = \"{license}\"\n"))?;
        let package = f.read("crates/valve/Cargo.toml")?.replace("valve", "conformance-lab");
        f.write(LAB, &format!("{package}\n[dev-dependencies]\nplum.workspace = true\n"))?;
        f.write("conformance/lab/src/lib.rs", "")?;
        f.swap(ROOT, "members = [\"crates/*\"]", "members = [\"crates/*\", \"conformance/*\"]")?;
        f.add(ROOT, &format!("plum = \"{version}\"\n"))?;
        f.lock()
    };
    let recorded = move |f: &Folder, version: &str, license: &str| {
        uses_plum(f, version, license)?;
        f.add(DECISIONS, &record("plum", "2.0.0"))
    };
    cases.honest("a library of a test crate, in order", move |f| recorded(f, "=2.0.0", "MIT"));
    cases.fault("a library of a test crate without a record", &["plum"], move |f| uses_plum(f, "=2.0.0", "MIT"));
    cases.fault("a library of a test crate with a version that is not exact", &["plum", ROOT], move |f| recorded(f, "2.0.0", "MIT"));
    cases.fault("a library of a test crate with a disallowed license", &["plum"], move |f| recorded(f, "=2.0.0", "GPL-3.0-only"));
}

/// Libraries that a normal build on this machine wouldn't use.
fn everywhere(cases: &mut Cases) {
    for (name, table) in [
        ("on Windows only", "[target.'cfg(windows)'.dependencies]"),
        ("on macOS only", "[target.'cfg(target_os = \"macos\")'.dependencies]"),
        ("in the browser only", "[target.'cfg(target_arch = \"wasm32\")'.dependencies]"),
    ] {
        let uses_plum = move |f: &Folder, license: &str| -> Planted {
            vendor(f, "plum", "2.0.0", &format!("license = \"{license}\"\n"))?;
            f.swap(PUMP, "[dependencies]", &format!("{table}\nplum = \"=2.0.0\"\n\n[dependencies]"))?;
            f.lock()
        };
        cases.fault(&format!("a disallowed license {name}"), &["plum"], move |f| {
            uses_plum(f, "GPL-3.0-only")?;
            f.add(DECISIONS, &record("plum", "2.0.0"))
        });
        cases.fault(&format!("no record for a library used {name}"), &["plum"], move |f| uses_plum(f, "MIT"));
        cases.honest(&format!("a library in order, used {name}"), move |f| {
            uses_plum(f, "MIT")?;
            f.add(DECISIONS, &record("plum", "2.0.0"))
        });
    }
}
