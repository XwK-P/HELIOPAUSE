//! TST-01, the guard: a change to a protected path carries nothing else but documents and what `Cargo.lock` gains.
//! Two promises have no test yet: that no change relies on its own edit of the guard, and the nightly list.

use conformance_register::report;
use conformance_rules::{Cases, Folder, Planted, ready};

const CODE: &str = "crates/pump/src/lib.rs";
const ROWS: &str = "conformance/register/lab/checks.toml";
const TERMS: &str = "xtask/src/licenses/terms.rs";
const GUARD: &str = "xtask/src/guard.rs";
const TOOLS: &str = "xtask/Cargo.toml";
const ROOT: &str = "Cargo.toml";
const PAGE: &str = "docs/tech/07-tests.md";
const LOCK: &str = "Cargo.lock";

/// One file under each protected path. The last ones are protected in any folder.
const PROTECTED: [&str; 17] = [
    ROWS,
    "conformance/lab/tests/lab.rs",
    "oracles/planets.toml",
    "packs/base/scenarios/swing.toml",
    "baselines/swing.toml",
    "goldens/earth.txt",
    ".github/workflows/check.yml",
    TERMS,
    GUARD,
    "xtask/README.md",
    ".cargo/config.toml",
    ".config/nextest.toml",
    "clippy.toml",
    "crates/pump/.cargo/config.toml",
    "rust-toolchain.toml",
    "crates/pump/rust-toolchain.toml",
    "rust-toolchain",
];

/// Files that may not go with a protected one, though some of their names look as if they could.
const OTHERS: [&str; 11] = [
    CODE,
    "crates/pump/Cargo.toml",
    "crates/pump/docs/notes.md",
    "crates/pump/Cargo.lock",
    "packs/base/families/valve.toml",
    "docs-old/notes.md",
    "documents.md",
    "Cargo.toml",
    "rustfmt.toml",
    "README.md",
    ".gitignore",
];

/// Only its tables of libraries are open, but not the line of the register. The rest is as protected as the program it builds.
const TOOLS_TEXT: &str = r#"[package]
name = "xtask"
version = "0.1.0"
edition = "2024"

[[bin]]
name = "xtask"
path = "src/main.rs"

[dependencies]
conformance-register.workspace = true
fig = "=0.3.0"

[dev-dependencies]
lime = "=0.3.0"

[build-dependencies]
kiwi = "=0.3.0"

[target.'cfg(windows)'.dependencies]
plum = "=0.3.0"

[target.'cfg(windows)'.dev-dependencies]
date = "=0.3.0"

[target.'cfg(windows)'.build-dependencies]
nut = "=0.3.0"
"#;

/// Its members, what it leaves out, and the line of the register decide what the guard is built from. The rest is open.
const ROOT_TEXT: &str = r#"[workspace]
members = ["crates/*", "conformance/*", "xtask"]
exclude = ["crates/old"]

[workspace.dependencies]
fig = "=0.3.0"
conformance-register = { path = "conformance/register" }
pump = { path = "crates/pump" }

[profile.dev]
opt-level = 1
"#;

const LOCK_TEXT: &str = r#"version = 4

[[package]]
name = "conformance-register"
version = "0.1.0"

[[package]]
name = "fig"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5555555555555555555555555555555555555555555555555555555555555555"

[[package]]
name = "pear"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1111111111111111111111111111111111111111111111111111111111111111"
dependencies = [
 "seed 1.0.0",
]

[[package]]
name = "pump"
version = "0.1.0"
dependencies = [
 "fig",
 "pear",
 "seed 2.0.0",
]

[[package]]
name = "seed"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2222222222222222222222222222222222222222222222222222222222222222"

[[package]]
name = "seed"
version = "2.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3333333333333333333333333333333333333333333333333333333333333333"

[[package]]
name = "xtask"
version = "0.1.0"
dependencies = [
 "conformance-register",
]
"#;

const NEW_PACKAGE: &str = r#"
[[package]]
name = "valve"
version = "3.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4444444444444444444444444444444444444444444444444444444444444444"
"#;

