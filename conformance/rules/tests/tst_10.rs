//! TST-10: a case can't be evidence for a model with a number that was tuned to it.
//!
//! In the planted register PEN-V1 is evidence for PEN-M1 and tuned for PEN-M12, PEN-V2 for PEN-M1 and PEN-M2, and
//! PEN-V10 for PEN-M2 and PEN-M1.

use conformance_register::report;
use conformance_rules::lab::{PENDULUM, PUMP, ROWS, SIMULATION, edit_row, row, write_register};
use conformance_rules::{Cases, lab, ready};

const VALVE: &str = "packs/base/families/valve.toml";
const LOAD: &str = "load carried";

#[test]
fn no_case_tests_the_number_it_was_used_to_pick() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["tuned"]);
    rows(&mut cases);
    comments_that_clash(&mut cases);
    comments_that_say_too_little(&mut cases);
    honest(&mut cases);
    let tally = cases.run(&lab::repository());
    report("TST-10", "planted faults let through", f64::from(tally.let_through));
    report("TST-10", "honest copies refused", f64::from(tally.refused));
}

fn rows(cases: &mut Cases) {
    for (name, keys) in [
        ("one model", "evidence_for = [\"PEN-M1\"]\ntuned_for = [\"PEN-M1\"]"),
        ("one model among several", "evidence_for = [\"PEN-M1\", \"PEN-M2\"]\ntuned_for = [\"PEN-M12\", \"PEN-M2\"]"),
        ("the two lists the other way round", "tuned_for = [\"PEN-M2\"]\nevidence_for = [\"PEN-M12\", \"PEN-M2\"]"),
    ] {
        let line = format!("state = \"target\"\n{keys}");
        cases.fault(&format!("a row with {name}"), &["LAB-02", ROWS], move |f| edit_row(f, ROWS, LOAD, "state", &line));
    }
    cases.fault("two rows of one case", &["LAB-02", ROWS], |f| {
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"\nevidence_for = [\"PEN-M2\"]")?;
        f.add(ROWS, &(row("LAB-02", "at_least = 10") + "tuned_for = [\"PEN-M2\"]\n"))
    });
    cases.fault("two rows of one case in two files", &["LAB-02", ROWS], |f| {
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"\nevidence_for = [\"PEN-M2\"]")?;
        f.write("conformance/register/tip/checks.toml", &(row("LAB-02", "at_least = 10") + "tuned_for = [\"PEN-M2\"]\n"))
    });
    cases.fault("a simulation table", &["PEN-V1", SIMULATION, PENDULUM], |f| {
        f.swap(PENDULUM, "| PEN-M1 | PEN-M12 |", "| PEN-M1 | PEN-M12, PEN-M1 |")?;
        write_register(f)
    });
}

