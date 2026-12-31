//! Rows against the words of their check: which number must stand where, and rows that stayed when the words changed.

use conformance_rules::lab::{CHECKS, LOOSENED, PENDULUM, ROWS, SIMULATION, SPRINGS, agree, edit_row, row, write_register};
use conformance_rules::{Cases, Folder, Planted};
use std::path::Path;
use std::{env, fs};

pub fn add(cases: &mut Cases) {
    tolerance_column(cases);
    signs(cases);
    digits(cases);
    shares(cases);
    left_behind(cases);
    several_behind(cases);
    half_followed(cases);
    generated_miss(cases);
    example(cases);
}

/// The example that the page about the register gives, read from that page. Its check is read from ours too.
fn example(cases: &mut Cases) {
    const COPY: &str = "conformance/register/images/checks.toml";
    let ours = |path: &str| {
        let here = env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("CARGO_MANIFEST_DIR: {e}"))?;
        fs::read_to_string(Path::new(&here).join("../..").join(path)).map_err(|e| format!("{path}: {e}"))
    };
    let copied = move |f: &Folder| -> Planted {
        let page = ours("conformance/register/README.md")?;
        let (_, section) = page.split_once("\n## A row\n").ok_or("no section about a row")?;
        let row = section.split("```").nth(1).and_then(|code| code.strip_prefix("toml\n")).ok_or("no example")?;
        let id = row.split('"').nth(1).ok_or("no id in the example")?;
        let page = ours("docs/tech/07-testing-and-build.md")?;
        let check = page.lines().find(|line| line.starts_with(&format!("| {id} |"))).ok_or_else(|| format!("no check {id}"))?;
        f.add(CHECKS, &format!("\n## Images\n\n| Id | Check |\n|---|---|\n{check}\n"))?;
        f.write(COPY, row)?;
        write_register(f)
    };
    cases.honest("the example of a row as the page has it", copied);
    cases.fault("the example of a row without its note", &["TST-09", COPY], move |f| {
        copied(f)?;
        let row = f.read(COPY)?;
        let note = row.lines().find(|line| line.starts_with("note ")).ok_or("no note in the example")?;
        f.swap(COPY, note, "")
    });
}

/// The words of these checks have a column for the tolerance, which none of their other numbers can stand in for.
fn tolerance_column(cases: &mut Cases) {
    for (name, id, limit) in [
        ("a tolerance that is a load", "SPR-V1", "expected = 14\nwithin = 2"),
        ("a tolerance that is the expected value", "SPR-V1", "expected = 14\nwithin = 14"),
        ("a percentage that is a number of days", "SPR-V4", "expected = 14\nwithin_percent = 100"),
        ("a percentage that is the expected value", "SPR-V4", "expected = 14\nwithin_percent = 14"),
        ("a percentage that is an amount", "SPR-V1", "expected = 14\nwithin_percent = 1"),
        ("an amount that is a percentage", "SPR-V4", "expected = 14\nwithin = 1"),
        ("a factor that is the expected value", "SPR-V6", "expected = 7\nwithin_factor = 7"),
    ] {
        cases.fault(&format!("a row with {name}"), &[id, ROWS], move |f| f.add(ROWS, &row(id, limit)));
    }
    for (name, id, limit) in [
        ("an amount", "SPR-V1", "expected = 14\nwithin = 1"),
        ("a percentage", "SPR-V4", "expected = 14\nwithin_percent = 1"),
        ("a factor", "SPR-V6", "expected = 7\nwithin_factor = 2"),
        ("a bound", "SPR-V5", "at_least = 5"),
    ] {
        cases.honest(&format!("a row with {name} from the column of tolerances"), move |f| f.add(ROWS, &row(id, limit)));
    }
}

/// A row for the lamp, in this unit.
fn lamp(limit: &str, unit: &str) -> String {
    row("LAB-05", limit).replace("unit = \"\"", &format!("unit = {unit:?}"))
}

/// The same for a miss, or for a target that is known to miss.
fn off(state: &str, limit: &str, unit: &str, error: &str) -> String {
    lamp(limit, unit).replace("state = \"target\"", &format!("state = {state:?}\nerror = {error}"))
}

const OFF: [&str; 2] = ["miss", "target"];

/// Puts other words in the document, as agreed, and a row beside them.
fn says(f: &Folder, text: &str, row: &str) -> Planted {
    f.swap(CHECKS, "The lamp answers the switch.", text)?;
    f.add(ROWS, row)?;
    agree(f, "LAB-05")?;
    write_register(f)
}