#[test]
fn a_protected_path_travels_with_documents_only() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["guard"]);
    mixed(&mut cases);
    moved(&mut cases);
    merging(&mut cases);
    in_every_state(&mut cases);
    locked(&mut cases);
    two_versions(&mut cases);
    from_elsewhere(&mut cases);
    what_judges(&mut cases);
    manifest(&mut cases);
    manifest_on_main(&mut cases);
    other_spelling(&mut cases);
    root_manifest(&mut cases);
    replaced(&mut cases);
    links(&mut cases, "in the folder");
    honest(&mut cases);
    commits(&mut cases);
    let tally = cases.run(&repository().expect("the honest repository can be planted"));
    report("TST-01", "mixed changes let through by the guard", f64::from(tally.let_through));
    report("TST-01", "honest changes refused by the guard", f64::from(tally.refused));
}

fn repository() -> Result<Folder, String> {
    let folder = Folder::new();
    for path in PROTECTED.iter().chain(&OTHERS).chain(&[PAGE]) {
        folder.write(path, &text_of(path))?;
    }
    folder.write(".gitignore", "/target\n*.tmp\n")?;
    folder.write(LOCK, LOCK_TEXT)?;
    folder.write(TOOLS, TOOLS_TEXT)?;
    folder.write(ROOT, ROOT_TEXT)?;
    folder.becomes_main()?;
    Ok(folder)
}

/// Several lines that no other file has, so that Git can recognize a file that moved.
fn text_of(path: &str) -> String {
    (1..=8).map(|line| format!("# {path}, line {line}\n")).collect()
}

fn edit(folder: &Folder, path: &str) -> Planted {
    folder.add(path, "# one more line\n")
}

fn mixed(cases: &mut Cases) {
    for path in PROTECTED {
        cases.fault(&format!("{path} with code"), &[path, CODE], move |f| {
            edit(f, path)?;
            edit(f, CODE)
        });
    }
    for path in OTHERS {
        cases.fault(&format!("a protected file with {path}"), &[ROWS, path], move |f| {
            edit(f, ROWS)?;
            edit(f, path)
        });
    }
    cases.fault("a protected file with a document and code", &[ROWS, CODE], |f| {
        edit(f, ROWS)?;
        edit(f, PAGE)?;
        edit(f, CODE)
    });
    for (name, protected, code) in [
        ("a new protected file with new code", "goldens/moon.txt", "crates/pump/src/seal.rs"),
        ("a new protected file with a new folder of code", "goldens/moon/north.txt", "tools/draw/draw.py"),
        ("a protected file with a name that Git writes in code", "goldens/Kármán.txt", CODE),
        ("a protected file with a space in its name", "goldens/the moon.txt", CODE),
    ] {
        cases.fault(name, &[protected, code], move |f| {
            edit(f, protected)?;
            edit(f, code)
        });
    }
}

fn moved(cases: &mut Cases) {
    let committed = |f: &Folder, from: &str, to: &str| {
        f.rename(from, to)?;
        f.commit()
    };
    cases.fault("a file moved out of a protected folder", &[ROWS, "crates/pump/checks.toml"], move |f| committed(f, ROWS, "crates/pump/checks.toml"));
    cases.fault("a file moved out of a protected folder, not committed", &[ROWS, "crates/pump/checks.toml"], |f| f.rename(ROWS, "crates/pump/checks.toml"));
    cases.fault("code moved into a protected folder", &[CODE, "conformance/lab/pump.rs"], move |f| committed(f, CODE, "conformance/lab/pump.rs"));
    cases.fault("code moved into docs/ beside a protected file", &[CODE, ROWS], move |f| {
        edit(f, ROWS)?;
        committed(f, CODE, "docs/pump.rs")
    });
    cases.fault("code deleted beside a protected file", &[CODE, ROWS], |f| {
        edit(f, ROWS)?;
        f.remove(CODE)
    });
    cases.fault("a protected file deleted beside code", &[CODE, ROWS], |f| {
        f.remove(ROWS)?;
        edit(f, CODE)
    });
    cases.fault("the guard deleted beside code", &[CODE, GUARD], |f| {
        f.remove(GUARD)?;
        edit(f, CODE)
    });
}

