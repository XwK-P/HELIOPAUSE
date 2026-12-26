//! Ids and the words of checks: what the documents say and what the register has.

use conformance_rules::lab::{CHECKS, LOOSENED, PENDULUM, PUMP, ROWS, SIMULATION, SPRINGS, TESTS};
use conformance_rules::lab::{agree, edit_row, row, tests, write_register};
use conformance_rules::{Cases, Folder, Planted};

pub fn add(cases: &mut Cases) {
    not_registered(cases);
    changed_only_there(cases);
    changed_and_written(cases);
    unknown(cases);
    known(cases);
}

fn not_registered(cases: &mut Cases) {
    cases.fault("a new id in a document", &["LAB-07", CHECKS], |f| f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. |\n| LAB-06 |"));
    cases.fault("a new id with a letter beside one that is there", &["PEN-V3c"], |f| {
        f.swap(PENDULUM, "| PEN-V10 |", "| PEN-V3c | loss of swing | 7 | 1% | | Lab book | component test | | |\n| PEN-V10 |")
    });
    cases.fault("a new document with a new area", &["GAR-01", "docs/tech/09-garden.md"], |f| {
        f.write("docs/tech/09-garden.md", "# The garden\n\n| Id | Check |\n|---|---|\n| GAR-01 | The gate shuts. |\n")
    });
    cases.fault("a new id, committed", &["LAB-07", CHECKS], |f| {
        f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. |\n| LAB-06 |")?;
        f.commit()
    });
}

/// The same edit, first without and then with the register brought in line.
fn changed_only_there(cases: &mut Cases) {
    let edits = [
        ("the words of a check", "LAB-05", CHECKS, "The lamp answers the switch.", "The lamp answers the switch at once."),
        ("a number in the words of a check", "LAB-05", CHECKS, "answers the switch.", "answers the switch in 3 s."),
        ("the words of a check in the other kind of table", "ROM-01", "docs/tech/08-rooms.md", "has two exits", "has three exits"),
        ("a tolerance in a simulation table", "PEN-V1", PENDULUM, "| 2.006 | 0.002 |", "| 2.006 | 0.001 |"),
        ("a bound in a simulation table", "PEN-V3a", PENDULUM, "| Above 12 |", "| Above 13 |"),
        ("a power of ten in a simulation table", "PEN-V3b", PENDULUM, "10⁻⁵ | factor 2 |", "10⁻⁵ | factor 1.5 |"),
        ("a tolerance in a table without the full form", "SPR-V1", SPRINGS, "| 1 mm |", "| 0.5 mm |"),
        ("one tolerance of two in such a table", "SPR-V2", SPRINGS, "| 3 N, 5 N when wet |", "| 3 N, 4 N when wet |"),
    ];
    for (name, id, path, from, to) in edits {
        cases.fault(&format!("{name} changed in the document only"), &[id, path], move |f| f.swap(path, from, to));
        cases.honest(&format!("{name} changed in both"), move |f| {
            f.swap(path, from, to)?;
            write_register(f)
        });
    }
    for (name, from, to) in [("expected value", "| 45 | 5% | cm |", "| 40 | 5% | cm |"), ("unit", "| 45 | 5% | cm |", "| 45 | 5% | m |")] {
        cases.fault(&format!("the {name} changed in a simulation table only"), &["PEN-V2", PENDULUM], move |f| f.swap(PENDULUM, from, to));
    }
    cases.fault("a looser limit written into the generated file by hand", &["PEN-V3a", SIMULATION, PENDULUM], |f| {
        edit_row(f, SIMULATION, "speed at the lowest point", "at_least", "at_least = 10")?;
        agree(f, "PEN-V3a")
    });
    cases.fault("a row taken out of the generated file by hand", &["PEN-V3a", SIMULATION, PENDULUM], |f| {
        let text = f.read(SIMULATION)?;
        let row = text.split("[[check]]").find(|row| row.contains("speed at the lowest point")).ok_or("no such row")?;
        f.write(SIMULATION, &text.replace(&format!("[[check]]{row}"), ""))?;
        agree(f, "PEN-V3a")
    });
    cases.fault("an id gone from the document, with a row left", &["LAB-02", ROWS], |f| {
        f.swap(CHECKS, "| LAB-02 | The scale carries at least 40 kg, and 10 kg at its tip. |\n", "")?;
        write_register(f)
    });
}

fn changed_and_written(cases: &mut Cases) {
    let drop_lamp = |f: &Folder| -> Planted {
        f.swap(CHECKS, "| LAB-05 | The lamp answers the switch. |\n", "")?;
        write_register(f)
    };
    cases.fault("a check without a test, dropped quietly", &["LAB-05"], drop_lamp);
    cases.honest("the same, agreed to", move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")
    });
    cases.fault("a check dropped as agreed, and a document that still names it", &["LAB-05", "docs/tech/08-rooms.md"], move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")?;
        f.add("docs/tech/08-rooms.md", "\nThe cellar has the lamp of LAB-05.\n")
    });
    cases.honest("a check dropped long ago, still in the list", move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")?;
        f.becomes_main()
    });
    cases.honest("a new id in both", |f| {
        f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. |\n| LAB-06 |")?;
        write_register(f)
    });
    cases.honest("a new simulation row in both", |f| {
        f.add(PENDULUM, "| PEN-V11 | drift | 1,250 | 2% | m | Lab book | component test | | |\n")?;
        write_register(f)
    });
}