fn comments_that_clash(cases: &mut Cases) {
    for (name, path, text) in [
        ("a comment in code", PUMP, "// Tuned to PEN-V1 for PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("the description of a number", PUMP, "/// Drag. Tuned to PEN-V1 for PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("the end of a line", PUMP, "pub const DRAG: f64 = 0.3; // Tuned to PEN-V1 for PEN-M1\n"),
        ("a block comment", PUMP, "/* Tuned to PEN-V1 for PEN-M1. */\npub const DRAG: f64 = 0.3;\n"),
        ("a comment inside a function", PUMP, "pub fn drag() -> f64 {\n    // Tuned to PEN-V1 for PEN-M1.\n    0.3\n}\n"),
        ("a comment on two lines", PUMP, "// Tuned to PEN-V1\n// for PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("the second number of a comment", PUMP, "// The width is Tuned by judgment, the drag is Tuned to PEN-V1 for PEN-M1.\n"),
        ("a new file", "crates/pump/src/seal/drag.rs", "// Tuned to PEN-V1 for PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("a shader", "crates/pump/src/glow.wgsl", "// Tuned to PEN-V1 for PEN-M1.\nconst GLOW = 0.3;\n"),
        ("a comment in small letters", PUMP, "// Drag, tuned to PEN-V1 for PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("a comment in capitals", PUMP, "// TUNED TO PEN-V1 FOR PEN-M1.\npub const DRAG: f64 = 0.3;\n"),
        ("a comment in small letters in a pack", VALVE, "# tuned to PEN-V1 for PEN-M1\nlift = 0.3\n"),
        ("a comment in a pack", VALVE, "# Tuned to PEN-V1 for PEN-M1.\nlift = 0.3\n"),
        ("the end of a line in a pack", VALVE, "lift = 0.3 # Tuned to PEN-V1 for PEN-M1\n"),
    ] {
        cases.fault(&format!("the case is evidence for the model: {name}"), &[path], move |f| f.add(path, text));
    }
    cases.fault("the case is evidence for the model in a row, and a comment says it was tuned to it", &[PUMP], |f| {
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"\nevidence_for = [\"PEN-M2\"]")?;
        f.add(PUMP, "// Tuned to LAB-02 for PEN-M2.\npub const DRAG: f64 = 0.3;\n")
    });
}

fn comments_that_say_too_little(cases: &mut Cases) {
    for (name, words) in [
        ("nothing more", "Tuned."),
        ("by whom", "Tuned by hand."),
        ("what it was tuned to match", "Tuned to match the bench."),
        ("the case but no model", "Tuned to PEN-V2."),
        ("the model but no case", "Tuned for PEN-M2."),
        ("the word in the middle", "The drag is Tuned, see the lab book."),
        ("the case but no model, in small letters", "The drag is tuned to PEN-V2."),
        ("the case but no model, in capitals", "TUNED to PEN-V2."),
    ] {
        for (path, sign, line) in [(PUMP, "//", "pub const DRAG: f64 = 0.3;"), (VALVE, "#", "lift = 0.3")] {
            cases.fault(&format!("a comment with {name}, in {path}"), &[path], move |f| f.add(path, &format!("{sign} {words}\n{line}\n")));
        }
    }
    cases.fault("a bare comment after one that is in order", &[PUMP], |f| {
        f.add(PUMP, "// Tuned by judgment.\npub const WIDTH: f64 = 2.0;\n\n// Tuned.\npub const DRAG: f64 = 0.3;\n")
    });
}

fn honest(cases: &mut Cases) {
    cases.honest("nothing planted", |_| Ok(()));
    cases.honest("a row that is evidence for one model and tuned for another", |f| {
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"\nevidence_for = [\"PEN-M1\"]\ntuned_for = [\"PEN-M12\", \"PEN-M2\"]")
    });
    cases.honest("two cases, one for each side", |f| {
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"\nevidence_for = [\"PEN-M2\"]")?;
        f.add(ROWS, &(row("LAB-05", "expected = 0\nwithin = 0\nnote = \"Always.\"") + "tuned_for = [\"PEN-M2\"]\n"))
    });
    for (name, words) in [
        ("a case that is evidence for another model", "Tuned to PEN-V2 for PEN-M2."),
        ("a case whose id starts like one that is evidence", "Tuned to PEN-V10 for PEN-M1."),
        ("a model whose id starts like the one it is evidence for", "Tuned to PEN-V1 for PEN-M12."),
        ("everything in small letters", "The drag, tuned to PEN-V2 for PEN-M2."),
        ("everything in capitals", "TUNED TO PEN-V2 FOR PEN-M2."),
        ("judgment", "Tuned by judgment."),
        ("judgment, and why", "The drag. Tuned by judgment, because nobody has measured it."),
        ("the ordinary word", "A finely tuned string, and nobody has tuned it since."),
        ("a word that only holds the other", "An Untuned string, or one out of tune."),
        ("a word that only holds the other, beside a case", "An untuned string, held to PEN-V1."),
    ] {
        for (path, sign, line) in [(PUMP, "//", "pub const DRAG: f64 = 0.3;"), (VALVE, "#", "lift = 0.3")] {
            cases.honest(&format!("a comment with {name}, in {path}"), move |f| f.add(path, &format!("{sign} {words}\n{line}\n")));
        }
    }
    cases.honest("the word outside a comment, in code", |f| {
        f.add(PUMP, "pub enum Label {\n    Known,\n    Tuned,\n}\npub const PAGE: &str = \"https://example.org/Tuned\";\n")
    });
    cases.honest("the word outside a comment, in a pack", |f| f.add(VALVE, "page = \"https://example.org/labels#Tuned\"\n"));
}
