//! Tables that become rows by themselves, and checks that fill several rows of a table.

use conformance_rules::lab::{SIMULATION, TESTS, agree, edit_row, tests, write_register};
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
| ROP-V4 | length kept | 15 mm | 1 mm |
";

/// The same checks in the full form. ROP-V3 has no number to expect, so it makes no row.
const FULL: &str = "\
# Ropes

| Case | Quantity | Expected | Tolerance | Unit | Source | Venue | Evidence for | Tuned |
|---|---|---|---|---|---|---|---|---|
| ROP-V1 | stretch under 2 kg | 14 | 5% | mm | Lab book, page 41 | component test | PEN-M1 | |
| ROP-V2 | force at rest | 20 | factor 2 | N | Lab book, page 42 | component test | | |
| ROP-V3 | pose after a swing | Same pose, 40 | 5% | kg | Lab book, page 43 | component test | | |
| ROP-V4 | length kept | 15 | 1 | mm | Lab book, page 44 | component test | | |
";

pub fn add(cases: &mut Cases) {
    becomes_full(cases);
    stays_full(cases);
    other_words(cases);
    split(cases);
    several_rows(cases);
    rows_of_their_own(cases);
    all_reworded(cases);
    new_tolerance(cases);
    new_unit(cases);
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
    cases.honest("a new table that lacks one column of the full form", |f| {
        f.write(ROPES, &replaced(FULL, "| Tuned |", "| Remarks |")?)?;
        write_register(f)
    });
    cases.honest("a table that takes the full form with a stricter factor", move |f| full(f, "| factor 2 |", "| factor 1.5 |"));
    for (name, id, from, to) in [
        ("another expected value", "ROP-V1", "| 14 | 5% |", "| 15 | 5% |"),
        ("a wider tolerance", "ROP-V1", "| 14 | 5% |", "| 14 | 8% |"),
        ("a tolerance in a larger unit", "ROP-V4", "| 15 | 1 | mm |", "| 15 | 1 | m |"),
        ("a larger factor", "ROP-V2", "| factor 2 |", "| factor 3 |"),
        ("another number in its words", "ROP-V1", "under 2 kg", "under 1 kg"),
        ("another number in a row that can't be read", "ROP-V3", "Same pose, 40", "Same pose, 60"),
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
        ("another number where no value can be read", "ROP-V3", "Same pose, 40", "Same pose, 60"),
        ("another expected value under the header Case", "ROP-V1", "| 14 | 5% |", "| 15 | 5% |"),
        ("an expected value that can't be read any more", "ROP-V1", "| 14 | 5% |", "| about 14 | 5% |"),
    ] {
        cases.fault(&format!("a full table with {name}"), &[id], move |f| change(f, from, to));
        cases.honest(&format!("a full table with {name}, agreed to"), move |f| {
            change(f, from, to)?;
            agree(f, id)
        });
    }
    cases.honest("a full table whose value can be read now", move |f| change(f, "| Same pose, 40 |", "| 40 |"));
    cases.fault("a full table under the header Case, and one of its rows taken out by hand", &["ROP-V2", SIMULATION, ROPES], |f| {
        on_main(f, ROPES, FULL)?;
        let text = f.read(SIMULATION)?;
        let row = text.split("[[check]]").find(|row| row.contains("ROP-V2")).ok_or("no row for ROP-V2")?;
        f.write(SIMULATION, &text.replace(&format!("[[check]]{row}"), ""))?;
        agree(f, "ROP-V2")
    });
}

/// A row whose quantity only got other words is still the same, also where its check has a second one.
fn other_words(cases: &mut Cases) {
    const TWO: &str = "\
| ROP-V6 | sag by day | 14 | 5% | mm | Lab book, page 45 | component test | | |
| ROP-V6 | sag by night | 16 | 5% | mm | Lab book, page 45 | component test | | |
";
    const DAY: [&str; 2] = ["sag by day", "sag in daylight"];
    const NIGHT: [&str; 2] = ["sag by night", "sag in the dark"];
    let step = |f: &Folder, changes: &[[&str; 2]]| {
        f.write(ROPES, &format!("{FULL}{TWO}"))?;
        write_register(f)?;
        edit_row(f, SIMULATION, DAY[0], "state", "state = \"passing\"")?;
        f.becomes_main()?;
        changes.iter().try_for_each(|[from, to]| f.swap(ROPES, from, to))?;
        write_register(f)
    };
    for (name, changes) in [("that passes", &[DAY][..]), ("that is a target", &[NIGHT][..]), ("and the other", &[DAY, NIGHT][..])] {
        cases.honest(&format!("one of two rows of a check in a full table {name}, in other words, and both keep their state"), move |f| {
            step(f, changes)?;
            has_state(f, "| 14 | 5% |", "passing")?;
            has_state(f, "| 16 | 5% |", "target")
        });
    }
    cases.fault("one of two rows of a check in a full table gone, and the other in other words", &["ROP-V6"], move |f| {
        step(f, &[DAY])?;
        let night = TWO.lines().last().ok_or("no second row")?;
        f.swap(ROPES, &format!("{night}\n"), "")?;
        write_register(f)
    });
}

