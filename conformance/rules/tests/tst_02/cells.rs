//! Tables without the full form: which part of a cell is the tolerance, what counts in it, and what one more row adds.

use conformance_rules::lab::{PENDULUM, ROWS, agree, row, write_register};
use conformance_rules::{Cases, Folder, Planted};

pub fn add(cases: &mut Cases) {
    whole_cells(cases);
    held_to(cases);
    how_it_went(cases);
    mixed(cases);
    in_last_brackets(cases);
    beside_the_tolerance(cases);
    names_of_others(cases);
    factors(cases);
    units(cases);
    one_more_row(cases);
}

const TOLERANCE: &str = "| ID | Case | Expected | Tolerance |";
const WITH_UNIT: &str = "| ID | Case | Expected | Tolerance | Unit |";

/// A table with this header, first with the rows that `main` has and then with those of the change.
fn table(f: &Folder, header: &str, was: &str, now: &str) -> Planted {
    const GLASS: &str = "docs/simulation/06-glass.md";
    let dashes = header.split('|').skip(2).map(|_| "|---").collect::<String>();
    let page = |rows: &str| format!("# Glass\n\n{header}\n{dashes}|\n{rows}\n");
    f.write(GLASS, &page(was))?;
    write_register(f)?;
    f.becomes_main()?;
    f.write(GLASS, &page(now))?;
    write_register(f)
}

/// The same with a single row, of which only the end changes.
fn end(f: &Folder, header: &str, was: &str, now: &str) -> Planted {
    let row = |end: &str| format!("| GLA-V1 | Bend of a pane | {end} |");
    table(f, header, &row(was), &row(now))
}

/// Columns whose names say that all they hold is the tolerance, though most of them name the error too.
const ALLOWED: [&str; 9] = [
    "Allowed error",
    "Error allowed",
    "Error, allowed",
    "Error limit",
    "Error tolerance",
    "Tolerance on the error",
    "Largest error",
    "Maximum error",
    "Permitted error",
];

fn whole_cells(cases: &mut Cases) {
    for column in ALLOWED {
        let step = move |f: &Folder, was: &str, now: &str| end(f, &format!("| ID | Case | {column} |"), was, now);
        for (was, now) in [("1%", "50%"), ("1% (at rest)", "50% (at rest)")] {
            cases.fault(&format!("under {column}, {was} that becomes {now}"), &["GLA-V1"], move |f| step(f, was, now));
            cases.honest(&format!("under {column}, {was} that becomes {now}, agreed to"), move |f| {
                step(f, was, now)?;
                agree(f, "GLA-V1")
            });
        }
        cases.honest(&format!("under {column}, 1% that becomes 0.5%"), move |f| step(f, "1%", "0.5%"));
    }
}

/// A row takes its tolerance from such a column too, and not from the other words.
fn held_to(cases: &mut Cases) {
    let step = |f: &Folder, column: &str, within: &str| {
        let line = "2 kg on it | 14 mm | 1 mm";
        end(f, &format!("| ID | Case | Load | Expected | {column} |"), "3 kg on it | 14 mm | 1 mm", line)?;
        agree(f, "GLA-V1")?;
        f.add(ROWS, &row("GLA-V1", &format!("expected = 14\nwithin = {within}")))
    };
    for column in ["Allowed error", "Largest error", "Permitted error"] {
        cases.fault(&format!("a row whose tolerance doesn't stand under {column}"), &["GLA-V1", ROWS], move |f| step(f, column, "2"));
        cases.honest(&format!("a row whose tolerance stands under {column}"), move |f| step(f, column, "1"));
    }
}

/// Only the whole name of a column, with a unit or not, says that it tells how a check went.
fn how_it_went(cases: &mut Cases) {
    for column in ["Computed, kg", "Result, m/s", "Error, %"] {
        cases.honest(&format!("another number under {column}"), move |f| end(f, &format!("| ID | Case | {column} |"), "7.1", "17.1"));
    }
    for column in ["Result must be", "Status wanted", "Computed within", "Error wanted"] {
        // Smaller, so that it isn't taken for a tolerance either.
        let step = move |f: &Folder| end(f, &format!("| ID | Case | {column} |"), "8 mm", "7 mm");
        cases.fault(&format!("another number under {column}"), &["GLA-V1"], step);
        cases.honest(&format!("another number under {column}, agreed to"), move |f| {
            step(f)?;
            agree(f, "GLA-V1")
        });
    }
}