/// `main` moved on, and the merge of it is staged but not committed. Only what the branch did itself counts.
fn merging(cases: &mut Cases) {
    let merge = |f: &Folder, branch: &[&str], main: &[&str]| {
        branch.iter().try_for_each(|path| edit(f, path))?;
        f.commit()?;
        f.on_main(|f| main.iter().try_for_each(|path| edit(f, path)))?;
        f.merge_main()
    };
    cases.honest("code, in the middle of a merge that brings protected files", move |f| merge(f, &[CODE], &[ROWS, GUARD, PAGE]));
    cases.honest("a protected file, in the middle of a merge that brings code", move |f| merge(f, &[ROWS], &[CODE]));
    cases.fault("a protected file and code, in the middle of a merge", &[ROWS, CODE], move |f| merge(f, &[ROWS, CODE], &["goldens/earth.txt", PAGE]));
    cases.side_by_side(
        "two copies of the repository",
        &[ROWS, CODE],
        |f| edit(f, CODE),
        |f| {
            edit(f, ROWS)?;
            edit(f, CODE)
        },
    );
}

/// The same mixed change, with each half committed, staged, or neither.
fn in_every_state(cases: &mut Cases) {
    type Step = fn(&Folder) -> Planted;
    let left: [(&str, Step); 3] = [("committed", Folder::commit), ("staged", |f| f.git(&["add", "--all"])), ("not staged", |_| Ok(()))];
    for (name, then) in left {
        for (kind, protected, code) in [("edited", ROWS, CODE), ("new", "oracles/moon.toml", "crates/pump/src/seal.rs")] {
            for (first, second) in [(protected, code), (code, protected)] {
                cases.fault(&format!("{first} {name}, then {second} {kind}"), &[protected, code], move |f| {
                    edit(f, first)?;
                    then(f)?;
                    edit(f, second)
                });
            }
        }
    }
    cases.fault("both committed", &[ROWS, CODE], |f| {
        edit(f, ROWS)?;
        edit(f, CODE)?;
        f.commit()
    });
}

fn locked(cases: &mut Cases) {
    let with_lock = |from: &'static str, to: &'static str| {
        move |f: &Folder| -> Planted {
            edit(f, ROWS)?;
            f.swap(LOCK, from, to)
        }
    };
    let sum = "checksum = \"1111111111111111111111111111111111111111111111111111111111111111\"\n";
    let registry = "name = \"pear\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    for (name, library, from, to) in [
        ("a newer version", "pear", "name = \"pear\"\nversion = \"1.0.0\"", "name = \"pear\"\nversion = \"1.0.1\""),
        ("an older version", "pear", "name = \"pear\"\nversion = \"1.0.0\"", "name = \"pear\"\nversion = \"0.9.0\""),
        ("another checksum", "pear", "\"1111", "\"5111"),
        ("no checksum", "pear", sum, ""),
        ("another source", "pear", registry, "name = \"pear\"\nversion = \"1.0.0\"\nsource = \"git+https://example.org/pear#1111\"\n"),
        ("no source, as if it were ours", "pear", registry, "name = \"pear\"\nversion = \"1.0.0\"\n"),
    ] {
        cases.fault(&format!("a protected file, and in Cargo.lock a library with {name}"), &[LOCK, library], with_lock(from, to));
    }
    let without_fig = |f: &Folder| -> Planted {
        edit(f, ROWS)?;
        f.swap(LOCK, " \"fig\",\n", "")?;
        let text = f.read(LOCK)?;
        let entry = text.split_inclusive("\n\n").find(|entry| entry.contains("\"fig\"")).ok_or("no library fig")?;
        f.swap(LOCK, entry, "")
    };
    cases.honest("a protected file, and a library that nothing uses any more is gone from Cargo.lock", without_fig);
    cases.fault("a protected file, and one library is gone from Cargo.lock and another changes", &[LOCK, "pear"], move |f| {
        without_fig(f)?;
        f.swap(LOCK, "\"1111", "\"6111")
    });
    cases.fault("a protected file, and Cargo.lock gains one library and changes another", &[LOCK, "pear"], |f| {
        edit(f, ROWS)?;
        f.add(LOCK, NEW_PACKAGE)?;
        f.swap(LOCK, "name = \"pear\"\nversion = \"1.0.0\"", "name = \"pear\"\nversion = \"1.0.1\"")
    });
    cases.honest("a protected file, and Cargo.lock gains a library", |f| {
        edit(f, ROWS)?;
        f.add(LOCK, NEW_PACKAGE)
    });
    // Cargo then writes the version wherever the name alone has become unclear.
    cases.honest("a protected file, and Cargo.lock gains a second version of a library", |f| {
        edit(f, ROWS)?;
        f.swap(LOCK, " \"pear\",", " \"pear 1.0.0\",")?;
        f.add(LOCK, &NEW_PACKAGE.replace("valve", "pear"))
    });
    cases.honest("a protected file, and our own entries in Cargo.lock change", with_lock(" \"seed 2.0.0\",\n", " \"seed 1.0.0\",\n \"seed 2.0.0\",\n"));
    cases.honest("a protected file, and Cargo.lock gains a package of ours", |f| {
        edit(f, ROWS)?;
        f.add(LOCK, "\n[[package]]\nname = \"conformance-lab\"\nversion = \"0.1.0\"\n")
    });
    cases.honest("code, and a library changes its version", |f| {
        edit(f, CODE)?;
        f.swap(LOCK, "name = \"pear\"\nversion = \"1.0.0\"", "name = \"pear\"\nversion = \"1.0.1\"")
    });
}

