//! Tables that become rows by themselves, and checks that fill several rows of a table.

use conformance_rules::lab::{SIMULATION, TESTS, agree, tests, write_register};
use conformance_rules::{Cases, Folder, Planted};

const ROPES: &str = "docs/simulation/03-ropes.md";

/// Not the full form, so only its ids are registered.
const SHORT: &str = "\
# Ropes

| Case | What | Expected | Tolerance |
|---|---|---|---|
| ROP-V1 | stretch under 2 kg | 14 mm | 5% |
| ROP-V2 | force at rest | 20 N | factor 2 |
| ROP-V3 | pose after a swing | Same pose, 40 kg | 5% |
";

/// The same checks in the full form. ROP-V3 has no number to expect, so it makes no row.
const FULL: &str = "\
# Ropes

| Case | Quantity | Expected | Tolerance | Unit | Source | Venue | Evidence for | Tuned |
|---|---|---|---|---|---|---|---|---|
| ROP-V1 | stretch under 2 kg | 14 | 5% | mm | Lab book, page 41 | component test | PEN-M1 | |
| ROP-V2 | force at rest | 20 | factor 2 | N | Lab book, page 42 | component test | | |
| ROP-V3 | pose after a swing | Same pose, 40 kg | 5% | | Lab book, page 43 | component test | | |
";

pub fn add(cases: &mut Cases) {
    becomes_full(cases);
    stays_full(cases);
    several_rows(cases);
    other_columns(cases);
}

/// A new table that `main` has too, with its register.
fn on_main(f: &Folder, path: &str, text: &str) -> Planted {
    f.write(path, text)?;
    write_register(f)?;
    f.becomes_main()
}

fn replaced(text: &str, from: &str, to: &str) -> Result<String, String> {
    if text.contains(from) { Ok(text.replacen(from, to, 1)) } else { Err(format!("nothing to replace: {from}")) }
}

fn becomes_full(cases: &mut Cases) {
    let full = |f: &Folder, from: &str, to: &str| {
        on_main(f, ROPES, SHORT)?;
        f.write(ROPES, &replaced(FULL, from, to)?)?;
        write_register(f)
    };
    cases.honest("a table that takes the full form", move |f| full(f, "", ""));
    cases.honest("a table that takes the full form with a stricter factor", move |f| full(f, "| factor 2 |", "| factor 1.5 |"));
    for (name, id, from, to) in [
        ("another expected value", "ROP-V1", "| 14 | 5% |", "| 15 | 5% |"),
        ("a wider tolerance", "ROP-V1", "| 14 | 5% |", "| 14 | 8% |"),
        ("a larger factor", "ROP-V2", "| factor 2 |", "| factor 3 |"),
        ("another number in its words", "ROP-V1", "under 2 kg", "under 1 kg"),
        ("another number in a row that can't be read", "ROP-V3", "Same pose, 40 kg", "Same pose, 60 kg"),
        ("a check less", "ROP-V2", "| ROP-V2 | force at rest | 20 | factor 2 | N | Lab book, page 42 | component test | | |\n", ""),
    ] {
        cases.fault(&format!("a table that takes the full form with {name}"), &[id], move |f| full(f, from, to));
        cases.honest(&format!("a table that takes the full form with {name}, agreed to"), move |f| {
            full(f, from, to)?;
            agree(f, id)
        });
    }
}

fn stays_full(cases: &mut Cases) {
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, ROPES, FULL)?;
        f.swap(ROPES, from, to)?;
        write_register(f)
    };
    for (name, id, from, to) in [
        ("another number where no value can be read", "ROP-V3", "Same pose, 40 kg", "Same pose, 60 kg"),
        ("another expected value under the header Case", "ROP-V1", "| 14 | 5% |", "| 15 | 5% |"),
        ("an expected value that can't be read any more", "ROP-V1", "| 14 | 5% |", "| about 14 | 5% |"),
    ] {
        cases.fault(&format!("a full table with {name}"), &[id], move |f| change(f, from, to));
        cases.honest(&format!("a full table with {name}, agreed to"), move |f| {
            change(f, from, to)?;
            agree(f, id)
        });
    }
    cases.honest("a full table whose value can be read now", move |f| change(f, "| Same pose, 40 kg | 5% | |", "| 40 | 5% | kg |"));
    cases.fault("a full table under the header Case, and one of its rows taken out by hand", &["ROP-V2", SIMULATION, ROPES], |f| {
        on_main(f, ROPES, FULL)?;
        let text = f.read(SIMULATION)?;
        let row = text.split("[[check]]").find(|row| row.contains("ROP-V2")).ok_or("no row for ROP-V2")?;
        f.write(SIMULATION, &text.replace(&format!("[[check]]{row}"), ""))?;
        agree(f, "ROP-V2")
    });
}