fn unknown(cases: &mut Cases) {
    for (kind, id) in [("a known area", "LAB-99"), ("no known area", "ZZZ-01"), ("an id with one digit more", "LAB-011")] {
        cases.fault(&format!("a row with an unknown id of {kind}"), &[id], move |f| f.add(ROWS, &row(id, "at_most = 5\nnote = \"By judgment.\"")));
    }
    cases.fault("an unknown id in a new file of rows", &["LAB-99", "conformance/register/new/checks.toml"], |f| {
        f.write("conformance/register/new/checks.toml", &row("LAB-99", "at_most = 5\nnote = \"By judgment.\""))
    });
    let code = [
        ("a comment", PUMP, "// Held to LAB-99.\n"),
        ("a comment, one digit more", PUMP, "// Held to LAB-011.\n"),
        ("the description of a function", PUMP, "/// Held to LAB-99.\npub fn hold() {}\n"),
        ("a block comment", PUMP, "/* Held to\n   LAB-99. */\n"),
        ("the end of a line", PUMP, "pub const SIZE: f64 = 2.0; // see LAB-99\n"),
        ("a text", PUMP, "pub const WHY: &str = \"see LAB-99\";\n"),
        ("a new file", "crates/pump/src/seal/ring.rs", "// Held to LAB-99.\n"),
        ("a shader", "crates/pump/src/glow.wgsl", "// Held to LAB-99.\n"),
    ];
    for (name, path, text) in code {
        cases.fault(&format!("an unknown id in crates/, in {name}"), &[path], move |f| f.add(path, text));
    }
    for (name, path, text) in [
        ("prose", CHECKS, "\nLAB-99 will need a bench.\n"),
        ("a link", CHECKS, "\nSee [the bench](08-rooms.md) (LAB-99).\n"),
        ("another document", "docs/design/bench.md", "# The bench\n\nIt serves ROM-01 and PEN-V99.\n"),
        ("the cell of a table", "docs/tech/08-rooms.md", "\n| Room | Serves |\n|---|---|\n| Cellar | LAB-99 |\n"),
    ] {
        cases.fault(&format!("an unknown id in a document, in {name}"), &[path], move |f| f.add(path, text));
    }
}

fn known(cases: &mut Cases) {
    cases.honest("nothing changed", |_| Ok(()));
    cases.honest("nothing changed, and the register written again", write_register);
    cases.honest("names that only look like ids, in code", |f| f.add(PUMP, "// UTF-8 text, a SHA-256 of it, and dates as in ISO-8601.\n"));
    cases.honest("names that only look like ids, in a document", |f| {
        f.add(CHECKS, "\nHeights are GLO-30 above WGS-84, dates are ISO-8601, and the light is an RS-232 lamp.\n")
    });
    cases.honest("known ids and models everywhere", |f| {
        f.add(PUMP, "// Held to LAB-05, PEN-V3a and ROM-01, after PEN-M2.\n")?;
        f.add(TESTS, "// LAB-05 waits for a lamp.\n")?;
        f.add(LOOSENED, "\nNothing yet for PEN-V10.\n")
    });
    cases.honest("a new row for an id that had none", |f| f.add(ROWS, &row("LAB-05", "expected = 0\nwithin = 0\nnote = \"Always, so never not.\"")));
    cases.honest("a new test", |f| f.write(TESTS, &tests("lab::log(count);", "")));
}