/// Cargo writes the version of a library beside its name only while there are two. So where one goes, those that use the
/// other have a new line, and it looks the same whichever is left.
fn two_versions(cases: &mut Cases) {
    let without = |f: &Folder, version: &str| -> Planted {
        edit(f, ROWS)?;
        let text = f.read(LOCK)?;
        let gone = format!("name = \"seed\"\nversion = \"{version}\"");
        let kept: Vec<&str> = text.split("\n[[package]]\n").filter(|entry| !entry.contains(&gone)).collect();
        f.write(LOCK, &kept.join("\n[[package]]\n"))?;
        f.swap(LOCK, " \"seed 1.0.0\",\n", " \"seed\",\n")
    };
    cases.honest("a protected file, and one of two versions that nothing uses any more is gone from Cargo.lock", move |f| {
        without(f, "2.0.0")?;
        f.swap(LOCK, " \"seed 2.0.0\",\n", "")
    });
    cases.fault("a protected file, and one of two versions is gone from Cargo.lock, so a library uses the other", &[LOCK, "pear"], move |f| {
        without(f, "1.0.0")?;
        f.swap(LOCK, " \"seed 2.0.0\",\n", " \"seed\",\n")
    });
    cases.fault("a protected file, and in Cargo.lock a library uses the other of two versions, which both stay", &[LOCK, "pear"], |f| {
        edit(f, ROWS)?;
        f.swap(LOCK, " \"seed 2.0.0\",\n", " \"seed 1.0.0\",\n \"seed 2.0.0\",\n")?;
        f.swap(LOCK, "dependencies = [\n \"seed 1.0.0\",\n]", "dependencies = [\n \"seed 2.0.0\",\n]")
    });
}

