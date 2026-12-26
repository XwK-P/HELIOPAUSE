//! Tables without the full form: which part of a cell is the tolerance, what counts in it, and what one more row adds.

use conformance_rules::lab::{PENDULUM, agree, write_register};
use conformance_rules::{Cases, Folder, Planted};

pub fn add(cases: &mut Cases) {
    mixed(cases);
    beside_the_tolerance(cases);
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

/// Columns that hold a tolerance and something else. There a program can't take every smaller number for a stricter one.
fn mixed(cases: &mut Cases) {
    for (column, name, was, now) in [
        ("Expected (tolerance)", "a lone number that gets smaller", "12 mm", "10 mm"),
        ("Reference and tolerance", "a lone number that gets smaller", "12", "10"),
        // What is left is the error, and it is smaller than the limit was.
        ("Error (limit)", "a limit that is gone with its brackets", "0.6 K (5)", "0.6 K"),
        ("Error (limit)", "a larger limit", "0.6 K (5)", "0.6 K (8)"),
    ] {
        let header = format!("| ID | Case | {column} |");
        let step = move |f: &Folder| end(f, &header, was, now);
        cases.fault(&format!("under {column}, {name}"), &["GLA-V1"], step.clone());
        cases.honest(&format!("under {column}, {name}, agreed to"), move |f| {
            step(f)?;
            agree(f, "GLA-V1")
        });
    }
    for (name, now) in [("a smaller limit", "0.6 K (4)"), ("a larger error before the limit", "0.9 K (5)")] {
        cases.honest(&format!("under Error (limit), {name}"), move |f| end(f, "| ID | Case | Error (limit) |", "0.6 K (5)", now));
    }
}

fn beside_the_tolerance(cases: &mut Cases) {
    for (name, was, now) in [
        ("another number of a source", "14 mm | 5 mm [3]", "14 mm | 5 mm [4]"),
        ("another address behind a link", "14 mm | [5 mm](https://example.org/page3.html#2)", "14 mm | [5 mm](https://example.org/page14.html#7)"),
        ("bold letters", "14 mm | 5 mm", "14 mm | **5 mm**"),
        ("letters that are bold no more", "14 mm | **5%**", "14 mm | 5%"),
    ] {
        cases.honest(&format!("a tolerance with {name}"), move |f| end(f, TOLERANCE, was, now));
    }
    for (name, was, now) in [
        ("another number of a source and a larger one of its own", "14 mm | 5 mm [3]", "14 mm | 8 mm [4]"),
        ("bold letters and a larger number", "14 mm | 5 mm", "14 mm | **8 mm**"),
    ] {
        cases.fault(&format!("a tolerance with {name}"), &["GLA-V1"], move |f| end(f, TOLERANCE, was, now));
    }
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
