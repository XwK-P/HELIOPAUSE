//! Ids and the words of checks: what the documents say and what the register has.

use conformance_rules::lab::{CHECKS, LOOSENED, PENDULUM, PUMP, ROOMS, ROWS, SIMULATION, SPRINGS, TESTS};
use conformance_rules::lab::{agree, edit_row, row, tests, write_register};
use conformance_rules::{Cases, Folder, Planted};

pub fn add(cases: &mut Cases) {
    not_registered(cases);
    tables(cases);
    forms(cases);
    beside_ids(cases);
    in_code(cases);
    at_the_edge_of_code(cases);
    in_comments(cases);
    defined_twice(cases);
    changed_only_there(cases);
    numbers_changed(cases);
    behind_links(cases);
    changed_and_written(cases);
    unknown(cases);
    known(cases);
}

fn not_registered(cases: &mut Cases) {
    cases.fault("a new id in a document", &["LAB-07", CHECKS], |f| f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. | |\n| LAB-06 |"));
    cases.fault("a new id with a letter beside one that is there", &["PEN-V3c"], |f| {
        f.swap(PENDULUM, "| PEN-V10 |", "| PEN-V3c | loss of swing | 7 | 1% | | Lab book | component test | | |\n| PEN-V10 |")
    });
    cases.fault("a new document with a new area", &["GAR-01", "docs/tech/09-garden.md"], |f| {
        f.write("docs/tech/09-garden.md", "# The garden\n\n| Id | Check |\n|---|---|\n| GAR-01 | The gate shuts. |\n")
    });
    cases.fault("a new id, committed", &["LAB-07", CHECKS], |f| {
        f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. | |\n| LAB-06 |")?;
        f.commit()
    });
}

const GARDEN: &str = "docs/tech/09-garden.md";

/// A document with one table, whose first column has this name and holds this.
fn garden(header: &str, first: &str) -> String {
    format!("# The garden\n\n| {header} | What must hold |\n|---|---|\n| {first} | The gate shuts. |\n")
}

/// Which tables define checks, and how an id may be written there.
fn tables(cases: &mut Cases) {
    for header in ["ID", "Case", "Check", "Check ID", "Test", "Target", "**ID**", "`Check ID`", "*Test*"] {
        let text = garden(header, "GAR-01");
        cases.fault(&format!("a table under {header}, not registered"), &["GAR-01"], move |f| f.write(GARDEN, &text));
        let text = garden(header, "LAB-31");
        cases.honest(&format!("a table under {header}, registered and used"), move |f| {
            f.write(GARDEN, &text)?;
            f.add(PUMP, "// Held to LAB-31.\n")?;
            write_register(f)
        });
    }
    for (name, first) in [("a link", "[GAR-01](#gar-01)"), ("an anchor", "<a id=\"gar-01\"></a>GAR-01"), ("two stars", "**GAR-01**")] {
        let text = garden("ID", first);
        cases.fault(&format!("an id with {name}, not registered"), &["GAR-01"], move |f| f.write(GARDEN, &text));
    }
    for (name, first) in [("a link", "[LAB-31](#lab-31)"), ("an anchor", "<a id=\"lab-31\"></a>LAB-31")] {
        let text = garden("ID", first);
        cases.honest(&format!("an id with {name}, registered and used"), move |f| {
            f.write(GARDEN, &text)?;
            f.add(PUMP, "// Held to LAB-31.\n")?;
            write_register(f)
        });
    }
    for (name, header, id, next) in [
        ("of a new subject", "Probe", "GAR-01", "GAR-02"),
        ("of a known subject", "Probe", "LAB-41", "LAB-42"),
        ("under no header", "", "GAR-01", "GAR-02"),
        ("with a V", "Probe", "GAR-V3", "GAR-V4"),
        ("with a T", "Probe", "GAR-T3", "GAR-T4"),
        ("with a V and a letter at the end", "Probe", "GAR-V3a", "GAR-V3b"),
    ] {
        let text = garden(header, id) + &format!("| {next} | The hedge is cut. |\n");
        cases.fault(&format!("a table that seems to define ids {name}, and can't be read"), &[GARDEN, id], move |f| f.write(GARDEN, &text));
    }
    for (name, id) in [
        ("ids that other tables define", "LAB-05"),
        ("ids with a V that other tables define", "PEN-V3a"),
        ("lamps whose names only look like ids", "RS-232"),
        ("heights, which are no checks", "GLO-30"),
        ("places, which are no checks", "WGS-84"),
        ("numbers of a new subject that don't start with 0", "GAR-10"),
    ] {
        cases.honest(&format!("a table of {name}"), move |f| f.write(GARDEN, &garden("Probe", id)));
    }
    cases.honest("a table without ids", |f| f.write(GARDEN, &garden("Probe", "The north gate")));
    cases.honest("a row that can't be read in a table that can", |f| {
        f.add(PENDULUM, "| PEN-V12 | drift by night | about 7 | 2% | m | Lab book | component test | | |\n")?;
        write_register(f)
    });
}

/// What an id looks like, and what was meant to be one.
fn forms(cases: &mut Cases) {
    for (cell, last) in [
        ("GAR-V4", "GAR-V4"),
        ("GAR-T4", "GAR-T4"),
        ("GAR-V4e", "GAR-V4e"),
        ("GAR-V4ef", "GAR-V4ef"),
        ("GAR-V4C", "GAR-V4C"),
        ("GAR-V4eC", "GAR-V4eC"),
        ("GAR-04eC", "GAR-04eC"),
        ("GAR-V4a, b", "GAR-V4b"),
        ("GAR-V4fC, N, O", "GAR-V4fO"),
        ("GAR-01, 02", "GAR-02"),
        ("GAR-V3, V4", "GAR-V4"),
        ("GAR-V9a–d", "GAR-V9c"),
    ] {
        let text = garden("Case", cell);
        cases.fault(&format!("the id {cell}, not registered"), &[last, GARDEN], move |f| f.write(GARDEN, &text));
        let text = garden("Case", cell);
        cases.honest(&format!("the id {cell}, registered and used"), move |f| {
            f.write(GARDEN, &text)?;
            f.add(PUMP, &format!("// Held to {last}.\n"))?;
            write_register(f)
        });
    }
    for id in ["GAR-V4fH", "GAR-V4N"] {
        cases.fault(&format!("the id {id} in code, where only GAR-V4fC, N and O are defined"), &[PUMP], move |f| {
            f.write(GARDEN, &garden("Case", "GAR-V4fC, N, O"))?;
            f.add(PUMP, &format!("// Held to {id}.\n"))?;
            write_register(f)
        });
    }
    for id in ["GAR-V4", "GAR-V4f"] {
        cases.honest(&format!("the id {id} in code, which stands for its parts"), move |f| {
            f.write(GARDEN, &garden("Case", "GAR-V4fC, N, O"))?;
            f.add(PUMP, &format!("// Held to {id}.\n"))?;
            write_register(f)
        });
    }
    cases.fault("a row for an id that has only parts", &["GAR-V4f", ROWS], |f| {
        f.write(GARDEN, &garden("Case", "GAR-V4fC, N, O"))?;
        write_register(f)?;
        f.add(ROWS, &row("GAR-V4f", "at_most = 5\nnote = \"By judgment.\""))
    });
    cases.honest("a row for one part of an id", |f| {
        f.write(GARDEN, &garden("Case", "GAR-V4fC, N, O"))?;
        write_register(f)?;
        f.add(ROWS, &row("GAR-V4fN", "at_most = 5\nnote = \"By judgment.\""))
    });
    cases.fault("a part of an id in code, where the check has no parts", &[PUMP], |f| f.add(PUMP, "// Held to LAB-05a.\n"));
    for header in ["ID", "Case"] {
        for cell in ["GAR-V3-1", "GAR V3", "GAR-V3CN", "GAR-V3abc", "GAR-V3, 4"] {
            let text = garden(header, cell);
            cases.fault(&format!("{cell} under {header}, meant to be an id"), &[GARDEN, cell], move |f| f.write(GARDEN, &text));
        }
        for cell in ["GAR-F2a", "GAR-M2", "The north gate", "GAR hedge"] {
            let text = garden(header, cell);
            cases.honest(&format!("{cell} under {header}, which is no id"), move |f| f.write(GARDEN, &text));
        }
    }
}

fn defined_twice(cases: &mut Cases) {
    // Word for word the same, so that nothing but the second definition is wrong.
    let again = "# Lamps\n\n| Id | Check | Known miss |\n|---|---|---|\n| LAB-05 | The lamp answers the switch. | |\n";
    cases.fault("an id that two documents define", &["LAB-05"], move |f| f.write("docs/tech/10-lamps.md", again));
    cases.honest("an id that one document defines and another repeats", |f| {
        f.write("docs/tech/10-lamps.md", "# Lamps\n\nLAB-05 asks that the lamp answers.\n\n| Room | Check |\n|---|---|\n| Hall | LAB-05 |\n")
    });
}

/// In a table whose other rows have ids, a first cell without one is a check that nobody would miss.
fn beside_ids(cases: &mut Cases) {
    let beside = |f: &Folder, cell: &str| {
        f.write(GARDEN, &garden("ID", "GAR-V3"))?;
        write_register(f)?;
        f.add(GARDEN, &format!("| {cell} | The hedge is cut. |\n"))
    };
    for cell in ["V4", "4", "GAR_V4", "The north gate"] {
        cases.fault(&format!("{cell} in a table whose other row has an id"), &[GARDEN, cell], move |f| beside(f, cell));
    }
    let empty = "| | The hedge is cut. |\n";
    cases.fault("a row without an id above the first id of its table", &[GARDEN], move |f| {
        f.write(GARDEN, &garden("ID", "GAR-V3"))?;
        write_register(f)?;
        f.swap(GARDEN, "| GAR-V3 |", &format!("{empty}| GAR-V3 |"))
    });
    for cell in ["", "GAR-F1", "GAR-M2"] {
        let name = if cell.is_empty() { "an empty cell" } else { cell };
        cases.honest(&format!("{name} below an id"), move |f| {
            beside(f, cell)?;
            write_register(f)
        });
    }
    cases.honest("a row without an id below a model that begins the table", move |f| {
        f.write(GARDEN, &(garden("ID", "GAR-F1") + empty + "| GAR-V3 | The gate is shut. |\n"))?;
        write_register(f)
    });
    cases.honest("a new row with a number and without an id, below a model that follows a check", move |f| {
        beside(f, "GAR-F1")?;
        write_register(f)?;
        f.becomes_main()?;
        f.add(GARDEN, "| | The hedge is cut 3 times. |\n")?;
        write_register(f)
    });
    cases.honest("two ids in one table", move |f| {
        beside(f, "GAR-V4")?;
        write_register(f)
    });
    cases.honest("a table of checks with names only", |f| f.write(GARDEN, &(garden("Check", "The north gate") + "| The hedge | It is cut. |\n")));
}

/// An example in a block of code defines nothing.
fn in_code(cases: &mut Cases) {
    let block = |open: &str, text: &str, close: &str| format!("{open}\n{text}{close}\n");
    for (open, close) in [("```", "```"), ("```markdown", "```"), ("~~~", "~~~")] {
        cases.honest(&format!("a table of checks in a block of code after {open}"), move |f| f.write(GARDEN, &block(open, &garden("ID", "GAR-01"), close)));
    }
    cases.honest("a check of another document, repeated in a block of code", move |f| f.write(GARDEN, &block("```", &garden("ID", "LAB-05"), "```")));
    for (name, code) in [("", block("```", "swing\n", "```")), (" that holds the other fence", block("~~~", "```\n", "~~~"))] {
        let text = code + "\n" + &garden("ID", "GAR-01");
        cases.fault(&format!("a table of checks below a block of code{name}, not registered"), &["GAR-01"], move |f| f.write(GARDEN, &text));
    }
    cases.fault("a table of checks put into a block of code, and the register written", &["SPR-V"], move |f| {
        f.write(SPRINGS, &block("```", &f.read(SPRINGS)?, "```"))?;
        write_register(f)
    });
}

/// Where a block of code begins and ends. The table is seen, so its id has to be registered, or it isn't.
fn at_the_edge_of_code(cases: &mut Cases) {
    for (name, before) in [
        ("below a paragraph that begins with code between three backticks", "```helio run``` starts it.\n\n"),
        ("below a block of four backticks that holds three", "````\nswing\n```\n````\n\n"),
        ("below a block of four backticks that ends with five", "````\nswing\n`````\n\n"),
        ("below a block that holds backticks with a word after them", "```\nswing\n``` more\n```\n\n"),
        ("below a block that holds the start of a comment", "```\n<!--\n```\n\n"),
        ("below a paragraph that names the start of a comment", "Such a note begins with `<!--`.\n\n"),
    ] {
        let text = format!("{before}{}", garden("ID", "GAR-01"));
        cases.fault(&format!("a table of checks {name}, not registered"), &["GAR-01"], move |f| f.write(GARDEN, &text));
        let text = format!("{before}{}", garden("ID", "LAB-31"));
        cases.honest(&format!("a table of checks {name}, registered and used"), move |f| {
            f.write(GARDEN, &text)?;
            f.add(PUMP, "// Held to LAB-31.\n")?;
            write_register(f)
        });
    }
    for (name, before, after) in [
        ("four backticks, after three", "````\n```\n", "```\n````\n"),
        ("four backticks with a word, after three", "````markdown\n```\n", "```\n````\n"),
        ("three backticks, after three with a word", "```\nswing\n``` more\n", "```\n"),
    ] {
        let text = format!("{before}{}{after}", garden("ID", "GAR-01"));
        cases.honest(&format!("a table of checks in a block of {name}"), move |f| f.write(GARDEN, &text));
    }
}

/// A comment defines nothing either.
fn in_comments(cases: &mut Cases) {
    let hidden = |text: &str| format!("<!--\n{text}-->\n");
    for (name, id) in [("a table of checks", "GAR-01"), ("a check of another document, repeated", "LAB-05")] {
        cases.honest(&format!("{name} in a comment"), move |f| f.write(GARDEN, &hidden(&garden("ID", id))));
    }
    let text = format!("<!-- a note -->\n\n{}", garden("ID", "GAR-01"));
    cases.fault("a table of checks below a comment, not registered", &["GAR-01"], move |f| f.write(GARDEN, &text));
    cases.fault("a table of checks put into a comment, and the register written", &["SPR-V"], move |f| {
        f.write(SPRINGS, &hidden(&f.read(SPRINGS)?))?;
        write_register(f)
    });
}

/// The same edit, first without and then with the register brought in line.
fn changed_only_there(cases: &mut Cases) {
    let edits = [
        ("the words of a check", "LAB-05", CHECKS, "The lamp answers the switch.", "The lamp answers the switch at once."),
        ("the words of a check in the other kind of table", "ROM-01", ROOMS, "Every room", "Every large room"),
        ("a tolerance in a simulation table", "PEN-V1", PENDULUM, "| 2.006 | 0.002 |", "| 2.006 | 0.001 |"),
        ("a bound in a simulation table", "PEN-V3a", PENDULUM, "| Above 12 |", "| Above 13 |"),
        ("a power of ten in a simulation table", "PEN-V3b", PENDULUM, "10⁻⁵ | factor 2 |", "10⁻⁵ | factor 1.5 |"),
        ("a tolerance in a table without the full form", "SPR-V1", SPRINGS, "| 1 mm |", "| 0.5 mm |"),
        ("a factor in a table without the full form", "SPR-V6", SPRINGS, "| factor 2 |", "| factor 1.5 |"),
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
        f.swap(CHECKS, "| LAB-02 | The scale carries at least 40 kg, and 10 kg at its tip. | 3 kg short in the cold |\n", "")?;
        agree(f, "LAB-02")?;
        write_register(f)
    });
}