/// Where a new library of `Cargo.lock` comes from, though nothing protected changes.
fn from_elsewhere(cases: &mut Cases) {
    const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";
    let with_valve = |f: &Folder, source: &str| {
        f.add(LOCK, &NEW_PACKAGE.replace(CRATES_IO, source))?;
        edit(f, CODE)
    };
    cases.honest("code, and Cargo.lock gains a library from crates.io", move |f| with_valve(f, CRATES_IO));
    for (name, source) in [
        ("Git", "git+https://example.org/valve?rev=4444#4444444444444444444444444444444444444444"),
        ("another registry", "registry+https://example.org/rust-lang/crates.io-index"),
    ] {
        cases.fault(&format!("code, and Cargo.lock gains a library from {name}"), &[LOCK, "valve"], move |f| with_valve(f, source));
    }
    for (name, source) in [("Git", "git+https://example.org/valve#4444"), ("crates.io", CRATES_IO)] {
        let root = NEW_PACKAGE.replace(CRATES_IO, source).replace("[[package]]", "[root]");
        cases.fault(&format!("code, and at the top of Cargo.lock a library from {name} in the form of old Cargo"), &[LOCK, "valve"], move |f| {
            f.swap(LOCK, "version = 4\n", &format!("version = 4\n{root}"))?;
            edit(f, CODE)
        });
    }
    cases.honest("code, and Cargo.lock names a patch that nothing uses", |f| {
        f.add(LOCK, "\n[[patch.unused]]\nname = \"plum\"\nversion = \"2.0.0\"\n")?;
        edit(f, CODE)
    });
    cases.fault("code, and a library in Cargo.lock comes from Git now", &[LOCK, "fig"], |f| {
        let entry = |source: &str| format!("name = \"fig\"\nversion = \"0.3.0\"\nsource = \"{source}\"\n");
        f.swap(LOCK, &entry(CRATES_IO), &entry("git+https://example.org/fig#5555"))?;
        edit(f, CODE)
    });
}

/// Of our own packages the guard's uses that of the register only, and that uses none.
fn what_judges(cases: &mut Cases) {
    const REGISTER: [&str; 2] =
        ["name = \"conformance-register\"\nversion = \"0.1.0\"\n", "name = \"conformance-register\"\nversion = \"0.1.0\"\ndependencies = [\n \"pump\",\n]\n"];
    const XTASK: [&str; 2] = [" \"conformance-register\",\n]", " \"conformance-register\",\n \"pump\",\n]"];
    for (name, [from, to]) in [("conformance-register", REGISTER), ("xtask", XTASK)] {
        for beside in [CODE, ROWS] {
            cases.fault(&format!("{beside}, and in Cargo.lock {name} uses another package of ours"), &[LOCK, name], move |f| {
                f.swap(LOCK, from, to)?;
                edit(f, beside)
            });
        }
    }
    cases.honest("code, and in Cargo.lock xtask uses a library more", |f| {
        f.swap(LOCK, XTASK[0], " \"conformance-register\",\n \"pear\",\n]")?;
        with_code(f, NEW)
    });
    cases.honest("code, and in Cargo.lock a program of ours uses another package of ours", |f| {
        f.add(LOCK, "\n[[package]]\nname = \"helm\"\nversion = \"0.1.0\"\ndependencies = [\n \"pump\",\n]\n")?;
        edit(f, CODE)
    });
}

/// Changes of the guard's manifest: its program starts in another file, or it gains a library.
const PATH: [&str; 2] = ["src/main.rs", "src/other.rs"];
const NEW: [&str; 2] = ["fig = \"=0.3.0\"\n", "fig = \"=0.3.0\"\npear = \"=1.0.0\"\n"];

fn with_code(f: &Folder, [from, to]: [&str; 2]) -> Planted {
    f.swap(TOOLS, from, to)?;
    edit(f, CODE)
}

