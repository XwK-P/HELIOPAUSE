//! Rows against the words of their check: which number must stand where, and rows that stayed when the words changed.

use conformance_rules::lab::{CHECKS, PENDULUM, ROWS, SIMULATION, SPRINGS, agree, edit_row, row, write_register};
use conformance_rules::{Cases, Folder, Planted};

pub fn add(cases: &mut Cases) {
    tolerance_column(cases);
    left_behind(cases);
    generated_miss(cases);
}

/// The words of these checks have a column for the tolerance, which none of their other numbers can stand in for.
fn tolerance_column(cases: &mut Cases) {
    for (name, id, limit) in [
        ("a tolerance that is a load", "SPR-V1", "expected = 14\nwithin = 2"),
        ("a tolerance that is the expected value", "SPR-V1", "expected = 14\nwithin = 14"),
        ("a percentage that is a number of days", "SPR-V4", "expected = 14\nwithin_percent = 100"),
        ("a percentage that is the expected value", "SPR-V4", "expected = 14\nwithin_percent = 14"),
        ("a percentage that is an amount", "SPR-V1", "expected = 14\nwithin_percent = 1"),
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

/// A row that the program writes has no place for a note, so its error must stand in the table.
fn generated_miss(cases: &mut Cases) {
    let miss = |f: &Folder, page: &str| {
        f.swap(PENDULUM, "Lab book, page 12", page)?;
        write_register(f)?;
        edit_row(f, SIMULATION, "height after 10 swings", "state", "state = \"miss\"\nerror = 7")?;
        agree(f, "PEN-V2")
    };
    cases.fault("a miss in a simulation table that doesn't say by how much", &["PEN-V2", SIMULATION, PENDULUM], move |f| miss(f, "Lab book, page 13"));
    cases.honest("a miss in a simulation table that says by how much", move |f| miss(f, "Lab book, page 13, where it is 7% off"));
}