/// Whether the row that this line of the table makes is in this state.
fn has_state(f: &Folder, cells: &str, state: &str) -> Planted {
    let page = f.read(ROPES)?;
    let quantity = page.lines().rfind(|line| line.contains(cells)).and_then(|line| line.split(" | ").nth(1)).ok_or("no such line")?;
    let register = f.read(SIMULATION)?;
    let row = register.split("[[check]]").find(|row| row.contains(quantity)).ok_or_else(|| format!("no row for {quantity}"))?;
    if row.contains(&format!("{state:?}")) { Ok(()) } else { Err(format!("{quantity} is no {state} any more")) }
}

/// Two checks that share a row get one each, as the full form asks. No number changes, but a tolerance reads differently.
fn split(cases: &mut Cases) {
    const SHARED: &str = "| ROP-V5a, b | stretch at rest and in the wind | 14 mm, 16 mm | 2%, 1% |\n";
    const APART: &str = "| ROP-V5a | stretch at rest | 14 mm | 2% |\n| ROP-V5b | stretch in the wind | 16 mm | 1% |\n";
    let step = |f: &Folder| {
        on_main(f, ROPES, &format!("{SHORT}{SHARED}"))?;
        f.swap(ROPES, SHARED, APART)?;
        write_register(f)
    };
    cases.fault("a row of two checks that is split", &["ROP-V5"], step);
    cases.honest("a row of two checks that is split, with one line for both", move |f| {
        step(f)?;
        agree(f, "ROP-V5a, ROP-V5b")
    });
    cases.honest("a row of two checks that is split, with a line for the whole id", move |f| {
        step(f)?;
        agree(f, "ROP-V5")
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

/// Each row of a check has its own tolerance, so it isn't enough that the check has the same ones as before.
fn rows_of_their_own(cases: &mut Cases) {
    const YARDS: &str = "docs/tech/13-yards.md";
    const TEXT: &str = "\
# Yards

| Check | What must hold | Tolerance |
|---|---|---|
| YAR-01 | The yard is silent at rest. | 2% |
| YAR-01 | The yard is silent in the wind. | 5% |
| YAR-01 | The yard is silent in the rain. | 5% |
| YAR-02 | The gate shuts slowly at rest. | 2% |
| YAR-02 | The gate shuts slowly in the wind. | 5% |
| YAR-03 | The well is full. | 2% |
| | The well is full in May. | 5% |
";
    const GATE: &str = "| YAR-02 | The gate shuts slowly at rest. | 2% |\n| YAR-02 | The gate shuts slowly in the wind. | 5% |\n";
    const TRADED: &str = "| YAR-02 | The gate shuts softly at rest. | 5% |\n| YAR-02 | The gate shuts softly in the wind. | 2% |\n";
    const KEPT: &str = "| YAR-02 | The gate shuts softly at rest. | 2% |\n| YAR-02 | The gate shuts softly in the wind. | 5% |\n";
    const REST: &str = "| YAR-01 | The yard is silent at rest. | 2% |\n";
    const WIND: &str = "| YAR-01 | The yard is silent in the wind. | 5% |\n";
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, YARDS, TEXT)?;
        f.swap(YARDS, from, to)?;
        write_register(f)
    };
    for (name, id, from, to) in [
        ("whose rows get other words and swap their tolerances", "YAR-02", GATE, TRADED),
        ("whose row without an id gets a larger tolerance", "YAR-03", "in May. | 5% |", "in May. | 8% |"),
        ("whose one tolerance is raised to that of another row", "YAR-01", "silent at rest. | 2% |", "silent at rest. | 5% |"),
        ("that lost a row, while one with the same tolerance stays", "YAR-01", WIND, ""),
        (
            "two of whose rows swap their tolerances",
            "YAR-01",
            "silent at rest. | 2% |\n| YAR-01 | The yard is silent in the wind. | 5% |",
            "silent at rest. | 5% |\n| YAR-01 | The yard is silent in the wind. | 2% |",
        ),
    ] {
        cases.fault(&format!("a check {name}"), &[id], move |f| change(f, from, to));
        cases.honest(&format!("a check {name}, agreed to"), move |f| {
            change(f, from, to)?;
            agree(f, id)
        });
    }
    cases.honest("a check one of whose tolerances got smaller", move |f| change(f, "silent in the wind. | 5% |", "silent in the wind. | 4% |"));
    cases.honest("a check whose rows change places", move |f| change(f, &format!("{REST}{WIND}"), &format!("{WIND}{REST}")));
    cases.honest("a check whose rows get other words and keep their tolerances", move |f| change(f, GATE, KEPT));
}

/// Every row of a check gets other words at once. Then a smaller tolerance in one must not hide a larger one in another.
fn all_reworded(cases: &mut Cases) {
    type Row = (&'static str, &'static str);
    let step = |f: &Folder, was: [Row; 2], now: [Row; 2]| {
        let page = |rows: [Row; 2]| {
            let lines: String = rows.iter().map(|(words, tolerance)| format!("| CLK-01 | {words} | {tolerance} |\n")).collect();
            format!("# Clocks\n\n| Check | What must hold | Tolerance |\n|---|---|---|\n{lines}")
        };
        on_main(f, "docs/tech/15-clocks.md", &page(was))?;
        f.write("docs/tech/15-clocks.md", &page(now))?;
        write_register(f)
    };
    let short = [("Speed at rest", "2%"), ("Speed in the wind", "5%")];
    for (name, was, now) in [
        (
            "long",
            [("Drift of the clock in the pod by day", "2%"), ("Same, by night", "5%")],
            [("Drift of the pod clock, by day", "4%"), ("Drift of the clock in the pod by night", "1%")],
        ),
        ("short", short, [("Speed in the calm", "4%"), ("Speed, strong wind", "1%")]),
        ("lengthened", [("Speed", "2%"), ("Climb", "5%")], [("Speed, m/s", "5%"), ("Climb, m/s", "2%")]),
        ("wholly new", [("Mass", "2%"), ("Load", "5%")], [("Weight", "5%"), ("Force", "2%")]),
    ] {
        cases.fault(&format!("two {name} rows in other words, the first with a larger tolerance"), &["CLK-01"], move |f| step(f, was, now));
        cases.honest(&format!("two {name} rows in other words, the first with a larger tolerance, agreed to"), move |f| {
            step(f, was, now)?;
            agree(f, "CLK-01")
        });
    }
    for (name, [rest, wind]) in [("the same tolerances", ["2%", "5%"]), ("smaller tolerances", ["1%", "4%"])] {
        cases.honest(&format!("two rows in other words, with {name}"), move |f| step(f, short, [("Speed when at rest", rest), ("Speed in a wind", wind)]));
    }
    for (name, was, now) in [
        ("two rows with a word more each", [("Speed", "2%"), ("Climb", "5%")], [("Speed, m/s", "2%"), ("Climb, m/s", "5%")]),
        ("two rows with a word more each, in the other order", [("Speed", "2%"), ("Climb", "5%")], [("Climb, m/s", "5%"), ("Speed, m/s", "2%")]),
        ("two rows without a word they had", [("Mass", "2%"), ("Load", "5%")], [("Weight", "2%"), ("Force", "5%")]),
    ] {
        cases.honest(&format!("{name}, which keep their tolerances"), move |f| step(f, was, now));
    }
}

/// A table gains a column for tolerances. What stands there must have been in the words before, number and unit.
fn new_tolerance(cases: &mut Cases) {
    const BELLS: &str = "docs/tech/14-bells.md";
    let step = |f: &Folder, words: &str, tolerance: &str| {
        on_main(f, BELLS, &format!("# Bells\n\n| Check | What must hold |\n|---|---|\n| BEL-01 | {words} |\n"))?;
        let row = format!("| BEL-01 | {words} | {tolerance} |\n");
        f.write(BELLS, &format!("# Bells\n\n| Check | What must hold | Tolerance |\n|---|---|---|\n{row}"))?;
        write_register(f)
    };
    for (words, right, wrong) in [
        ("The bell is late by at most 5 ms.", "5 ms", ["50 ms", "5 s", "5 m"].as_slice()),
        ("The bell is off by at most 0.5%.", "0.5%", &["5%"]),
        ("The bell hangs at most 1.5 m from the door.", "1.5 m", &["5 m"]),
    ] {
        cases.honest(&format!("a new column with {right} for {words:?}"), move |f| step(f, words, right));
        for tolerance in wrong {
            cases.fault(&format!("a new column with {tolerance} for {words:?}"), &["BEL-01"], move |f| step(f, words, tolerance));
            cases.honest(&format!("a new column with {tolerance} for {words:?}, agreed to"), move |f| {
                step(f, words, tolerance)?;
                agree(f, "BEL-01")
            });
        }
    }
}

/// A tolerance without a unit may get the one that its row names after a comma or beside a number, and no other. Some of
/// these rows hold a word or a sign that only looks like one.
fn new_unit(cases: &mut Cases) {
    const WINDS: &str = "docs/simulation/05-winds.md";
    const TEXT: &str = "\
# Winds

| ID | Case | Expected | Tolerance |
|---|---|---|---|
| WIN-V1 | Speed, m/s | 40 | 5 |
| WIN-V2a, b | Speed by day and by night, m/s | 40; 30 | (5) |
| WIN-V3 | Delay, ms | 90 | 5 |
| WIN-V4 | The pump's delay, ms | 80 | 5 |
| WIN-V5 | Stretch in the wind, mm | 14 | 5 |
| WIN-V6 | Speed at 40% thrust, m/s | 30 | 5 |
| WIN-V7 | Height of the mast | 7 m | 0.05 |
";
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, WINDS, TEXT)?;
        f.swap(WINDS, from, to)?;
        write_register(f)
    };
    for (id, from, right, wrong) in [
        ("WIN-V1", "| 40 | 5 |", "| 40 | 5 m/s |", ["| 40 | 5% |", "| 40 | 5 km/s |", "| 40 | 5 m |"].as_slice()),
        ("WIN-V2", "| (5) |", "| (5 m/s) |", &["| (5%) |", "| (5 km/s) |", "| (5 m) |"]),
        ("WIN-V3", "| 90 | 5 |", "| 90 | 5 ms |", &["| 90 | 5 m |", "| 90 | 5 s |"]),
        ("WIN-V4", "| 80 | 5 |", "| 80 | 5 ms |", &["| 80 | 5 s |"]),
        ("WIN-V5", "| 14 | 5 |", "| 14 | 5 mm |", &["| 14 | 5 in |"]),
        ("WIN-V6", "| 30 | 5 |", "| 30 | 5 m/s |", &["| 30 | 5% |"]),
        ("WIN-V7", "| 7 m | 0.05 |", "| 7 m | 0.05 m |", &["| 7 m | 0.05 mm |"]),
    ] {
        cases.honest(&format!("{from} becomes {right}, as the row of {id} says"), move |f| change(f, from, right));
        for to in wrong {
            cases.fault(&format!("{from} becomes {to}, and nothing in the row of {id} says so"), &[id], move |f| change(f, from, to));
            cases.honest(&format!("{from} becomes {to} in the row of {id}, agreed to"), move |f| {
                change(f, from, to)?;
                agree(f, id)
            });
        }
    }
}