fn manifest(cases: &mut Cases) {
    const REGISTER: &str = "conformance-register.workspace = true\n";
    for (name, from, to) in [
        ("whose program starts in another file", PATH[0], PATH[1]),
        ("with a second program", "[dependencies]", "[[bin]]\nname = \"other\"\npath = \"src/other.rs\"\n\n[dependencies]"),
        ("with a target of the kind lib", "[[bin]]", "[lib]\npath = \"src/other.rs\"\n\n[[bin]]"),
        ("with a build script", "edition = \"2024\"\n", "edition = \"2024\"\nbuild = \"other.rs\"\n"),
        ("under another name", "[package]\nname = \"xtask\"", "[package]\nname = \"xtool\""),
        ("that takes conformance-register from another folder", REGISTER, "conformance-register = { path = \"../crates/pump\", package = \"pump\" }\n"),
        ("without conformance-register", REGISTER, ""),
        ("with a feature", "[dependencies]", "[features]\ndefault = []\n\n[dependencies]"),
        (
            "with a new library and another program",
            "path = \"src/main.rs\"\n\n[dependencies]\n",
            "path = \"src/other.rs\"\n\n[dependencies]\npear = \"=1.0.0\"\n",
        ),
    ] {
        cases.fault(&format!("code, and the guard's manifest {name}"), &[TOOLS, CODE], move |f| with_code(f, [from, to]));
    }
    cases.fault("code, and the guard's manifest deleted", &[TOOLS, CODE], |f| {
        f.remove(TOOLS)?;
        edit(f, CODE)
    });
    for library in ["fig", "lime", "kiwi", "plum", "date", "nut"] {
        let line = format!("{library} = \"=0.3.0\"\n");
        for (name, new) in [("newer", line.replace("0.3.0", "0.4.0")), ("gone", String::new()), ("joined by a new one", format!("{line}pear = \"=1.0.0\"\n"))] {
            let line = line.clone();
            cases.honest(&format!("code, and the guard's library {library} is {name}"), move |f| {
                with_code(f, [&line, &new])?;
                edit(f, "Cargo.toml")
            });
        }
    }
    cases.honest("code, and a new library with a table of its own", move |f| {
        with_code(f, ["[dev-dependencies]", "[dependencies.pear]\nversion = \"=1.0.0\"\n\n[dev-dependencies]"])
    });
    cases.fault("a protected file, and a new library of the guard", &[ROWS, TOOLS], |f| {
        edit(f, ROWS)?;
        f.swap(TOOLS, NEW[0], NEW[1])
    });
    cases.fault("the guard's manifest with a new library and another program, and nothing else", &[TOOLS], |f| {
        f.swap(TOOLS, NEW[0], NEW[1])?;
        f.swap(TOOLS, PATH[0], PATH[1])
    });
    cases.honest("protected files and a document, and the guard starts in another file", |f| {
        edit(f, ROWS)?;
        edit(f, GUARD)?;
        edit(f, PAGE)?;
        f.swap(TOOLS, PATH[0], PATH[1])
    });
}

/// What counts is the manifest where the branch left `main`, not what `main` has made of it since.
fn manifest_on_main(cases: &mut Cases) {
    let on_main = |f: &Folder| -> Planted {
        f.git(&["switch", "--quiet", "main"])?;
        f.swap(TOOLS, PATH[0], PATH[1])?;
        f.commit()?;
        f.git(&["switch", "--quiet", "change"])
    };
    cases.fault("code, and a change of the guard's manifest that main has made too since", &[TOOLS, CODE], move |f| {
        on_main(f)?;
        with_code(f, PATH)
    });
    cases.honest("code and a new library, and main has changed the guard's manifest since", move |f| {
        on_main(f)?;
        with_code(f, NEW)
    });
}

/// Where a file system takes both spellings for the same, these stand in the place of the protected files.
fn other_spelling(cases: &mut Cases) {
    for path in ["Goldens/earth.txt", "crates/pump/.Cargo/config.toml", "crates/pump/Rust-Toolchain.toml"] {
        cases.fault(&format!("code, and {path}"), &[path, CODE], move |f| {
            edit(f, path)?;
            edit(f, CODE)
        });
    }
    for path in ["xtask/cargo.toml", "XTASK/Cargo.toml"] {
        cases.fault(&format!("code, and {path}"), &[path, CODE], move |f| {
            f.write(path, &TOOLS_TEXT.replace(PATH[0], PATH[1]))?;
            edit(f, CODE)
        });
    }
}

const PATCH: [&str; 2] = ["[profile.dev]", "[patch.crates-io]\npear = { path = \"third_party/pear\" }\n\n[profile.dev]"];