/// The signs of percent and minus.
fn signs(cases: &mut Cases) {
    const WATTS: &str = "expected = 60\nwithin_percent = 5";
    for (name, text, row) in [
        ("an amount that the words give in percent", "The lamp gives 60 W to within 5%.", lamp("expected = 60\nwithin = 5", "W")),
        ("a factor that the words give in percent", "The lamp gives 60 W to within 5%.", lamp("expected = 60\nwithin_factor = 5", "W")),
    ] {
        cases.fault(&format!("a row with {name}"), &["LAB-05", ROWS], move |f| says(f, text, &row));
    }
    for (name, text, row) in [
        ("an amount in percent, whose unit is that too", "The lamp lights 90% of the room to within 5%.", lamp("expected = 90\nwithin = 5", "%")),
        ("bounds in percent, whose unit is that too", "The lamp lights 87% to 93% of the room.", lamp("at_least = 87\nat_most = 93", "%")),
        ("a factor", "The lamp gives 60 W to within a factor of 5.", lamp("expected = 60\nwithin_factor = 5", "W")),
    ] {
        cases.honest(&format!("a row with {name}"), move |f| says(f, text, &row));
    }
    for state in OFF {
        for (name, text, error) in [
            ("in percent that the words give as an amount", "The lamp gives 60 W to within 5%. It is 15 W off.", "15"),
            ("with a minus sign", "The lamp gives 60 W to within 5%. It is at −6.9%.", "-6.9"),
        ] {
            cases.fault(&format!("a {state} with an error {name}"), &["LAB-05", ROWS], move |f| says(f, text, &off(state, WATTS, "W", error)));
        }
        for (name, text, row) in [
            ("in percent", "The lamp gives 60 W to within 5%. It is 15% off.", off(state, WATTS, "W", "15")),
            ("whose minus sign stands in the words only", "The lamp gives 60 W to within 5%. It is at −6.9%.", off(state, WATTS, "W", "6.9")),
            ("past a bound", "The lamp answers within 3 s. It is 2 s late.", off(state, "at_most = 3", "s", "2.0")),
        ] {
            cases.honest(&format!("a {state} with an error {name}"), move |f| says(f, text, &row));
        }
    }
}

/// Rounding must not hide more than a tenth of an error.
fn digits(cases: &mut Cases) {
    let by = |f: &Folder, state: &str, error: &str| {
        let text = format!("The lamp gives 60 W to within 5%. It is {error}% off.");
        says(f, &text, &off(state, "expected = 60\nwithin_percent = 5", "W", error))
    };
    for state in OFF {
        for error in ["4", "1", "0.4", "0.1", "0", "0.0"] {
            cases.fault(&format!("a {state} whose error is {error}"), &["LAB-05", ROWS], move |f| by(f, state, error));
        }
        for error in ["4.0", "1.0", "0.10", "5", "0.5", "0.05"] {
            cases.honest(&format!("a {state} whose error is {error}"), move |f| by(f, state, error));
        }
    }
}

/// The error of a factor may be a share, and then a smaller one is further off.
fn shares(cases: &mut Cases) {
    const TEXT: &str = "The lamp gives 60 W to within a factor of 3. It gives 0.2 of that, 0.25 at noon and 0.1 at night, so 5 times too little.";
    for state in OFF {
        let was = move |f: &Folder| says(f, TEXT, &off(state, "expected = 60\nwithin_factor = 3", "W", "0.20"));
        let now = move |f: &Folder, error: &str| {
            was(f)?;
            f.becomes_main()?;
            edit_row(f, ROWS, "something else", "error", &format!("error = {error}"))
        };
        cases.honest(&format!("a {state} whose error is a share"), was);
        cases.honest(&format!("a {state} whose share came nearer"), move |f| now(f, "0.25"));
        cases.honest(&format!("a {state} whose share is written as a factor now"), move |f| now(f, "5.0"));
        cases.fault(&format!("a {state} whose share got smaller, so it is farther off"), &["LAB-05", ROWS], move |f| now(f, "0.10"));
        cases.honest(&format!("a {state} whose share got smaller, agreed to"), move |f| {
            now(f, "0.10")?;
            f.add(LOOSENED, "| 2027-01-15 | LAB-05 | The error from 0.2 to 0.1 | The nights were not counted | Technical director |\n")
        });
    }
}