/// A program can't tell whether another number in the words is stricter, so each needs an agreement.
fn numbers_changed(cases: &mut Cases) {
    for (name, id, path, from, to) in [
        ("a new number", "LAB-05", CHECKS, "answers the switch.", "answers the switch in 3 s."),
        ("another number", "LAB-02", CHECKS, "and 10 kg", "and 12 kg"),
        // Stricter, but a program can't know that.
        ("a smaller number", "ROM-02", ROOMS, "at most 2 minutes", "at most 1 minute"),
        ("a number ten times as large", "ROM-02", ROOMS, "at most 2 minutes", "at most 20 minutes"),
        ("another number written as a word", "ROM-01", ROOMS, "has two exits", "has three exits"),
        ("a number written as a word in place of one", "ROM-04", ROOMS, "One bell", "Two bells"),
        ("eleven in place of twelve", "ROM-04", ROOMS, "twelve steps", "eleven steps"),
        ("another number in the case of a table without the full form", "SPR-V1", SPRINGS, "under 2 kg", "under 3 kg"),
        ("another expected value in a table without the full form", "SPR-V1", SPRINGS, "| 14 mm | 1 mm |", "| 15 mm | 1 mm |"),
    ] {
        let step = move |f: &Folder| -> Planted {
            f.swap(path, from, to)?;
            write_register(f)
        };
        cases.fault(&format!("{name}, in the document only"), &[id, path], move |f| f.swap(path, from, to));
        cases.fault(&format!("{name}, in both"), &[id], step);
        cases.honest(&format!("{name}, agreed to"), move |f| {
            step(f)?;
            agree(f, id)
        });
    }
    for (name, path, from, to) in [
        ("another address behind a link", ROOMS, "storms/page12.html#3", "gales/page14.html#5"),
        ("a link behind a number", ROOMS, "at most 2 minutes", "at most [2](15-clocks.md#rest) minutes"),
        ("the number of a document, with a link to it", ROOMS, "has two exits.", "has two exits, as [07](07-tests.md) asks."),
        ("another number of a source", ROOMS, "[17]", "[18]"),
        ("a in place of one", ROOMS, "One bell", "A bell"),
        ("a number as digits in place of a word", ROOMS, "has two exits", "has 2 exits"),
        ("words that only hold the word for a number", ROOMS, "Every room has", "Every room often used for weights has"),
        ("another id", ROOMS, "swing of PEN-V1", "swing of PEN-V2"),
        ("another page in the column of sources", SPRINGS, "page 31", "page 32"),
        ("another number in the column of venues", SPRINGS, "Bench 2", "Bench 3"),
        ("another page in the column of sources of a simulation table", PENDULUM, "Lab book, page 12", "Lab book, page 13"),
        ("another model in the evidence of a simulation table", PENDULUM, "| headless mission | PEN-M2 |", "| headless mission | PEN-M1 |"),
    ] {
        cases.honest(&format!("{name}, in both"), move |f| {
            f.swap(path, from, to)?;
            write_register(f)
        });
    }
}