/// Columns that hold a tolerance and something else. There a program can't take every smaller number for a stricter one.
fn mixed(cases: &mut Cases) {
    for (column, name, was, now) in [
        ("Expected (tolerance)", "a lone number that gets smaller", "12 mm", "10 mm"),
        ("Reference and tolerance", "a lone number that gets smaller", "12", "10"),
        // What is left is the error, and it is smaller than the limit was.
        ("Error (limit)", "a limit that is gone with its brackets", "0.6 K (5)", "0.6 K"),
        ("Error (limit)", "a larger limit", "0.6 K (5)", "0.6 K (8)"),
        ("Error (allowed)", "a larger limit", "0.6 K (5)", "0.6 K (8)"),
    ] {
        let header = format!("| ID | Case | {column} |");
        let step = move |f: &Folder| end(f, &header, was, now);
        cases.fault(&format!("under {column}, {name}"), &["GLA-V1"], step.clone());
        cases.honest(&format!("under {column}, {name}, agreed to"), move |f| {
            step(f)?;
            agree(f, "GLA-V1")
        });
    }
    for column in ["Error (limit)", "Error (allowed)"] {
        for (name, now) in [("a smaller limit", "0.6 K (4)"), ("a larger error before the limit", "0.9 K (5)")] {
            cases.honest(&format!("under {column}, {name}"), move |f| end(f, &format!("| ID | Case | {column} |"), "0.6 K (5)", now));
        }
    }
}

/// The same column, where more stands in the cell.
fn in_last_brackets(cases: &mut Cases) {
    const HEADER: &str = "| ID | Case | Error (limit) |";
    for (name, was, now) in [
        ("bold around the whole cell", "0.6 K (5)", "**0.6 K (5)**"),
        ("a number of a source after the brackets", "0.6 K (5)", "0.6 K (5) [3]"),
        (
            "another address behind a link after the brackets",
            "0.6 K (5), [book](https://example.org/page3.html)",
            "0.6 K (5), [book](https://example.org/page14.html)",
        ),
        ("another error before brackets that hold brackets", "0.6 K (5 K (at rest))", "0.9 K (5 K (at rest))"),
    ] {
        cases.honest(&format!("under Error (limit), {name}"), move |f| end(f, HEADER, was, now));
    }
    for (name, was, now) in [
        ("a larger limit in a cell that is bold", "**0.6 K (5)**", "**0.6 K (8)**"),
        ("a larger limit before a link", "0.6 K (5), [book](https://example.org/page3.html)", "0.6 K (8), [book](https://example.org/page3.html)"),
        ("a larger limit in brackets that hold brackets", "0.6 K (5 K (at rest))", "0.6 K (8 K (at rest))"),
        ("a smaller number that is the least allowed", "0.6 K (5+)", "0.6 K (4+)"),
        ("a larger number after the brackets", "0.6 K (5), at night 10", "0.6 K (5), at night 12"),
    ] {
        cases.fault(&format!("under Error (limit), {name}"), &["GLA-V1"], move |f| end(f, HEADER, was, now));
        cases.honest(&format!("under Error (limit), {name}, agreed to"), move |f| {
            end(f, HEADER, was, now)?;
            agree(f, "GLA-V1")
        });
    }
}

/// Ids don't count, also where one begins like another.
fn names_of_others(cases: &mut Cases) {
    let rows =
        |id: &str, words: &str| format!("| GLA-V1 | Bend at rest | 14 mm | 5% |\n| GLA-V14a | Bend by night | 16 mm | 5% |\n| {id} | {words} | 18 mm | 5% |");
    for (name, id, was, now) in [
        ("whose words name two others, in other words", "GLA-V2", "Bend after GLA-V1 and GLA-V14a", "Bend that follows GLA-V1 and GLA-V14a"),
        ("whose words name one other more", "GLA-V2", "Bend after GLA-V14a", "Bend after GLA-V1 and GLA-V14a"),
        ("that shares its row, in other words", "GLA-V3, V34a", "Bend by day and in the wind", "Bend in daylight and in the wind"),
    ] {
        cases.honest(&format!("a check {name}"), move |f| table(f, TOLERANCE, &rows(id, was), &rows(id, now)));
    }
}

