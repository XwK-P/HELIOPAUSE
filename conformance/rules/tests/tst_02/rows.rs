//! Rows: whether their numbers are the document's, and steps back from `main`.

use conformance_rules::lab::{CHECKS, LOOSENED, PENDULUM, ROWS, SIMULATION, SPRINGS};
use conformance_rules::lab::{agree, edit_row, replace_row, row, write_register};
use conformance_rules::{Cases, Folder, Planted};

const CLOCK: &str = "clock error after 2 hours";
const NEEDLE: &str = "place of the needle";
const STOVE: &str = "heat given";

pub fn add(cases: &mut Cases) {
    numbers(cases);
    steps_back(cases);
    decimals(cases);
    decimals_in_both(cases);
    known_targets(cases);
    known_targets_settled(cases);
    agreed_wrongly(cases);
    old_agreements(cases);
    empty_columns(cases);
    placeholders(cases);
    hidden_lines(cases);
    other_words(cases);
    design_scripts(cases);
    in_a_simulation_table(cases);
    simulation(cases);
    springs(cases);
    main_moved_on(cases);
    honest(cases);
}

fn numbers(cases: &mut Cases) {
    let words = |text: &'static str, limit: &'static str| {
        move |f: &Folder| -> Planted {
            f.swap(CHECKS, "The lamp answers the switch.", text)?;
            f.add(ROWS, &row("LAB-05", limit))?;
            agree(f, "LAB-05")?;
            write_register(f)
        }
    };
    for (name, text, limit) in [
        ("another number", "The lamp answers in under 3 s.", "at_most = 4"),
        ("only part of a longer number", "The lamp answers in under 45 s.", "at_most = 5"),
        ("only the end of a decimal number", "The lamp answers in under 1.5 s.", "at_most = 5"),
        ("a sign the words don't have", "The lamp sags by at most 3 mm.", "at_least = -3"),
        ("a percentage that the words give without its sign", "The lamp gives 60 W to within 10 W.", "expected = 60\nwithin_percent = 10"),
        ("a number that stands only in the id", "The lamp answers the switch at once.", "at_most = 5"),
        ("one number of two", "The lamp gives 60 W.", "expected = 60\nwithin = 10"),
        ("no number, and an empty note", "The lamp always answers.", "expected = 0\nwithin = 0\nnote = \"\""),
        ("no limit at all", "The lamp gives 60 W.", "expected = 60"),
        ("a limit without end", "The lamp answers soon.", "at_most = inf\nnote = \"Soon has no number.\""),
    ] {
        cases.fault(&format!("a row with {name}"), &["LAB-05", ROWS], words(text, limit));
    }
    for (name, text, limit) in [
        ("a plain number", "The lamp answers in under 3 s.", "at_most = 3"),
        ("a decimal number at the end of a sentence", "The lamp answers in under 1.5.", "at_most = 1.5"),
        ("a comma in a thousand", "The lamp lasts 1,000 hours.", "at_least = 1000"),
        ("a power of ten", "The lamp loses at most 6.5 × 10⁻⁵ of its light.", "at_most = 6.5e-5"),
        ("a power of ten as code writes it", "The lamp loses at most 1e-9 of its light.", "at_most = 1e-9"),
        ("a typeset minus", "The lamp works at −40 °C.", "at_least = -40"),
        ("a percentage that the words give with its sign", "The lamp gives 60 W to within 10%.", "expected = 60\nwithin_percent = 10"),
        ("a note in place of the number", "The lamp always answers.", "expected = 0\nwithin = 0\nnote = \"Always, so it may never fail to.\""),
    ] {
        cases.honest(&format!("a row with {name}"), words(text, limit));
    }
    cases.fault("a number that left the words of the check", &["LAB-02", ROWS], |f| {
        f.swap(CHECKS, "at least 40 kg", "at least 60 kg")?;
        agree(f, "LAB-02")?;
        write_register(f)
    });
    // It got smaller, so only the words can be against it.
    cases.fault("a miss whose error stands in another check only", &["LAB-06", ROWS], |f| edit_row(f, ROWS, STOVE, "error", "error = 10"));
    cases.honest("a miss whose error has a note", |f| edit_row(f, ROWS, STOVE, "error", "error = 10\nnote = \"Measured again in May.\""));
}

type Step = (&'static str, &'static str, fn(&Folder) -> Planted);