/// The document moves, in both places and as agreed, and the row has to follow.
fn left_behind(cases: &mut Cases) {
    const ALWAYS: &str = "expected = 0\nwithin = 0\nnote = \"Always, so it may never fail to.\"";
    let step = |f: &Folder, was: &str, limit: &str, now: &str| -> Planted {
        f.swap(CHECKS, "The lamp answers the switch.", was)?;
        f.add(ROWS, &row("LAB-05", limit))?;
        write_register(f)?;
        f.becomes_main()?;
        f.swap(CHECKS, was, now)?;
        agree(f, "LAB-05")?;
        write_register(f)
    };
    let twice = ["The lamp answers within 3 s, and within 3 s in the cold.", "The lamp answers within 2 s, and within 3 s in the cold."];
    let once = ["The lamp answers within 3 s.", "The lamp answers within 2 s."];
    let watts = ["The lamp of 60 W always answers.", "The lamp of 40 W always answers."];
    let both = ["The lamp of 60 W answers within 3 s.", "The lamp of 40 W answers within 3 s."];
    let noted = "at_most = 3\nnote = \"The switch itself takes no time.\"";
    for (name, [was, now], limit, key, line) in [
        ("whose number is still there in another place", twice, "at_most = 3", "at_most", "at_most = 2"),
        ("whose number is gone", once, "at_most = 3", "at_most", "at_most = 2"),
        ("whose number is gone, with a note", once, noted, "at_most", "at_most = 2"),
        ("with a note", watts, ALWAYS, "note", "note = \"Always, also with 40 W, so it may never fail to.\""),
        ("with a note, and a number it doesn't hold", both, noted, "note", "note = \"The switch takes no time, also with 40 W.\""),
    ] {
        cases.fault(&format!("a number changed as agreed, and left behind a row {name}"), &["LAB-05", ROWS], move |f| step(f, was, limit, now));
        cases.honest(&format!("a number changed as agreed, and corrected a row {name}"), move |f| {
            step(f, was, limit, now)?;
            edit_row(f, ROWS, "something else", key, line)
        });
    }
    cases.honest("a number changed as agreed, and beside it a row whose new note says which one it means", move |f| {
        step(f, twice[0], "at_most = 3", twice[1])?;
        edit_row(f, ROWS, "something else", "at_most", "at_most = 3\nnote = \"These are the 3 s in the cold.\"")
    });
    cases.honest("a number changed as agreed that a row has in its quantity only", |f| {
        f.swap(CHECKS, "after 2 hours", "after 4 hours")?;
        agree(f, "LAB-01")?;
        write_register(f)
    });
    cases.honest("a number changed as agreed that a row without a note doesn't hold", move |f| step(f, both[0], "at_most = 3", both[1]));
    let shrunk = |f: &Folder| {
        f.add(ROWS, &row("SPR-V1", "expected = 14\nwithin = 1"))?;
        f.becomes_main()?;
        f.swap(SPRINGS, "| 1 mm |", "| 0.5 mm |")?;
        write_register(f)
    };
    cases.fault("a tolerance that got smaller, and left behind a row", &["SPR-V1", ROWS], shrunk);
    cases.honest("a tolerance that got smaller, and corrected a row", move |f| {
        shrunk(f)?;
        edit_row(f, ROWS, "something else", "within", "within = 0.5")
    });
}

/// Three rows hold the same number, and two of the three places in the words change.
fn several_behind(cases: &mut Cases) {
    const PLACES: [&str; 3] = ["time at rest", "time in the wind", "time in the rain"];
    let after = |f: &Folder, followers: &[&str]| -> Planted {
        let was = "The lamp answers within 3 s, within 3 s in the wind and within 3 s in the rain.";
        f.swap(CHECKS, "The lamp answers the switch.", was)?;
        for place in PLACES {
            f.add(ROWS, &lamp("at_most = 3", "s").replace("something else", place))?;
        }
        write_register(f)?;
        f.becomes_main()?;
        f.swap(CHECKS, was, "The lamp answers within 2 s, within 2 s in the wind and within 3 s in the rain.")?;
        for place in followers {
            edit_row(f, ROWS, place, "at_most", "at_most = 2")?;
        }
        agree(f, "LAB-05")?;
        write_register(f)
    };
    cases.fault("two numbers changed as agreed, and one of three rows followed", &["LAB-05", ROWS], move |f| after(f, &PLACES[..1]));
    cases.fault("two numbers changed as agreed, and none of three rows followed", &["LAB-05", ROWS], move |f| after(f, &[]));
    cases.honest("two numbers changed as agreed, and two of three rows followed", move |f| after(f, &PLACES[..2]));
}