fn beside_the_tolerance(cases: &mut Cases) {
    for (name, was, now) in [
        ("another number of a source", "14 mm | 5 mm [3]", "14 mm | 5 mm [4]"),
        ("another address behind a link", "14 mm | [5 mm](https://example.org/page3.html#2)", "14 mm | [5 mm](https://example.org/page14.html#7)"),
        ("bold letters", "14 mm | 5 mm", "14 mm | **5 mm**"),
        ("letters that are bold no more", "14 mm | **5%**", "14 mm | 5%"),
        ("a smaller number in brackets", "14 K | (5 K)", "14 K | (4 K)"),
    ] {
        cases.honest(&format!("a tolerance with {name}"), move |f| end(f, TOLERANCE, was, now));
    }
    for (name, was, now) in [
        ("another number of a source and a larger one of its own", "14 mm | 5 mm [3]", "14 mm | 8 mm [4]"),
        ("bold letters and a larger number", "14 mm | 5 mm", "14 mm | **8 mm**"),
        ("a smaller number that is the least allowed", "As measured | 5+", "As measured | 4+"),
        ("a smaller number in brackets that is the least allowed", "As measured | (5+)", "As measured | (4+)"),
    ] {
        cases.fault(&format!("a tolerance with {name}"), &["GLA-V1"], move |f| end(f, TOLERANCE, was, now));
    }
    let traded = |f: &Folder| end(f, TOLERANCE, "3 | 30%", "30 | 3%");
    cases.fault("a tolerance and an expected value that trade places", &["GLA-V1"], traded);
    cases.honest("a tolerance and an expected value that trade places, agreed to", move |f| {
        traded(f)?;
        agree(f, "GLA-V1")
    });
}

fn factors(cases: &mut Cases) {
    for words in ["Factor", "factor of", "A factor of"] {
        let step = move |f: &Folder, to: &str| end(f, TOLERANCE, &format!("14 mm | {words} 2"), &format!("14 mm | {words} {to}"));
        cases.honest(&format!("{words} 2 that becomes 1.5"), move |f| step(f, "1.5"));
        cases.fault(&format!("{words} 2 that becomes 3"), &["GLA-V1"], move |f| step(f, "3"));
    }
}

fn units(cases: &mut Cases) {
    for unit in ["N m", "° a year"] {
        let step = move |f: &Folder, to: &str| end(f, WITH_UNIT, &format!("40 | 5 | {unit}"), &format!("40 | {to} | {unit}"));
        cases.honest(&format!("a smaller tolerance, with {unit} under Unit"), move |f| step(f, "4"));
        cases.fault(&format!("a larger tolerance, with {unit} under Unit"), &["GLA-V1"], move |f| step(f, "8"));
    }
    let step = |f: &Folder| end(f, WITH_UNIT, "40 | 5% | mm", "40 | 5% | cm");
    cases.fault("another unit under Unit, beside a tolerance in percent", &["GLA-V1"], step);
    cases.honest("another unit under Unit, beside a tolerance in percent, agreed to", move |f| {
        step(f)?;
        agree(f, "GLA-V1")
    });
}

fn one_more_row(cases: &mut Cases) {
    type Step = fn(&Folder) -> Planted;
    const ROW: &str = "| GLA-V1 | Bend of a pane | 14 mm | 5% |";
    let steps: [(&str, &str, Step); 4] = [
        ("one more row", "GLA-V1", |f| table(f, TOLERANCE, ROW, &format!("{ROW}\n| GLA-V1 | Bend in the wind | 16 mm | 5% |"))),
        ("one more row, whose first cell is empty", "GLA-V1", |f| table(f, TOLERANCE, ROW, &format!("{ROW}\n| | Bend in the wind | 16 mm | 5% |"))),
        ("one more row, whose only number is its tolerance", "GLA-V1", |f| {
            table(f, TOLERANCE, ROW, &format!("{ROW}\n| GLA-V1 | Bend in the wind | As measured | 5% |"))
        }),
        ("one more row in the full form", "PEN-V1", |f| {
            f.swap(PENDULUM, "| PEN-V2 |", "| PEN-V1 | period of a wide swing | 2.1 | 0.002 | s | Closed form | component test | PEN-M1 | |\n| PEN-V2 |")?;
            write_register(f)
        }),
    ];
    for (name, id, step) in steps {
        cases.fault(&format!("a check that gets {name}"), &[id], step);
        cases.honest(&format!("a check that gets {name}, agreed to"), move |f| {
            step(f)?;
            agree(f, id)
        });
    }
    cases.honest("a check that gets one more row without a number", |f| {
        table(f, TOLERANCE, ROW, &format!("{ROW}\n| GLA-V1 | Bend in the wind | As measured | |"))
    });
}