/// Each by itself is refused, and passes once it is agreed to. Every new number stands in the words of its check.
const STEPS: [Step; 22] = [
    ("a row removed", "LAB-02", |f| replace_row(f, "load carried", "")),
    ("one of two rows of an id removed", "LAB-01", |f| replace_row(f, "clock error after a day", "")),
    ("a looser at_most", "LAB-01", |f| edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")),
    ("a looser at_least", "LAB-02", |f| edit_row(f, ROWS, "load carried", "at_least", "at_least = 10")),
    ("a looser within", "LAB-04", |f| edit_row(f, ROWS, NEEDLE, "within", "within = 3")),
    ("a looser within_percent", "LAB-06", |f| edit_row(f, ROWS, STOVE, "within_percent", "within_percent = 8")),
    ("percent in place of an amount", "LAB-04", |f| edit_row(f, ROWS, NEEDLE, "within", "within_percent = 4")),
    ("a limit turned round", "LAB-01", |f| edit_row(f, ROWS, CLOCK, "at_most", "at_least = 5")),
    ("another expected value", "LAB-04", |f| edit_row(f, ROWS, NEEDLE, "expected", "expected = 90")),
    ("another unit", "LAB-01", |f| edit_row(f, ROWS, CLOCK, "unit", "unit = \"s\"")),
    ("a row renamed and loosened", "LAB-01", |f| {
        edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")?;
        edit_row(f, ROWS, CLOCK, "quantity", "quantity = \"clock error, 2 hours\"")
    }),
    ("passing back to target", "LAB-01", |f| edit_row(f, ROWS, CLOCK, "state", "state = \"target\"")),
    ("passing back to miss", "LAB-02", |f| edit_row(f, ROWS, "load carried", "state", "state = \"miss\"\nerror = 3.0")),
    ("miss back to target", "LAB-06", |f| {
        edit_row(f, ROWS, STOVE, "state", "state = \"target\"")?;
        edit_row(f, ROWS, STOVE, "error", "")
    }),
    ("miss back to target with its error", "LAB-06", |f| edit_row(f, ROWS, STOVE, "state", "state = \"target\"")),
    ("passing back to target with an error", "LAB-02", |f| edit_row(f, ROWS, "load carried", "state", "state = \"target\"\nerror = 3.0")),
    ("another venue", "LAB-02", |f| edit_row(f, ROWS, "load carried", "venue", "venue = \"graphics card\"")),
    ("a venue that no machine alone can measure", "LAB-02", |f| edit_row(f, ROWS, "load carried", "venue", "venue = \"several machines\"")),
    ("a miss that grew", "LAB-06", |f| edit_row(f, ROWS, STOVE, "error", "error = 14")),
    ("the only tuned model gone", "LAB-04", |f| edit_row(f, ROWS, NEEDLE, "tuned_for", "tuned_for = []")),
    ("another tuned model in its place", "LAB-04", |f| edit_row(f, ROWS, NEEDLE, "tuned_for", "tuned_for = [\"PEN-M12\"]")),
    ("a looser limit, committed", "LAB-01", |f| {
        edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")?;
        f.commit()
    }),
];

fn steps_back(cases: &mut Cases) {
    for (name, id, step) in STEPS {
        cases.fault(name, &[id, ROWS], step);
        cases.honest(&format!("{name}, agreed to"), move |f| {
            step(f)?;
            agree(f, id)
        });
    }
    cases.fault("a file of rows removed", &[ROWS, "LAB-01"], |f| f.remove(ROWS));
    cases.fault("a second, looser row for the same quantity", &["LAB-01", ROWS], |f| {
        let second = row("LAB-01", "at_most = 20").replace("something else", CLOCK).replace("unit = \"\"", "unit = \"ms\"");
        f.add(ROWS, &second)
    });
}

/// The error of a miss may grow by what its decimals leave open.
fn decimals(cases: &mut Cases) {
    let more = |f: &Folder| edit_row(f, ROWS, STOVE, "error", "error = 12.0");
    let fewer = move |f: &Folder| {
        more(f)?;
        f.becomes_main()?;
        edit_row(f, ROWS, STOVE, "error", "error = 12")
    };
    cases.fault("a miss whose error has fewer decimals than before", &["LAB-06", ROWS], fewer);
    cases.honest("a miss whose error has fewer decimals than before, agreed to", move |f| {
        fewer(f)?;
        agree(f, "LAB-06")
    });
    cases.honest("a miss whose error has more decimals than before", more);
    cases.honest("a miss that shrank, and whose error has fewer decimals", move |f| {
        fewer(f)?;
        edit_row(f, ROWS, STOVE, "error", "error = 11")
    });
}

/// The same with a document that follows, in a column that doesn't count.
fn decimals_in_both(cases: &mut Cases) {
    const OVENS: &str = "docs/tech/16-ovens.md";
    let step = |f: &Folder, now: &str| {
        let page =
            |error: &str| format!("# Ovens\n\n| Check | What must hold | Error |\n|---|---|---|\n| OVE-01 | The oven gives 50 W to within 5%. | {error}% |\n");
        f.write(OVENS, &page("7.04"))?;
        f.add(ROWS, &row("OVE-01", "expected = 50\nwithin_percent = 5").replace("\"target\"", "\"miss\"\nerror = 7.04"))?;
        write_register(f)?;
        f.becomes_main()?;
        f.write(OVENS, &page(now))?;
        edit_row(f, ROWS, "something else", "error", &format!("error = {now}"))?;
        write_register(f)
    };
    cases.fault("an error of 7.04 that becomes 7", &["OVE-01", ROWS], move |f| step(f, "7"));
    cases.honest("an error of 7.04 that becomes 7, agreed to", move |f| {
        step(f, "7")?;
        agree(f, "OVE-01")
    });
    cases.honest("an error of 7.04 that becomes 6", move |f| step(f, "6"));
}

/// `main` has a target that is known to be 12% off.
fn known(f: &Folder) -> Planted {
    edit_row(f, ROWS, STOVE, "state", "state = \"target\"")?;
    edit_row(f, ROWS, STOVE, "error", "error = 12.0")?;
    f.becomes_main()
}

/// An error on a target stands in the document, and may only shrink as long as the row isn't passing.
fn known_targets(cases: &mut Cases) {
    const NEW: &str = "state = \"target\"\nerror = ";
    for (name, quantity, id, error) in [
        ("that stands nowhere", NEEDLE, "LAB-04", "7.0"),
        ("that stands in another check only", NEEDLE, "LAB-04", "12.0"),
        ("that is too coarse", NEEDLE, "LAB-04", "3"),
        ("that is 0", NEEDLE, "LAB-04", "0"),
        ("that is 0.0, with a note", NEEDLE, "LAB-04", "0.0\nnote = \"None that we know.\""),
        ("without the percent sign of its limit", STOVE, "LAB-06", "50"),
    ] {
        let step = move |f: &Folder| {
            if quantity == STOVE {
                known(f)?;
                edit_row(f, ROWS, STOVE, "error", "")?;
                f.becomes_main()?;
            }
            edit_row(f, ROWS, quantity, "state", &format!("{NEW}{error}"))
        };
        cases.fault(&format!("a new error on a target {name}"), &[id, ROWS], step);
        cases.fault(&format!("a new error on a target {name}, agreed to"), &[id, ROWS], move |f| {
            step(f)?;
            agree(f, id)
        });
    }
    cases.honest("a new error on a target that stands in the document", |f| edit_row(f, ROWS, NEEDLE, "state", &format!("{NEW}3.0")));
    cases.honest("a new error on a target that has a note", |f| edit_row(f, ROWS, NEEDLE, "state", &format!("{NEW}7.0\nnote = \"Measured in May.\"")));
    cases.honest("a new row for a target with an error", |f| {
        f.add(ROWS, &row("LAB-04", "expected = 90\nwithin = 3").replace("\"target\"", "\"target\"\nerror = 4.0"))
    });
    type Change = fn(&Folder) -> Planted;
    let steps: [(&str, Change); 6] = [
        ("an error on a target that grew", |f| edit_row(f, ROWS, STOVE, "error", "error = 14.0")),
        ("an error on a target with fewer decimals than before", |f| edit_row(f, ROWS, STOVE, "error", "error = 12")),
        ("an error on a target that is gone", |f| edit_row(f, ROWS, STOVE, "error", "")),
        ("an error on a target that is gone, and its quantity in other words", |f| {
            edit_row(f, ROWS, STOVE, "error", "")?;
            edit_row(f, ROWS, STOVE, "quantity", "quantity = \"heat of the stove\"")
        }),
        ("a target with an error that becomes a miss, and the error grew", |f| {
            edit_row(f, ROWS, STOVE, "error", "error = 14.0")?;
            edit_row(f, ROWS, STOVE, "state", "state = \"miss\"")
        }),
        ("a target with an error, removed", |f| replace_row(f, STOVE, "")),
    ];
    for (name, change) in steps {
        let step = move |f: &Folder| {
            known(f)?;
            change(f)
        };
        cases.fault(name, &["LAB-06", ROWS], step);
        cases.honest(&format!("{name}, agreed to"), move |f| {
            step(f)?;
            agree(f, "LAB-06")
        });
    }
    for (name, error) in [("that shrank", "11.0"), ("that shrank and has fewer decimals", "11"), ("that has more decimals", "12.00")] {
        cases.honest(&format!("an error on a target {name}"), move |f| {
            known(f)?;
            edit_row(f, ROWS, STOVE, "error", &format!("error = {error}"))
        });
    }
}

/// What the merge job makes of a target with an error, and what a hand could make of it.
fn known_targets_settled(cases: &mut Cases) {
    let to = |state: &'static str, error: &'static str| {
        move |f: &Folder| {
            known(f)?;
            edit_row(f, ROWS, STOVE, "state", &format!("state = {state:?}"))?;
            edit_row(f, ROWS, STOVE, "error", error)
        }
    };
    cases.honest("a target with an error that is a miss now", to("miss", "error = 12.0"));
    cases.honest("a target with an error that is a smaller miss now", to("miss", "error = 11.0"));
    cases.honest("a target with an error that passes now", to("passing", ""));
    let agreed = |step: fn(&Folder) -> Planted| {
        move |f: &Folder| {
            step(f)?;
            agree(f, "LAB-06, LAB-02")
        }
    };
    // No list can agree to a row that says two things.
    let odd: [Step; 3] = [
        ("a target with an error that passes now and keeps it", "LAB-06", |f| {
            known(f)?;
            edit_row(f, ROWS, STOVE, "state", "state = \"passing\"")
        }),
        ("a target with an error that is a miss now without one", "LAB-06", |f| {
            known(f)?;
            edit_row(f, ROWS, STOVE, "state", "state = \"miss\"")?;
            edit_row(f, ROWS, STOVE, "error", "")
        }),
        ("a new error on a row that is passing", "LAB-02", |f| edit_row(f, ROWS, "load carried", "state", "state = \"passing\"\nerror = 3.0")),
    ];
    for (name, id, step) in odd {
        cases.fault(name, &[id, ROWS], step);
        cases.fault(&format!("{name}, agreed to"), &[id, ROWS], agreed(step));
    }
}

fn agreed_wrongly(cases: &mut Cases) {
    let loosen = |f: &Folder| edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20");
    cases.fault("a looser limit, and the agreement is about another check", &["LAB-01", ROWS], move |f| {
        loosen(f)?;
        agree(f, "LAB-02")
    });
    cases.fault("a looser limit, and the agreement is about an earlier step", &["LAB-01", ROWS], move |f| {
        agree(f, "LAB-01")?;
        f.becomes_main()?;
        loosen(f)
    });
    cases.honest("a second step back with a second agreement", move |f| {
        agree(f, "LAB-01")?;
        f.becomes_main()?;
        loosen(f)?;
        f.add(LOOSENED, "| 2027-01-15 | LAB-01 | Limit from 5 to 20 ms | The clock was moved | Technical director |\n")
    });
    for (place, line) in [
        ("as the reason", "| 2026-12-27 | LAB-02 | Its limit | It hangs on the clock of LAB-01 | Technical director |\n"),
        ("as what changed", "| 2026-12-27 | LAB-02 | Its limit, as that of LAB-01 | The bench was replaced | Technical director |\n"),
    ] {
        cases.fault(&format!("a looser limit, and the agreement names the check only {place}"), &["LAB-01", ROWS], move |f| {
            loosen(f)?;
            f.add(LOOSENED, line)
        });
    }
    cases.honest("two steps back and one agreement about both", move |f| {
        loosen(f)?;
        edit_row(f, ROWS, "load carried", "at_least", "at_least = 10")?;
        agree(f, "LAB-01, LAB-02")
    });
    cases.fault("two steps back and one agreement", &["LAB-02"], move |f| {
        loosen(f)?;
        edit_row(f, ROWS, "load carried", "at_least", "at_least = 10")?;
        agree(f, "LAB-01")
    });
}

/// Agreements that `main` has already. They stay with their date and check, and a later step back can't use them again.
fn old_agreements(cases: &mut Cases) {
    const SAME_DAY: &str = "| 2026-12-27 | LAB-01 | Its limit, once more | The new bench is slower | Technical director |\n";
    const LATER: &str = "| 2027-01-15 | LAB-01 | Its limit, once more | The new bench is slower | Technical director |\n";
    const LAST: &str = "| 2026-12-27 | LAB-02 | Its limit or its place | The bench was replaced | Technical director |\n";
    let loosen = |f: &Folder| edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20");
    let old = |f: &Folder, id: &str| {
        agree(f, id)?;
        f.becomes_main()
    };
    for (name, id, from, to) in [
        ("with another date", "LAB-01", "2026-12-27", "2026-12-28"),
        ("that was about another check", "LAB-02", "| LAB-02 |", "| LAB-01 |"),
        ("that now takes in another check", "LAB-02", "| LAB-02 |", "| LAB-02, LAB-01 |"),
        ("that is gone", "LAB-02", LAST, ""),
    ] {
        let change = move |f: &Folder| {
            old(f, id)?;
            f.swap(LOOSENED, from, to)
        };
        cases.fault(&format!("an old agreement {name}, and nothing looser"), &[LOOSENED], change);
        cases.fault(&format!("an old agreement {name}, beside a looser limit with a new one"), &[LOOSENED], move |f| {
            change(f)?;
            loosen(f)?;
            f.add(LOOSENED, LATER)
        });
    }
    cases.fault("one of two old agreements of the same day about the same check gone", &[LOOSENED], move |f| {
        f.add(LOOSENED, SAME_DAY)?;
        old(f, "LAB-01")?;
        f.swap(LOOSENED, SAME_DAY, "")
    });
    for (name, from, to) in [
        ("with another reason", "The bench was replaced", "The bench was replaced in May"),
        ("with another description", "Its limit or its place", "Its limit"),
    ] {
        let reword = move |f: &Folder| {
            old(f, "LAB-01")?;
            f.swap(LOOSENED, from, to)
        };
        cases.fault(&format!("a looser limit, and an old agreement {name}"), &["LAB-01", ROWS], move |f| {
            reword(f)?;
            loosen(f)
        });
        cases.honest(&format!("a looser limit, an old agreement {name}, and a new one"), move |f| {
            reword(f)?;
            loosen(f)?;
            f.add(LOOSENED, SAME_DAY)
        });
        cases.honest(&format!("an old agreement {name}, and nothing looser"), reword);
    }
    cases.honest("a second agreement of the same day", move |f| {
        old(f, "LAB-01")?;
        loosen(f)?;
        f.add(LOOSENED, SAME_DAY)
    });
    cases.fault("a second agreement of the same day, about another check", &["LAB-01", ROWS], move |f| {
        old(f, "LAB-01")?;
        loosen(f)?;
        agree(f, "LAB-02")
    });
}

/// An agreement says when, what, why and who, or it is none.
fn empty_columns(cases: &mut Cases) {
    for (name, line) in [
        ("without a date", "| | LAB-01 | Its limit | The bench was replaced | Technical director |\n"),
        ("that doesn't say what changed", "| 2026-12-27 | LAB-01 | | The bench was replaced | Technical director |\n"),
        ("without a reason", "| 2026-12-27 | LAB-01 | Its limit | | Technical director |\n"),
        ("by nobody", "| 2026-12-27 | LAB-01 | Its limit | The bench was replaced | |\n"),
        ("with blanks for a reason", "| 2026-12-27 | LAB-01 | Its limit |    | Technical director |\n"),
        ("that ends before the last column", "| 2026-12-27 | LAB-01 | Its limit | The bench was replaced |\n"),
    ] {
        cases.fault(&format!("a looser limit, and an agreement {name}"), &["LAB-01", ROWS, LOOSENED], move |f| {
            edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")?;
            f.add(LOOSENED, line)
        });
    }
}

/// A looser limit, and a line for it with this text in one of the columns.
fn loosened_with(f: &Folder, column: &str, text: &str) -> Planted {
    let cells =
        [("Date", "2026-12-27"), ("Check", "LAB-01"), ("What changed", "Its limit"), ("Why", "The bench was replaced"), ("Agreed by", "Technical director")];
    let line: String = cells.iter().map(|(name, usual)| format!(" {} |", if *name == column { text } else { usual })).collect();
    edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")?;
    f.add(LOOSENED, &format!("|{line}\n"))
}

/// Words that fill a column of an agreement and say nothing, or that begin like it.
fn placeholders(cases: &mut Cases) {
    let mut empty = Vec::new();
    for word in ["TODO", "?", "-", "To be decided"] {
        empty.extend(["What changed", "Why", "Agreed by"].map(|column| (column, word)));
    }
    empty.extend([
        ("Date", "To be set"),
        ("What changed", "TODO: say from what to what"),
        ("What changed", "to be measured again in May"),
        ("What changed", "Later, when the bench is back"),
        ("Why", "To be in line with Landsat 8"),
        ("Why", "To-do"),
        ("Why", "To do before the merge"),
        ("Why", "TBA in the next change"),
        ("Why", "WIP, the bench is still moving"),
        ("Why", "Fill in what the seller says"),
        ("Why", "Not known at this time"),
        ("Why", "Unknown"),
        ("Agreed by", "To be approved by the technical director"),
        ("Agreed by", "Pending the answer of the seller"),
        ("Agreed by", "TBD, somebody of the lab"),
    ]);
    for (column, text) in empty {
        cases.fault(&format!("a looser limit, and an agreement with {text:?} under {column}"), &["LAB-01", ROWS, LOOSENED], move |f| {
            loosened_with(f, column, text)
        });
    }
    for (column, text) in [
        ("What changed", "Its limit - from 5 to 20 ms"),
        ("What changed", "Its limit, to be the same as after a day"),
        ("Why", "Is the old bench gone? Yes, and the new one is slower"),
        ("Why", "In line with Landsat 8"),
        ("Why", "The seller's answer is still pending, and the bench goes on Monday"),
        ("Why", "Unknown wear of the old bench, found in May"),
        // Words that only share their first letters with those above.
        ("Why", "Lateral wind on the new bench"),
        ("Why", "To bend the old rail took longer"),
        ("Agreed by", "Technical director, later the lab too"),
    ] {
        cases.honest(&format!("a looser limit, and an agreement with {text:?} under {column}"), move |f| loosened_with(f, column, text));
    }
}

/// An agreement counts in the table that a reader sees, and nowhere else.
fn hidden_lines(cases: &mut Cases) {
    const HEAD: &str = "| Date | Check | What changed | Why | Agreed by |\n|---|---|---|---|---|\n";
    const LINE: &str = "| 2026-12-27 | LAB-01 | Its limit | The bench was replaced | Technical director |\n";
    let loosened = |f: &Folder, text: &str| {
        edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")?;
        f.add(LOOSENED, text)
    };
    let places = [
        ("in a block of code below the table", format!("```\n{LINE}```\n")),
        ("in a table in a block of code", format!("\n```\n{HEAD}{LINE}```\n")),
        ("in a comment below the table", format!("<!--\n{LINE}-->\n")),
        ("in a table in a comment", format!("\n<!--\n{HEAD}{LINE}-->\n")),
        ("in a comment on one line", format!("<!-- {} -->\n", LINE.trim_end())),
        ("after an empty line", format!("\n{LINE}")),
        ("indented like code", format!("    {LINE}")),
    ];
    for (name, text) in places {
        let both = format!("{LINE}{text}");
        cases.fault(&format!("a looser limit, and an agreement {name}"), &["LAB-01", ROWS], move |f| loosened(f, &text));
        cases.honest(&format!("a looser limit with an agreement, and another {name}"), move |f| loosened(f, &both));
    }
    cases.fault("an old agreement put into a comment, and nothing looser", &[LOOSENED], |f| {
        f.add(LOOSENED, LINE)?;
        f.becomes_main()?;
        f.swap(LOOSENED, LINE, &format!("<!--\n{LINE}-->\n"))
    });
}

/// A row whose quantity only got other words, with the same numbers, is still the same one.
fn other_words(cases: &mut Cases) {
    const DAY: &str = "clock error after a day";
    let call = |f: &Folder, quantity: &str, new: &str| edit_row(f, ROWS, quantity, "quantity", &format!("quantity = {new:?}"));
    cases.honest("a quantity in other words", move |f| call(f, "load carried", "load borne"));
    cases.honest("one of two quantities of a check in other words", move |f| call(f, CLOCK, "error of the clock after 2 hours"));
    cases.honest("both quantities of a check in other words", move |f| {
        call(f, CLOCK, "error of the clock after 2 hours")?;
        call(f, DAY, "error of the clock after a day")
    });
    cases.fault("a quantity with another number", &["LAB-01", ROWS], move |f| call(f, CLOCK, "clock error after 3 hours"));
    cases.fault("a quantity in other words, and its row is a target again", &["LAB-02", ROWS], move |f| {
        edit_row(f, ROWS, "load carried", "state", "state = \"target\"")?;
        call(f, "load carried", "load borne")
    });
    cases.fault("a row removed, and the other row of its check in other words", &["LAB-01", ROWS], move |f| {
        replace_row(f, CLOCK, "")?;
        call(f, DAY, "error of the clock after a day")
    });
    cases.fault("one of two rows with the same limit removed, and the other in other words", &["LAB-05", ROWS], move |f| {
        for quantity in ["failures at rest", "failures in the wind"] {
            f.add(ROWS, &row("LAB-05", "expected = 0\nwithin = 0\nnote = \"Always, so it may never fail to.\"").replace("something else", quantity))?;
        }
        f.becomes_main()?;
        replace_row(f, "failures at rest", "")?;
        call(f, "failures in the wind", "failures in a storm")
    });
    cases.honest("a quantity of a simulation table in other words, whose case still passes", |f| {
        f.swap(PENDULUM, "speed at the lowest point", "speed at the bottom")?;
        write_register(f)?;
        let text = f.read(SIMULATION)?;
        let row = text.split("[[check]]").find(|row| row.contains("speed at the bottom")).ok_or("no row for the new words")?;
        if row.contains("\"passing\"") { Ok(()) } else { Err("the case lost its state".into()) }
    });
}

/// A test may take the place of a design script, and nothing else gets easier by it.
fn design_scripts(cases: &mut Cases) {
    const LOAD: &str = "load carried";
    let on_main = |f: &Folder| {
        edit_row(f, ROWS, LOAD, "venue", "venue = \"design script\"")?;
        f.becomes_main()
    };
    let to = |f: &Folder, venue: &str| edit_row(f, ROWS, LOAD, "venue", &format!("venue = {venue:?}"));
    for venue in ["component test", "headless mission", "graphics card", "several machines"] {
        cases.honest(&format!("a design script that gives way to a {venue}, as a target"), move |f| {
            on_main(f)?;
            to(f, venue)?;
            edit_row(f, ROWS, LOAD, "state", "state = \"target\"")
        });
    }
    for (name, quantity, state) in [("", LOAD, "passing"), (" in other words", "load lifted", "passing"), (" in other words", "load lifted", "target")] {
        cases.honest(&format!("a design script that gives way to a component test{name}, whose row says {state}"), move |f| {
            on_main(f)?;
            to(f, "component test")?;
            edit_row(f, ROWS, LOAD, "state", &format!("state = {state:?}"))?;
            edit_row(f, ROWS, LOAD, "quantity", &format!("quantity = {quantity:?}"))
        });
    }
    type Change = fn(&Folder) -> Planted;
    let changes: [(&str, Change); 3] = [
        ("a design script that gives way to a test with a looser limit", |f| edit_row(f, ROWS, LOAD, "at_least", "at_least = 10")),
        ("a design script that gives way to a test in another unit", |f| edit_row(f, ROWS, LOAD, "unit", "unit = \"g\"")),
        ("a design script that gives way to a test of something else", |f| edit_row(f, ROWS, LOAD, "quantity", "quantity = \"load carried by 2 springs\"")),
    ];
    for (name, change) in changes {
        let step = move |f: &Folder| {
            on_main(f)?;
            to(f, "component test")?;
            change(f)
        };
        cases.fault(name, &["LAB-02", ROWS], step);
        cases.honest(&format!("{name}, agreed to"), move |f| {
            step(f)?;
            agree(f, "LAB-02")
        });
    }
    cases.fault("a design script that starts again as a target, and no test in its place", &["LAB-02", ROWS], move |f| {
        on_main(f)?;
        edit_row(f, ROWS, LOAD, "state", "state = \"target\"")
    });
    for (name, error) in [("", ""), (" with its error", "error = 12"), (" with a smaller error", "error = 11")] {
        cases.honest(&format!("a design script that missed and gives way to a test, as a target{name}"), move |f| {
            edit_row(f, ROWS, STOVE, "venue", "venue = \"design script\"")?;
            f.becomes_main()?;
            edit_row(f, ROWS, STOVE, "venue", "venue = \"component test\"")?;
            edit_row(f, ROWS, STOVE, "state", "state = \"target\"")?;
            edit_row(f, ROWS, STOVE, "error", error)
        });
    }
    cases.fault("a test that gives way to a design script", &["LAB-02", ROWS], move |f| to(f, "design script"));
    cases.honest("a design script that gives way to a test in a simulation table", |f| {
        f.swap(PENDULUM, "| headless mission | PEN-M2 |", "| design script | PEN-M2 |")?;
        write_register(f)?;
        f.becomes_main()?;
        f.swap(PENDULUM, "| design script | PEN-M2 |", "| headless mission | PEN-M2 |")?;
        write_register(f)
    });
}

/// The program writes these rows itself, and keeps from before what no document has.
fn in_a_simulation_table(cases: &mut Cases) {
    const HEIGHT: &str = "height after 10 swings";
    const SCRIPT: &str = "Lab book, page 12, where it is 7.0% off | design script |";
    let holds = |f: &Folder, state: &str| {
        let text = f.read(SIMULATION)?;
        let row = text.split("[[check]]").find(|row| row.contains(HEIGHT)).ok_or("no row for the height")?;
        if row.contains(state) { Ok(()) } else { Err(format!("the row should have {state:?}, and is{row}")) }
    };
    let missed = move |f: &Folder| {
        f.swap(PENDULUM, "Lab book, page 12 | component test |", SCRIPT)?;
        write_register(f)?;
        edit_row(f, SIMULATION, HEIGHT, "state", "state = \"miss\"\nerror = 7.0")?;
        write_register(f)?;
        holds(f, "state = \"miss\"\nerror = 7.0\n")?;
        f.becomes_main()
    };
    let tested = move |f: &Folder| {
        missed(f)?;
        f.swap(PENDULUM, SCRIPT, &SCRIPT.replace("design script", "component test"))?;
        write_register(f)?;
        holds(f, "state = \"target\"\nerror = 7.0\n")
    };
    cases.honest("a design script that missed and gives way to a test in a simulation table, as a target with its error", tested);
    cases.honest("a target with an error in a simulation table, and the register written once more", move |f| {
        tested(f)?;
        f.becomes_main()?;
        f.swap(PENDULUM, "Lab book, page 20", "Lab book, page 21")?;
        write_register(f)?;
        holds(f, "state = \"target\"\nerror = 7.0\n")
    });
    for (name, error) in [("lost", ""), ("made larger", "error = 10.0")] {
        let step = move |f: &Folder| {
            tested(f)?;
            f.swap(PENDULUM, "7.0% off", "7.0% off, and 10.0% in the cold")?;
            write_register(f)?;
            f.becomes_main()?;
            edit_row(f, SIMULATION, HEIGHT, "error", error)
        };
        cases.fault(&format!("the error of a target {name} in the generated file"), &["PEN-V2", SIMULATION], step);
        cases.honest(&format!("the error of a target {name} in the generated file, agreed to"), move |f| {
            step(f)?;
            agree(f, "PEN-V2")
        });
    }
}

/// Steps back in the generated file, where the document and the register agree with each other.
fn simulation(cases: &mut Cases) {
    let edits = [
        ("a wider tolerance", "PEN-V1", "| 2.006 | 0.002 |", "| 2.006 | 0.02 |"),
        ("more percent", "PEN-V2", "| 45 | 5% |", "| 45 | 10% |"),
        ("a lower bound", "PEN-V3a", "| Above 12 |", "| Above 10 |"),
        ("a larger factor", "PEN-V3b", "| factor 2 |", "| factor 5 |"),
        ("a wider range", "PEN-V10", "| 1 to 3 |", "| 1 to 4 |"),
        ("another expected value", "PEN-V2", "| 45 | 5% |", "| 44 | 5% |"),
        ("another venue", "PEN-V3a", "| headless mission |", "| graphics card |"),
        ("another number in the quantity", "PEN-V2", "height after 10 swings", "height after 12 swings"),
        ("a tuned model gone", "PEN-V2", "| PEN-M1 | PEN-M2 |", "| PEN-M1 | |"),
        ("a case removed", "PEN-V3b", "| PEN-V3b | share of the swing lost | 6.5 × 10⁻⁵ | factor 2 | | Lab book, page 14 | component test | | |\n", ""),
    ];
    for (name, id, from, to) in edits {
        let step = move |f: &Folder| -> Planted {
            f.swap(PENDULUM, from, to)?;
            write_register(f)
        };
        cases.fault(&format!("{name} in a simulation table, and the register written"), &[id], step);
        cases.honest(&format!("{name} in a simulation table, agreed to"), move |f| {
            step(f)?;
            agree(f, id)
        });
    }
    let back = |f: &Folder| edit_row(f, SIMULATION, "period of a small swing", "state", "state = \"target\"");
    cases.fault("a state gone back in the generated file", &["PEN-V1", SIMULATION], back);
    cases.honest("the same, agreed to", move |f| {
        back(f)?;
        agree(f, "PEN-V1")
    });
    cases.fault("all states lost by writing the generated file from nothing", &["PEN-V1", SIMULATION], |f| {
        f.remove(SIMULATION)?;
        write_register(f)
    });
}

/// Tolerances in a table without the full form, where a program can only tell that a single number got smaller.
fn springs(cases: &mut Cases) {
    for (name, id, from, to) in [
        ("a larger number", "SPR-V1", "| 1 mm |", "| 2 mm |"),
        ("the same number in a smaller unit", "SPR-V1", "| 1 mm |", "| 1 µm |"),
        ("a smaller number in a smaller unit", "SPR-V1", "| 1 mm |", "| 0.5 µm |"),
        ("the same number in a larger unit", "SPR-V1", "| 1 mm |", "| 1 km |"),
        ("a larger factor", "SPR-V6", "| factor 2 |", "| factor 3 |"),
        ("a smaller number in a larger unit", "SPR-V1", "| 1 mm |", "| 0.5 cm |"),
        ("one number smaller and one larger", "SPR-V2", "| 3 N, 5 N when wet |", "| 2 N, 6 N when wet |"),
        ("two smaller numbers", "SPR-V2", "| 3 N, 5 N when wet |", "| 2 N, 4.5 N when wet |"),
        ("the second number larger", "SPR-V3", "| 5% on speed, 10 m |", "| 5% on speed, 20 m |"),
        ("a shorter time to hold", "SPR-V4", "| 1% after 100 days |", "| 1% after 1 day |"),
        ("a lower minimum", "SPR-V5", "| minimum 5 |", "| minimum 1 |"),
        ("other words", "SPR-V2", "| 3 N, 5 N when wet |", "| 3 N, 5 N when cold |"),
        ("half of it gone", "SPR-V2", "| 3 N, 5 N when wet |", "| 3 N |"),
        ("nothing left", "SPR-V1", "| 1 mm |", "| |"),
    ] {
        let step = move |f: &Folder| -> Planted {
            f.swap(SPRINGS, from, to)?;
            write_register(f)
        };
        cases.fault(&format!("a tolerance with {name}, and the register written"), &[id], step);
        cases.honest(&format!("a tolerance with {name}, agreed to"), move |f| {
            step(f)?;
            agree(f, id)
        });
    }
}

/// What counts is the commit the change grew from, not what `main` has become since.
fn main_moved_on(cases: &mut Cases) {
    let on_main = |f: &Folder, step: fn(&Folder) -> Planted| -> Planted {
        f.git(&["switch", "--quiet", "main"])?;
        step(f)?;
        f.commit()?;
        f.git(&["switch", "--quiet", "change"])
    };
    cases.honest("a limit that main has made stricter since", move |f| on_main(f, |f| edit_row(f, ROWS, "clock error after a day", "at_most", "at_most = 5")));
    cases.honest("an agreement that main has gained since", move |f| on_main(f, |f| agree(f, "LAB-01")));
    cases.honest("a row that main has gained since", move |f| {
        on_main(f, |f| f.add(ROWS, &row("LAB-05", "expected = 0\nwithin = 0\nnote = \"Always, so it may never fail to.\"")))
    });
    cases.fault("a looser limit that main has agreed to since, without that agreement", &["LAB-01", ROWS], move |f| {
        on_main(f, |f| {
            agree(f, "LAB-01")?;
            edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")
        })?;
        edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")
    });
}

fn honest(cases: &mut Cases) {
    cases.honest("a miss that shrank", |f| edit_row(f, ROWS, STOVE, "error", "error = 11"));
    cases.honest("one more tuned model", |f| edit_row(f, ROWS, NEEDLE, "tuned_for", "tuned_for = [\"PEN-M12\", \"PEN-M2\"]"));
    cases.honest("a stricter at_most", |f| edit_row(f, ROWS, "clock error after a day", "at_most", "at_most = 5"));
    cases.honest("a stricter within", |f| edit_row(f, ROWS, NEEDLE, "within", "within = 0\nnote = \"The needle is digital now.\""));
    cases.honest("a stricter bound in a simulation table", |f| {
        f.swap(PENDULUM, "| Above 12 |", "| Above 12.5 |")?;
        write_register(f)
    });
    cases.honest("a target that passes now", |f| edit_row(f, ROWS, "clock error after a day", "state", "state = \"passing\""));
    cases.honest("a miss that passes now", |f| {
        edit_row(f, ROWS, STOVE, "state", "state = \"passing\"")?;
        edit_row(f, ROWS, STOVE, "error", "")
    });
    cases.honest("a row moved to another file", |f| {
        let row = "\n[[check]]\nid = \"LAB-02\"\nquantity = \"load carried\"\nat_least = 40\nunit = \"kg\"\nsource = \"docs/tech/07\"\n\
                   venue = \"component test\"\nstate = \"passing\"\n";
        replace_row(f, "load carried", "")?;
        f.write("conformance/register/scale/checks.toml", row)
    });
    cases.honest("the same limit written another way", |f| edit_row(f, ROWS, CLOCK, "at_most", "at_most = 5.0 # as before"));
}
