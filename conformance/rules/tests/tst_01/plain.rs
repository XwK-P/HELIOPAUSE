//! What Git keeps under a name need not be the file that everyone sees there. Of a link it keeps the path that it leads to,
//! and that path can read as the file. A name can hold a line feed, and so look like two.

use conformance_rules::{Cases, Folder, Planted};

use crate::merge::Merges;
use crate::plant::{CODE, LOCK, PAGE, ROOT, ROWS, TOOLS, WORKFLOW, WORKFLOW_TEXT, edit};

type Step = fn(&Folder) -> Planted;

const LOCK_AS_PATH: &str = "version = 4";
const ROOT_AS_PATH: &str = r#"workspace={members=["crates/*","conformance/*","xtask"],dependencies={conformance-register={path="conformance/register"}}}"#;
const TOOLS_AS_PATH: &str = "package={name=\"xtask\",version=\"0.1.0\",edition=\"2024\"}\ndependencies={conformance-register={workspace=true}}";
const WORKFLOW_AS_PATH: &str =
    "cache-mode: none\npermissions: {}\non:\n  workflow_dispatch:\njobs:\n  check:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: echo done\n";

/// The path that each link leads to reads as the file that `main` has, or as a good one. The first three hide a change.
const LINKS: [(&str, &str, Step); 5] = [
    ("a link in the place of Cargo.lock, whose path reads as one", LOCK, |f| {
        f.write(LOCK_AS_PATH, &f.read(LOCK)?.replace("\"1111", "\"5111"))?;
        f.link(LOCK, LOCK_AS_PATH)
    }),
    ("a link in the place of the root manifest, whose path reads as one", ROOT, |f| {
        let text = "[workspace]\nmembers = [\"crates/*\", \"conformance/*\", \"xtask\"]\n\n[workspace.dependencies]\nconformance-register = { path = \"conformance/register\" }\n";
        f.write(ROOT, text)?;
        f.becomes_main()?;
        f.write(ROOT_AS_PATH, &text.replace("path = \"conformance/register\"", "path = \"crates/pump\", package = \"pump\""))?;
        f.link(ROOT, ROOT_AS_PATH)
    }),
    ("a link in the place of the guard's manifest, whose path reads as one", TOOLS, |f| {
        let text = "[package]\nname = \"xtask\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nconformance-register.workspace = true\n";
        f.write(TOOLS, text)?;
        f.becomes_main()?;
        f.write(&format!("xtask/{TOOLS_AS_PATH}"), &text.replace("edition = \"2024\"\n", "edition = \"2024\"\nbuild = \"other.rs\"\n"))?;
        f.link(TOOLS, TOOLS_AS_PATH)
    }),
    ("a link in the place of a workflow file, whose path reads as a good one", WORKFLOW, |f| {
        f.write(&format!(".github/workflows/{WORKFLOW_AS_PATH}"), WORKFLOW_AS_PATH)?;
        f.link(WORKFLOW, WORKFLOW_AS_PATH)
    }),
    ("a link in the place of a workflow file, to a good one", WORKFLOW, |f| {
        f.write("docs/check.yml", WORKFLOW_TEXT)?;
        f.link(WORKFLOW, "../../docs/check.yml")
    }),
];

const THREE: [&str; 3] = [LOCK, ROOT, TOOLS];

/// Git notes that the file may be started as a program. In the folder nothing shows it.
pub fn executable(f: &Folder, path: &str) -> Planted {
    f.git(&["config", "core.fileMode", "false"])?;
    f.git(&["update-index", "--add", "--chmod=+x", path])
}

/// Puts a commit of another repository there. Its folder stays empty, as after `git clone`.
pub fn submodule(f: &Folder, path: &str) -> Planted {
    let id = f.git_says(&["rev-parse", "HEAD"])?;
    f.git(&["update-index", "--add", "--cacheinfo", &format!("160000,{id},{path}")])?;
    std::fs::create_dir_all(f.path().join(path)).map_err(|e| format!("{path}: {e}"))
}

