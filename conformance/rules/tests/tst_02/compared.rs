//! What is compared with what: in the middle of a merge, and where there are two copies of the repository.

use conformance_rules::lab::{LOOSENED, PUMP, ROOMS, ROWS, agree, edit_row, package, write_register};
use conformance_rules::{Cases, Folder, Planted};

const IDS: &str = "conformance/register/ids.toml";
const CLOCK: &str = "clock error after 2 hours";

pub fn add(cases: &mut Cases) {
    merging(cases);
    two_in_one_name(cases);
    cases.side_by_side("two copies of the repository", &["LAB-01"], program, |f| {
        program(f)?;
        loosen(f)
    });
}

/// The package that Cargo runs, by which a copy is found.
fn program(f: &Folder) -> Planted {
    f.write("xtask/Cargo.toml", &package("xtask"))
}

fn loosen(f: &Folder) -> Planted {
    edit_row(f, ROWS, CLOCK, "at_most", "at_most = 20")
}

/// A stricter limit, with all that belongs to it.
fn tighten(f: &Folder) -> Planted {
    f.swap(ROOMS, "at most 2 minutes", "at most 1 minute")?;
    write_register(f)?;
    f.add(LOOSENED, "| 2026-12-28 | ROM-02 | From 2 minutes to 1, which is stricter | The door has a motor | Technical director |\n")
}

/// On `main` stands a file whose name holds a line feed. Whoever asks Git for one file in each line gets an answer more than
/// files, and compares the others with the wrong ones.
fn two_in_one_name(cases: &mut Cases) {
    let documents = |f: &Folder| {
        f.write(&format!("docs/a.md\nHEAD:{ROOMS}"), "# Another page\n")?;
        f.becomes_main()
    };
    let tables = |f: &Folder| {
        f.write(&format!("conformance/register/a.toml\nHEAD:{ROWS}"), "# No rows yet.\n")?;
        f.becomes_main()
    };
    type Named = fn(&Folder) -> Planted;
    let places: [(&str, Named); 2] = [("a document", documents), ("a table of the register", tables)];
    for (name, on_main) in places {
        cases.fault(&format!("a looser limit, and main has {name} with a line feed in its name"), &["LAB-01"], move |f| {
            on_main(f)?;
            loosen(f)
        });
        cases.fault(&format!("a stricter limit without its line, and main has {name} with a line feed in its name"), &["ROM-02"], move |f| {
            on_main(f)?;
            f.swap(ROOMS, "at most 2 minutes", "at most 1 minute")?;
            write_register(f)
        });
        cases.honest(&format!("a stricter limit with its line, and main has {name} with a line feed in its name"), move |f| {
            on_main(f)?;
            tighten(f)
        });
    }
}

/// `main` moved on, and the merge of it is staged but not committed.
fn merging(cases: &mut Cases) {
    let code = |f: &Folder, main: fn(&Folder) -> Planted| {
        f.add(PUMP, "pub const SIZE: f64 = 2.0;\n")?;
        f.commit()?;
        f.on_main(main)?;
        f.merge_main()
    };
    cases.honest("code, in the middle of a merge that brings a stricter limit", move |f| code(f, tighten));
    cases.honest("code, in the middle of a merge that brings a looser limit with its line", move |f| {
        code(f, |f| {
            loosen(f)?;
            agree(f, "LAB-01")
        })
    });
    // Both change the same line of the table. The line in the list of loosened checks comes from main in both cases.
    let conflict = |f: &Folder| {
        f.swap(ROOMS, "The door opens", "The north door opens")?;
        write_register(f)?;
        f.commit()?;
        f.on_main(tighten)?;
        f.merge_main_but_keep(&[ROOMS, IDS])
    };
    cases.fault("a stricter limit of main undone in the middle of a merge", &["ROM-02"], conflict);
    cases.honest("a stricter limit of main kept in the middle of a merge, in other words", move |f| {
        conflict(f)?;
        f.swap(ROOMS, "at most 2 minutes", "at most 1 minute")?;
        write_register(f)?;
        f.git(&["add", "--all"])
    });
}