/// Columns whose numbers don't belong to the check, and one whose numbers do.
fn other_columns(cases: &mut Cases) {
    const PLACES: &str = "docs/tech/12-places.md";
    const TEXT: &str = "\
# Places

| Check | What must hold | Source of the pass value | Document | Where | Where it runs | Runs on | Lamps | Computed | Result | Status | Error |
|---|---|---|---|---|---|---|---|---|---|---|---|
| PLA-01 | The gate shuts. | Lab book, page 3 | Part 11 | Yard 2 | Bench 4 | System 5 | 6 | 7.1 mm | 7.2 mm | Passed 8 times | 9% |
";
    let change = |f: &Folder, from: &str, to: &str| {
        on_main(f, PLACES, TEXT)?;
        f.swap(PLACES, from, to)?;
        write_register(f)
    };
    for (column, from, to) in [
        ("Source of the pass value", "page 3", "page 13"),
        ("Document", "Part 11", "Part 21"),
        ("Where", "Yard 2", "Yard 12"),
        ("Where it runs", "Bench 4", "Bench 14"),
        ("Runs on", "System 5", "System 15"),
        ("Computed", "7.1 mm", "17.1 mm"),
        ("Result", "7.2 mm", "17.2 mm"),
        ("Status", "Passed 8 times", "Failed 18 times"),
        ("Error", "| 9% |", "| 19% |"),
    ] {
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