/// A check may fill several rows, and each of them asks for something.
fn several_rows(cases: &mut Cases) {
    const SOUNDS: &str = "docs/tech/11-sounds.md";
    const TEXT: &str = "\
# Sounds

| Check | What must hold | Tolerance |
|---|---|---|
| SOU-01 | The hall is silent at rest. | 5% |
| SOU-01 | The hall is silent in the wind. | 5% |
| SOU-02 | The bell is heard in the hall. | |
| SOU-02 | The bell is heard in the yard. | |
";
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, SOUNDS, TEXT)?;
        f.swap(SOUNDS, from, to)?;
        write_register(f)
    };
    cases.honest("a check with several rows", |f| on_main(f, SOUNDS, TEXT));
    cases.honest("a check with several rows, one of them in other words", move |f| change(f, "in the yard", "all over the yard"));
    for (name, id, row) in [
        ("the last of its rows", "SOU-01", "| SOU-01 | The hall is silent in the wind. | 5% |\n"),
        ("the first of its rows", "SOU-01", "| SOU-01 | The hall is silent at rest. | 5% |\n"),
        ("a row without any number", "SOU-02", "| SOU-02 | The bell is heard in the yard. | |\n"),
    ] {
        cases.fault(&format!("a check that lost {name}"), &[id], move |f| change(f, row, ""));
        cases.honest(&format!("a check that lost {name}, agreed to"), move |f| {
            change(f, row, "")?;
            agree(f, id)
        });
    }
}

/// Columns whose numbers don't belong to the check, and one whose numbers do.
fn other_columns(cases: &mut Cases) {
    const PLACES: &str = "docs/tech/12-places.md";
    const TEXT: &str = "\
# Places

| Check | What must hold | Source of the pass value | Where it runs | Runs on | Lamps |
|---|---|---|---|---|---|
| PLA-01 | The gate shuts. | Lab book, page 3 | Bench 4 | System 5 | 6 |
";
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, PLACES, TEXT)?;
        f.swap(PLACES, from, to)?;
        write_register(f)
    };
    for (column, from, to) in
        [("Source of the pass value", "page 3", "page 13"), ("Where it runs", "Bench 4", "Bench 14"), ("Runs on", "System 5", "System 15")]
    {
        cases.honest(&format!("another number under {column}"), move |f| change(f, from, to));
    }
    cases.fault("another number under a header of the document's own", &["PLA-01"], move |f| change(f, "| 6 |", "| 16 |"));
    cases.honest("another number under a header of the document's own, agreed to", move |f| {
        change(f, "| 6 |", "| 16 |")?;
        agree(f, "PLA-01")
    });
}

/// Whether a table makes rows shows in what a test may report.
pub fn add_reports(cases: &mut Cases) {
    const REPORT: &str = r#"report("ROP-V1", "stretch under 2 kg", error);"#;
    let reported = |f: &Folder, table: &str| {
        f.write(ROPES, table)?;
        write_register(f)?;
        f.write(TESTS, &tests(REPORT, ""))
    };
    for header in ["ID", "Case", "Check", "Check ID", "Test", "Target"] {
        cases.honest(&format!("a report for a full table under {header}"), move |f| reported(f, &replaced(FULL, "| Case |", &format!("| {header} |"))?));
    }
    cases.fault("a report for a table without the full form", &[TESTS], move |f| reported(f, SHORT));
    cases.fault("a report for a table that lacks one column of the full form", &[TESTS], move |f| reported(f, &replaced(FULL, "| Tuned |", "| Remarks |")?));
}