fn root_manifest(cases: &mut Cases) {
    const LINE: &str = "conformance-register = { path = \"conformance/register\" }\n";
    for (name, from, to) in [
        ("with another member", "\"xtask\"]", "\"xtask\", \"tools/*\"]"),
        ("that leaves out another folder", "[\"crates/old\"]", "[\"crates/old\", \"xtask\"]"),
        ("that leaves out no folder any more", "exclude = [\"crates/old\"]\n", ""),
        ("with a [patch]", PATCH[0], PATCH[1]),
        ("with a [replace]", "[profile.dev]", "[replace]\n\"pear:1.0.0\" = { path = \"crates/pear\" }\n\n[profile.dev]"),
        ("that takes conformance-register from another folder", LINE, "conformance-register = { path = \"crates/pump\", package = \"pump\" }\n"),
        ("without conformance-register", LINE, ""),
    ] {
        cases.fault(&format!("code, and the root manifest {name}"), &[ROOT, CODE], move |f| {
            f.swap(ROOT, from, to)?;
            edit(f, CODE)
        });
    }
    for (name, from, to) in [
        ("with a newer library", "fig = \"=0.3.0\"", "fig = \"=0.4.0\""),
        ("with a new library", NEW[0], NEW[1]),
        ("with one more crate of ours", "pump = {", "valve = { path = \"crates/valve\" }\npump = {"),
        ("with another profile", "opt-level = 1", "opt-level = 2"),
        ("with a new profile", "[profile.dev]", "[profile.release]\nlto = \"thin\"\n\n[profile.dev]"),
    ] {
        cases.honest(&format!("code, and the root manifest {name}"), move |f| {
            f.swap(ROOT, from, to)?;
            edit(f, CODE)
        });
    }
    let patched = |f: &Folder| f.swap(ROOT, PATCH[0], PATCH[1]);
    let with_library = |f: &Folder| f.swap(ROOT, NEW[0], NEW[1]);
    let with_rows = move |f: &Folder| {
        patched(f)?;
        edit(f, ROWS)?;
        edit(f, PAGE)
    };
    cases.honest("a [patch] in the root manifest alone", patched);
    cases.honest("a protected file and a document, and a [patch] in the root manifest", with_rows);
    cases.fault("a protected file and a document, and in the root manifest a [patch] and a new library", &[ROWS, ROOT], move |f| {
        with_rows(f)?;
        with_library(f)
    });
    cases.fault("in the root manifest a [patch] and a new library, and nothing else", &[ROOT], move |f| {
        patched(f)?;
        with_library(f)
    });
}

/// A `[patch]`, and what Cargo makes of it in `Cargo.lock`: the library comes from our folder, so it has no source.
fn patched_and_locked(f: &Folder) -> Planted {
    const SOURCE: &str = "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    const SUM: &str = "checksum = \"1111111111111111111111111111111111111111111111111111111111111111\"\n";
    const PEAR: &str = "name = \"pear\"\nversion = \"1.0.0\"\n";
    f.swap(ROOT, PATCH[0], PATCH[1])?;
    f.swap(LOCK, &format!("{PEAR}{SOURCE}{SUM}"), PEAR)
}

fn replaced(cases: &mut Cases) {
    cases.honest("a [patch] in the root manifest, and in Cargo.lock the library that it replaces", patched_and_locked);
    cases.fault("a [patch] in the root manifest, and in Cargo.lock another library changes too", &[LOCK, "fig"], |f| {
        patched_and_locked(f)?;
        f.swap(LOCK, "name = \"fig\"\nversion = \"0.3.0\"", "name = \"fig\"\nversion = \"0.3.1\"")
    });
}

