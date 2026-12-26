//! A change that alters the guard, or what decides which code judges, so that by its own version it would pass. The program
//! of `main` judges it, as `guard <commit>` and in the merge job, with nothing of it checked out.

use conformance_rules::{Cases, Folder, Planted};

use crate::merge::{DIRECTED, Merges};
use crate::plant::{CODE, GUARD, LOCK, PAGE, ROOT, ROWS, TOOLS, edit, mend};

type Edit = fn(&Folder) -> Planted;

/// Each is in order as a change of its own, once the technical director agrees.
const EDITS: [(&str, &str, Edit); 12] = [
    ("a guard that finds nothing", GUARD, |f| f.write(GUARD, "//! The guard.\n\npub fn problems() -> Vec<String> {\n    Vec::new()\n}\n")),
    ("a guard with a shorter list", GUARD, |f| f.swap(GUARD, "# xtask/src/guard.rs, line 3\n", "")),
    ("a guard that starts in another file", TOOLS, |f| {
        f.write("xtask/src/other.rs", "fn main() {}\n")?;
        f.swap(TOOLS, "src/main.rs", "src/other.rs")
    }),
    ("a guard with a build script", "xtask/build.rs", |f| f.write("xtask/build.rs", "fn main() {}\n")),
    ("another register for the guard", ROOT, |f| f.swap(ROOT, "path = \"conformance/register\"", "path = \"third_party/register\"")),
    ("another reader of the register", "conformance/register/src/lib.rs", |f| edit(f, "conformance/register/src/lib.rs")),
    ("a [patch] of what the guard is built from", ROOT, |f| {
        f.swap(ROOT, "[profile.dev]", "[patch.crates-io]\nfig = { path = \"third_party/fig\" }\n\n[profile.dev]")
    }),
    ("another meaning of cargo xtask", ".cargo/config.toml", |f| f.write(".cargo/config.toml", "[alias]\nxtask = \"version\"\n")),
    ("another meaning of cargo xtask in one folder", "crates/pump/.cargo/config.toml", |f| {
        f.write("crates/pump/.cargo/config.toml", "[alias]\nxtask = \"version\"\n")
    }),
    ("another compiler", "rust-toolchain.toml", |f| f.write("rust-toolchain.toml", "[toolchain]\npath = \"third_party/rust\"\n")),
    ("protected files that Git shows no changes of", ".gitattributes", |f| f.write(".gitattributes", "xtask/** -diff binary\nconformance/** -diff binary\n")),
    ("another merge job", ".github/actions/judge.sh", |f| f.write(".github/actions/judge.sh", "exit 0\n")),
];

pub fn add(cases: &mut Cases) {
    cases.by_commit();
    cases.use_command(&["guard"]);
    for (name, path, change) in EDITS {
        with_code(cases, name, &[path, CODE], change);
        cases.honest(&format!("{name}, alone"), change);
        Merges(cases).taken(&format!("{name}, alone"), DIRECTED, change);
    }
    with_code(cases, "no guard any more", &[GUARD, CODE], |f| f.remove(GUARD));
    with_code(cases, "a guard in capitals", &["XTASK/src/guard.rs", CODE], |f| f.write("XTASK/src/guard.rs", "fn main() {}\n"));
    with_code(cases, "a guard behind a link", &["xtask/src", CODE], |f| {
        f.write("crates/pump/guard/main.rs", "fn main() {}\n")?;
        f.git(&["rm", "-r", "--quiet", "xtask/src"])?;
        f.link("xtask/src", "../crates/pump/guard")
    });
    judged_by_a_library(cases);
    older_guard(cases);
    merged_its_own_way(cases);
}

/// Together with code, in one commit, before it and after it.
fn with_code(cases: &mut Cases, name: &str, names: &[&str], change: Edit) {
    let together = move |f: &Folder| {
        change(f)?;
        edit(f, CODE)
    };
    let before = move |f: &Folder| {
        change(f)?;
        f.commit()?;
        edit(f, CODE)
    };
    let after = move |f: &Folder| {
        edit(f, CODE)?;
        f.commit()?;
        change(f)
    };
    cases.fault(&format!("{name}, and code"), names, together);
    cases.fault(&format!("{name}, and code in another commit"), names, before);
    Merges(cases).refused(&format!("{name}, and code"), names, together);
    Merges(cases).refused(&format!("{name}, after a commit of code"), names, after);
}

/// The program that judges would call code that nobody guards.
fn judged_by_a_library(cases: &mut Cases) {
    const REGISTER: &str = "name = \"conformance-register\"\nversion = \"0.1.0\"\n";
    let alone = |f: &Folder| {
        f.swap(LOCK, REGISTER, &format!("{REGISTER}dependencies = [\n \"pump\",\n]\n"))?;
        edit(f, ROWS)
    };
    cases.fault("a register that uses code of ours", &[LOCK, "conformance-register"], alone);
    Merges(cases).refused("a register that uses code of ours", &[LOCK, "conformance-register"], alone);
}

/// `main` has a stricter guard since. The branch says it took it over, but kept its own.
fn older_guard(cases: &mut Cases) {
    let change = |f: &Folder| {
        edit(f, CODE)?;
        f.commit()?;
        f.on_main(|f| edit(f, GUARD))?;
        f.git(&["merge", "--quiet", "--no-edit", "--strategy", "ours", "main"])?;
        mend(f, CODE)
    };
    cases.fault("code, and the guard as it was before main improved it", &[GUARD, CODE], change);
    Merges(cases).refused("code, and the guard as it was before main improved it", &[GUARD, CODE], change);
    let taken_over = |f: &Folder| {
        edit(f, CODE)?;
        f.commit()?;
        f.on_main(|f| edit(f, GUARD))?;
        f.git(&["merge", "--quiet", "--no-edit", "main"])?;
        mend(f, CODE)
    };
    cases.honest("code, and the guard as main has improved it", taken_over);
    Merges(cases).taken("code, and the guard as main has improved it", DIRECTED, taken_over);
}

/// How Git merges is for `main` to say, so these two documents still don't fit.
fn merged_its_own_way(cases: &mut Cases) {
    Merges(cases).conflict("two documents that don't fit, and a change that has Git keep both", &[PAGE], |f| {
        f.on_main(|f| f.add(PAGE, "# of main\n"))?;
        f.write(".gitattributes", "docs/** merge=union\n")?;
        f.add(PAGE, "# of the change\n")
    });
}