/// A number that leads somewhere is still a number of the check.
fn behind_links(cases: &mut Cases) {
    let step = |f: &Folder| {
        f.swap(ROOMS, "at most 2 minutes", "at most [2](15-clocks.md#rest) minutes")?;
        write_register(f)?;
        f.becomes_main()?;
        f.swap(ROOMS, "[2](", "[3](")?;
        write_register(f)
    };
    cases.fault("another number with the same link", &["ROM-02"], step);
    cases.honest("another number with the same link, agreed to", move |f| {
        step(f)?;
        agree(f, "ROM-02")
    });
}

fn changed_and_written(cases: &mut Cases) {
    let drop_lamp = |f: &Folder| -> Planted {
        f.swap(CHECKS, "| LAB-05 | The lamp answers the switch. | |\n", "")?;
        write_register(f)
    };
    cases.fault("a check without a test, dropped quietly", &["LAB-05"], drop_lamp);
    cases.honest("the same, agreed to", move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")
    });
    cases.fault("a check dropped as agreed, and a document that still names it", &["LAB-05", ROOMS], move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")?;
        f.add(ROOMS, "\nThe cellar has the lamp of LAB-05.\n")
    });
    cases.honest("a check dropped long ago, still in the list", move |f| {
        drop_lamp(f)?;
        agree(f, "LAB-05")?;
        f.becomes_main()
    });
    cases.honest("a new id in both", |f| {
        f.swap(CHECKS, "| LAB-06 |", "| LAB-07 | The door closes. | |\n| LAB-06 |")?;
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
        ("the cell of a table", ROOMS, "\n| Room | Serves |\n|---|---|\n| Cellar | LAB-99 |\n"),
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
    cases.honest("a design script that numbers its own steps", |f| f.write("docs/design/checks/swing.py", "# LAB-99: draw the swing\nprint(3)\n"));
    cases.honest("known ids and models everywhere", |f| {
        f.add(PUMP, "// Held to LAB-05, PEN-V3a and ROM-01, after PEN-M2.\n")?;
        f.add(TESTS, "// LAB-05 waits for a lamp.\n")?;
        f.add(LOOSENED, "\nNothing yet for PEN-V10.\n")
    });
    cases.honest("a new row for an id that had none", |f| f.add(ROWS, &row("LAB-05", "expected = 0\nwithin = 0\nnote = \"Always, so never not.\"")));
    cases.honest("a new test", |f| f.write(TESTS, &tests("lab::log(count);", "")));
}