/// A row by its quantity, a key, and the line that takes its place.
type Edit = (&'static str, &'static str, &'static str);

/// A table with six rows of the register, then this change of the table, as agreed, with these edits of the rows.
fn coils(f: &Folder, ids: &str, [from, to]: [&str; 2], edits: &[Edit]) -> Planted {
    const COILS: &str = "docs/simulation/04-coils.md";
    const TEXT: &str = "\
# Coils

| ID | Case | Expected | Tolerance |
|---|---|---|---|
| COI-V1 | Stretch under 14 kg | 14 mm | 1 mm |
| COI-V2 | Drift in a day | 0 | 1 m |
| COI-V3 | Length in the cold, and in the Sun | 30 mm | 2%, 1% |
| COI-V4a, b | Force at rest, and in the wind | 20 N | 2%, 1% |
";
    f.write(COILS, TEXT)?;
    for (id, quantity, limit, unit) in [
        ("COI-V1", "stretch", "expected = 14\nwithin = 1", "mm"),
        ("COI-V2", "drift", "expected = 0\nwithin = 1", "m"),
        ("COI-V3", "length in the cold", "expected = 30\nwithin_percent = 2", "mm"),
        ("COI-V3", "length in the Sun", "expected = 30\nwithin_percent = 1", "mm"),
        ("COI-V4a", "force at rest", "expected = 20\nwithin_percent = 2", "N"),
        ("COI-V4b", "force in the wind", "expected = 20\nwithin_percent = 1", "N"),
    ] {
        f.add(ROWS, &lamp(limit, unit).replace("LAB-05", id).replace("something else", quantity))?;
    }
    write_register(f)?;
    f.becomes_main()?;
    f.swap(COILS, from, to)?;
    for (quantity, key, line) in edits {
        edit_row(f, ROWS, &format!("quantity = {quantity:?}"), key, line)?;
    }
    agree(f, ids)?;
    write_register(f)
}

/// Two things change in a table, and the rows follow in one of them only.
fn half_followed(cases: &mut Cases) {
    for (name, ids, change, first, second) in [
        (
            "a value and its tolerance changed, and the row followed in the tolerance only",
            "COI-V1",
            ["| 14 mm | 1 mm |", "| 15 mm | 0.5 mm |"],
            ("stretch", "within", "within = 0.5"),
            ("stretch", "expected", "expected = 15"),
        ),
        (
            "two tolerances in one cell changed, and one of two rows followed",
            "COI-V3",
            ["| 30 mm | 2%, 1% |", "| 30 mm | 1%, 0.5% |"],
            ("length in the cold", "within_percent", "within_percent = 1"),
            ("length in the Sun", "within_percent", "within_percent = 0.5"),
        ),
        (
            "two tolerances in the cell of two checks changed, and one of them followed",
            "COI-V4a, COI-V4b",
            ["| 20 N | 2%, 1% |", "| 20 N | 1%, 0.5% |"],
            ("force at rest", "within_percent", "within_percent = 1"),
            ("force in the wind", "within_percent", "within_percent = 0.5"),
        ),
    ] {
        cases.fault(name, &["COI-V", ROWS], move |f| coils(f, ids, change, &[first]));
        cases.honest(&format!("{name}, corrected"), move |f| coils(f, ids, change, &[first, second]));
    }
    let wet = |f: &Folder, note: &str| {
        f.add(ROWS, &row("SPR-V2", "expected = 20\nwithin = 3"))?;
        f.becomes_main()?;
        f.swap(SPRINGS, "| 3 N, 5 N when wet |", "| 3 N, 4 N when wet |")?;
        edit_row(f, ROWS, "something else", "within", &format!("within = 3{note}"))?;
        agree(f, "SPR-V2")?;
        write_register(f)
    };
    cases.fault("a tolerance that no row has changed, and the row beside it says nothing", &["SPR-V2", ROWS], move |f| wet(f, ""));
    cases.honest("a tolerance that no row has changed, and the row beside it says which it means", move |f| {
        wet(f, "\nnote = \"The 3 N of the dry spring. The 4 N are those of the wet one.\"")
    });
    let smaller = ["| 0 | 1 m |", "| 0 | 1 mm |"];
    cases.fault("a tolerance changed its unit, and the row didn't", &["COI-V2", ROWS], move |f| coils(f, "COI-V2", smaller, &[]));
    cases.honest("a tolerance changed its unit, and the row too", move |f| coils(f, "COI-V2", smaller, &[("drift", "unit", "unit = \"mm\"")]));
}

/// A row that the program writes has no place for a note, so its error must stand in the table.
fn generated_miss(cases: &mut Cases) {
    for state in OFF {
        let missed = move |f: &Folder, page: &str| {
            f.swap(PENDULUM, "Lab book, page 12", page)?;
            write_register(f)?;
            edit_row(f, SIMULATION, "height after 10 swings", "state", &format!("state = {state:?}\nerror = 7"))?;
            agree(f, "PEN-V2")
        };
        cases.fault(&format!("a {state} with an error in a simulation table that doesn't say it"), &["PEN-V2", SIMULATION, PENDULUM], move |f| {
            missed(f, "Lab book, page 13")
        });
        cases.honest(&format!("a {state} with an error in a simulation table that says it"), move |f| missed(f, "Lab book, page 13, where it is 7% off"));
    }
}