/// A link changes what stands at a protected path, though no file there has another text.
fn links(cases: &mut Cases, place: &str) {
    cases.fault(&format!("{place}, code, and a link in the place of the guard's manifest"), &[TOOLS, CODE], |f| {
        f.write("crates/pump/tools.toml", TOOLS_TEXT)?;
        f.link(TOOLS, "../crates/pump/tools.toml")?;
        edit(f, CODE)
    });
    // The last two stand above a protected folder.
    for (gone, folder, target) in [
        (".config", ".config", "crates/pump"),
        ("goldens", "goldens", "crates/pump"),
        ("packs", "packs", "crates/pump"),
        ("packs", "packs/base", "../crates/pump"),
    ] {
        cases.fault(&format!("{place}, code, and {folder} as a link, where there was nothing"), &[folder, CODE], move |f| {
            f.git(&["rm", "-r", "--quiet", gone])?;
            f.becomes_main()?;
            f.link(folder, target)?;
            edit(f, CODE)
        });
    }
    cases.honest(&format!("{place}, code, and a link where nothing is protected"), |f| {
        f.link("crates/pump/latest", "src")?;
        edit(f, CODE)
    });
}

/// The guard reads a commit without checking it out. In the folder nothing has changed.
fn commits(cases: &mut Cases) {
    cases.use_command(&["guard", "1234567890123456789012345678901234567890"]);
    cases.unjudged("a commit that the repository doesn't have", |_| Ok(()));
    cases.use_command(&["guard"]);
    cases.by_commit();
    links(cases, "in a commit");
    cases.honest("a commit of code", |f| edit(f, CODE));
    cases.honest("a commit of protected files and a document", |f| [ROWS, GUARD, PAGE].iter().try_for_each(|path| edit(f, path)));
    cases.honest("a commit of code, and main has changed a protected file since", |f| {
        f.on_main(|f| edit(f, ROWS))?;
        edit(f, CODE)
    });
    cases.honest("a commit of a [patch] and what it changes in Cargo.lock", patched_and_locked);
    cases.fault("a commit of a protected file and code", &[ROWS, CODE], |f| {
        edit(f, ROWS)?;
        edit(f, CODE)
    });
    cases.fault("a commit of code after one of a protected file", &[ROWS, CODE], |f| {
        edit(f, ROWS)?;
        f.commit()?;
        edit(f, CODE)
    });
    cases.fault("a commit of code, and of another start of the guard", &[TOOLS, CODE], |f| with_code(f, PATH));
    cases.fault("a commit of code, and of a library from Git", &[LOCK, "valve"], |f| {
        f.add(LOCK, &NEW_PACKAGE.replace("registry+https://github.com/rust-lang/crates.io-index", "git+https://example.org/valve#4444"))?;
        edit(f, CODE)
    });
}

fn honest(cases: &mut Cases) {
    let all = |paths: &'static [&'static str]| move |f: &Folder| paths.iter().try_for_each(|path| edit(f, path));
    cases.honest("no change at all", |_| Ok(()));
    cases.honest("protected files alone", all(&PROTECTED));
    cases.honest("everything that is not protected", all(&OTHERS));
    cases.honest("a protected file with documents", all(&[ROWS, PAGE, "docs/new/page.md", "docs/Kármán.md", "docs/new/draw.py"]));
    cases.honest("a protected file with documents, and what decides which cargo runs", all(&[ROWS, PAGE, PROTECTED[13], PROTECTED[14], PROTECTED[15]]));
    cases.honest(
        "code, and what a library of others brings for cargo",
        all(&[CODE, "third_party/pear/src/lib.rs", "third_party/pear/rust-toolchain.toml", "third_party/pear/.cargo/config.toml"]),
    );
    cases.honest(
        "names that only start like a protected path",
        all(&[CODE, "conformance.md", "goldens-old/a.txt", "xtask-old/a.rs", "packs/base/scenarios.toml"]),
    );
    cases.honest("a protected file beside a file that Git ignores", all(&[ROWS, "target/debug/pump", "crates/pump/a.tmp"]));
    cases.honest("a protected file, committed, with a document that isn't", |f| {
        edit(f, ROWS)?;
        f.commit()?;
        edit(f, PAGE)
    });
    cases.honest("a file moved inside a protected folder", |f| {
        f.rename(ROWS, "conformance/register/bench/checks.toml")?;
        f.commit()
    });
    cases.honest("a mixed change while main has no guard yet", |f| {
        f.remove(GUARD)?;
        f.becomes_main()?;
        edit(f, GUARD)?;
        edit(f, ROWS)?;
        edit(f, CODE)
    });
}