/// What a protected folder holds comes from another repository now.
fn goldens_from_elsewhere(f: &Folder) -> Planted {
    f.git(&["rm", "-r", "--quiet", "goldens"])?;
    submodule(f, "goldens")
}

const NIGHTLY: &str = ".github/workflows/nightly.yml";
const BAD: &str = ".github/workflows/zz.yml";

/// Whoever asks Git for one file in each line gets an answer more than files, and takes a good one for the bad.
fn two_in_one_name(f: &Folder) -> Planted {
    f.write(NIGHTLY, WORKFLOW_TEXT)?;
    f.becomes_main()?;
    f.write(".github/workflows/n.yml", WORKFLOW_TEXT)?;
    f.write(&format!(".github/workflows/n.yml\nHEAD:{NIGHTLY}"), WORKFLOW_TEXT)?;
    f.write(BAD, &WORKFLOW_TEXT.replace("ubuntu-24.04", "our-mac"))
}

fn both_ways(cases: &mut Cases, place: &str) {
    for (name, path, change) in LINKS {
        cases.fault(&format!("{place}, {name}"), &[path], change);
    }
    for path in THREE {
        cases.fault(&format!("{place}, a folder in the place of {path}"), &[path], move |f| {
            f.remove(path)?;
            f.write(&format!("{path}/notes.txt"), "Nothing.\n")
        });
    }
    cases.fault(&format!("{place}, a bad workflow file, and a name with a line feed before it"), &[BAD], two_in_one_name);
    cases.fault(&format!("{place}, code, and a protected file with a line feed in its name"), &[CODE, "goldens/the"], |f| {
        edit(f, "goldens/the\nmoon.txt")?;
        edit(f, CODE)
    });
    cases.fault(&format!("{place}, code, and a submodule in the place of a protected folder"), &[CODE, "goldens"], |f| {
        goldens_from_elsewhere(f)?;
        edit(f, CODE)
    });
}

pub fn in_the_folder(cases: &mut Cases) {
    both_ways(cases, "in the folder");
    for path in THREE {
        cases.honest(&format!("in the folder, {path} as a program"), move |f| executable(f, path));
    }
}

pub fn in_a_commit(cases: &mut Cases) {
    both_ways(cases, "in a commit");
    for path in THREE {
        cases.fault(&format!("in a commit, {path} as a program"), &[path], move |f| executable(f, path));
    }
    cases.fault("a commit that moves a protected file to code", &[ROWS, "crates/pump/checks.toml"], |f| f.rename(ROWS, "crates/pump/checks.toml"));
}

/// The technical director may agree to a protected path, but not to these.
pub fn merged(cases: &mut Merges) {
    for director in [false, true] {
        let word = format!("and the technical director's word: {director}");
        for (name, path, change) in LINKS {
            cases.refused_if(director, &format!("{name}, {word}"), &[path], change);
        }
        for path in THREE {
            cases.refused_if(director, &format!("{path} as a program, {word}"), &[path], move |f| executable(f, path));
        }
        cases.refused_if(director, &format!("a bad workflow file, a name with a line feed before it, {word}"), &[BAD], two_in_one_name);
        cases.refused_if(director, &format!("a protected file moved to code, {word}"), &[ROWS, "crates/pump/checks.toml"], |f| {
            f.rename(ROWS, "crates/pump/checks.toml")
        });
        cases.refused_if(director, &format!("code, and a submodule in the place of a protected folder, {word}"), &[CODE, "goldens"], |f| {
            goldens_from_elsewhere(f)?;
            edit(f, CODE)
        });
    }
    cases.refused_if(false, "a submodule in the place of a protected folder", &["goldens"], goldens_from_elsewhere);
    cases.taken("a document, and code as a program", crate::merge::PLAIN, |f| {
        edit(f, PAGE)?;
        executable(f, CODE)
    });
}
