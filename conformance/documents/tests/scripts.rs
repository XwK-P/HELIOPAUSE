//! REC-02, PAC-01 and TCH-01: scripts that hold the tables of our design documents against each other. This runs them and reads what
//! they say. `cargo xtask scripts` runs them too, with all the others, and goes by the exit code alone.

use std::path::Path;
use std::process::{Command, Output};

use conformance_documents::repository;
use conformance_register::report;
use conformance_rules_planting::{Folder, Planted};

/// What the scripts read: our documents, and the letters that a text on a screen is measured with.
const READ: [&str; 3] = ["docs/design", "docs/simulation", "crates/helio-ui/fonts"];

struct Script {
    path: &'static str,
    /// Which lines say that something is wrong.
    is_complaint: fn(&str) -> bool,
    /// Whether a line that says neither pass nor FAIL is fine.
    may_say_more: bool,
    /// A document, a text in it, and what a hand could make of that by mistake.
    fault: [&'static str; 3],
}

/// Its check wants every line to say pass.
const TRACES: Script = Script {
    path: "docs/design/record/checks/check_traces.py",
    is_complaint: |line| !line.starts_with("pass "),
    may_say_more: false,
    fault: ["docs/design/record/03-the-log.md", "| F04 | `chug` |", "| F04 | `Chug` |"],
};
const PROCEDURES: Script = Script {
    path: "docs/design/procedures/checks/check_procedures.py",
    is_complaint: |line| line.starts_with("FAIL"),
    may_say_more: true,
    fault: ["docs/design/procedures/02-the-static-fire.md", "| Go, to the end | 22 |", "| Go, to the end | 23 |"],
};
const STEPS: Script = Script {
    path: "docs/design/teaching/checks/check_steps.py",
    is_complaint: |line| line.starts_with("FAIL"),
    may_say_more: true,
    fault: ["docs/design/teaching/02-guided-steps.md", "id = \"clock\"\n", "id = \"stop\"\n"],
};

/// Scripts that no complaint may come of, and those of which one must.
const STAND_INS: [(&str, bool, &str); 5] = [
    ("all is well", true, "print('pass  one')"),
    ("a line says FAIL and the end is good", false, "print('pass  one')\nprint('FAIL  two')"),
    ("only the exit code says it", false, "print('pass  one')\nraise SystemExit(1)"),
    ("it breaks down", false, "print('pass  one')\nraise ValueError('two')"),
    ("it looks at nothing", false, ""),
];

#[test]
fn the_documents_agree_with_each_other() {
    let Some(python) = python() else {
        // A row without a number counts as not measured.
        println!("not measured: this machine has no Python 3.11 or newer, and the scripts need its reader of TOML files");
        return;
    };
    let folder = Folder::new();
    folder.take(repository(), &READ).expect("our documents can be copied");
    let measure = |script: &Script| (complaints(python, repository(), script), unseen(python, &folder, script));
    let [(record, record_unseen), (procedures, procedures_unseen), (steps, steps_unseen)] = [&TRACES, &PROCEDURES, &STEPS].map(measure);
    report("REC-02", "lines that don't begin with pass, and exit codes other than 0", record);
    report("REC-02", "planted faults that a run doesn't show, and honest runs that show one", record_unseen);
    report("PAC-01", "lines that begin with FAIL, and exit codes other than 0", procedures);
    report("PAC-01", "planted faults that a run doesn't show, and honest runs that show one", procedures_unseen);
    report("TCH-01", "lines that begin with FAIL, and exit codes other than 0", steps);
    report("TCH-01", "planted faults that a run doesn't show, and honest runs that show one", steps_unseen);
}

/// The program that runs them. On Windows it may have the short name.
fn python() -> Option<&'static str> {
    let is_new = |name: &&str| Command::new(name).args(["-c", "import tomllib"]).output().is_ok_and(|out| out.status.success());
    ["python3", "python"].into_iter().find(is_new)
}

fn run(python: &str, top: &Path, path: &str) -> Output {
    // Without the variable, Windows reads and prints with signs of its own.
    let run = Command::new(python).arg("-B").arg(top.join(path)).current_dir(top).env("PYTHONUTF8", "1").output();
    run.unwrap_or_else(|e| panic!("{python} {path}: {e}"))
}

/// How many lines of its output say that something is wrong, with one more if the exit code says so or if it looked at nothing.
fn complaints(python: &str, top: &Path, script: &Script) -> f64 {
    let out = run(python, top, script.path);
    let said = String::from_utf8_lossy(&out.stdout);
    let lines = said.lines().filter(|line| (script.is_complaint)(line)).inspect(|line| println!("{}: {line}", script.path));
    let is_bad = !out.status.success() || !said.lines().any(|line| line.starts_with("pass "));
    let complaints = lines.count() + usize::from(is_bad);
    println!("{}: {}. {}", script.path, out.status, String::from_utf8_lossy(&out.stderr));
    complaints as f64
}

/// Whether a run shows a table that was changed, whether it takes the documents as they are, and the same for the stand-ins.
fn unseen(python: &str, folder: &Folder, script: &Script) -> f64 {
    let is_seen = |change: &dyn Fn() -> Planted| {
        change().unwrap_or_else(|e| panic!("the case can't be planted: {e}"));
        // not a limit: whether the run says that anything is wrong. The cases where it should and doesn't are counted
        let seen = complaints(python, folder.path(), script) != 0.0;
        folder.take(repository(), &[script.fault[0], script.path]).unwrap_or_else(|e| panic!("the case can't be undone: {e}"));
        seen
    };
    let [document, from, to] = script.fault;
    let mut wrong = vec![("a table that was changed", !is_seen(&|| folder.swap(document, from, to))), ("the documents as they are", is_seen(&|| Ok(())))];
    wrong.extend(STAND_INS.map(|(case, is_honest, text)| (case, is_seen(&|| folder.write(script.path, text)) == is_honest)));
    let more = is_seen(&|| folder.write(script.path, "print('pass  one')\nprint('note  two')"));
    wrong.push(("a line that says something else", more == script.may_say_more));
    wrong.retain(|(_, is_wrong)| *is_wrong);
    wrong.iter().for_each(|(case, _)| println!("{}, judged wrongly: {case}", script.path));
    wrong.len() as f64
}
