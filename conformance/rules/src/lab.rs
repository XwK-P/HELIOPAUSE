//! A repository with a register, for the tests of the register. Its areas LAB, ROM, PEN and SPR are not ours, so
//! nothing that reads our own code can take these ids for real ones.

use crate::{Folder, Planted, xtask};

pub const ROOMS: &str = "docs/tech/08-rooms.md";
pub const CHECKS: &str = "docs/tech/07-tests.md";
pub const PENDULUM: &str = "docs/simulation/01-pendulum.md";
pub const SPRINGS: &str = "docs/simulation/02-springs.md";
pub const LOOSENED: &str = "docs/decisions/checks.md";
pub const ROWS: &str = "conformance/register/lab/checks.toml";
pub const SIMULATION: &str = "conformance/register/simulation.toml";
pub const PUMP: &str = "crates/pump/src/lib.rs";
pub const TESTS: &str = "conformance/lab/tests/lab.rs";

// Some words hold a second number, so that a looser limit can still stand in them.
const CHECKS_TEXT: &str = "\
# Tests of the lab

Every swing is timed, as LAB-01 asks. The model is PEN-M1 in [the pendulum](../simulation/01-pendulum.md).

## Acceptance checks

| Id | Check | Known miss |
|---|---|---|
| LAB-01 | The clock is off by at most 5 ms after 2 hours, and by at most 20 ms after a day. | |
| LAB-02 | The scale carries at least 40 kg, and 10 kg at its tip. | 3 kg short in the cold |
| LAB-03 | A leak is never missed. | |
| LAB-04 | The needle stops within 2 mm of the mark at 100 mm, or within 3 mm of the one at 90 mm, and within 4% when worn. | |
| LAB-05 | The lamp answers the switch. | |
| LAB-06 | The stove gives 50 W to within 5%, or to within 8% in winter. | 12%, with the door open 14%, with it shut 11% |

## Open questions

None.
";

const ROOMS_TEXT: &str = "\
# Rooms

| Id | First due | Check |
|---|---|---|
| ROM-01 | The Stand | Every room has two exits. |
| ROM-02 | The Stand | The door opens in at most 2 minutes. |
| ROM-03 | The Seat | The wall stands in the wind of [the storm book](https://example.org/storms/page12.html#3) [17]. |
| ROM-04 | The Seat | One bell rings within twelve steps of the swing of PEN-V1. |
";

const PENDULUM_TEXT: &str = "\
# A pendulum

## PEN-M1: small swings

The period depends on the length alone.

## PEN-M2: air

## PEN-M12: a heavy string

## Validation

| ID | Quantity | Expected | Tolerance | Unit | Source | Venue | Evidence for | Tuned |
|---|---|---|---|---|---|---|---|---|
| PEN-V1 | period of a small swing | 2.006 | 0.002 | s | Closed form | component test | PEN-M1 | PEN-M12 |
| PEN-V2 | height after 10 swings | 45 | 5% | cm | Lab book, page 12 | component test | PEN-M1 | PEN-M2 |
| PEN-V3a | speed at the lowest point | Above 12 | | m/s | Lab book, page 14 | headless mission | PEN-M2 | |
| PEN-V3b | share of the swing lost | 6.5 × 10⁻⁵ | factor 2 | | Lab book, page 14 | component test | | |
| PEN-V10 | stretch of the string | 1 to 3 | | mm | Lab book, page 20 | component test | PEN-M2 | PEN-M1 |
";

// Not the full form, so it makes no rows. Its ids are registered, with the tolerance as written.
const SPRINGS_TEXT: &str = "\
# Springs

| ID | Case | Expected | Tolerance | Source | Venue |
|---|---|---|---|---|---|
| SPR-V1 | Stretch under 2 kg | 14 mm | 1 mm | Lab book, page 31 | Bench 2 |
| SPR-V2 | Force at rest | 20 N | 3 N, 5 N when wet | Lab book | Any |
| SPR-V3 | Release of the spring | As measured | 5% on speed, 10 m | Lab book | Any |
| SPR-V4 | Length kept | 14 mm | 1% after 100 days | Lab book | Any |
| SPR-V5 | Swings before it breaks | As measured | minimum 5 | Lab book | Any |
| SPR-V6 | Stiffness in the cold | 7 N | factor 2 | Lab book | Any |
";

const LOOSENED_TEXT: &str = "\
# Checks we loosened

| Date | Check | What changed | Why | Agreed by |
|---|---|---|---|---|
";

const ROWS_TEXT: &str = r#"[[check]]
id = "LAB-01"
quantity = "clock error after 2 hours"
at_most = 5
unit = "ms"
source = "docs/tech/07"
venue = "component test"
state = "passing"

[[check]]
id = "LAB-01"
quantity = "clock error after a day"
at_most = 20
unit = "ms"
source = "docs/tech/07"
venue = "component test"
state = "target"

[[check]]
id = "LAB-02"
quantity = "load carried"
at_least = 40
unit = "kg"
source = "docs/tech/07"
venue = "component test"
state = "passing"

[[check]]
id = "LAB-03"
quantity = "leaks missed"
expected = 0
within = 0
unit = ""
source = "docs/tech/07"
venue = "component test"
state = "passing"
note = "The document says never, so none may be missed."

[[check]]
id = "LAB-04"
quantity = "place of the needle"
expected = 100
within = 2
unit = "mm"
source = "docs/tech/07"
venue = "component test"
state = "target"
evidence_for = ["PEN-M1"]
tuned_for = ["PEN-M2"]

[[check]]
id = "LAB-06"
quantity = "heat given"
expected = 50
within_percent = 5
unit = "W"
source = "docs/tech/07"
venue = "component test"
state = "miss"
error = 12
"#;

const PUMP_TEXT: &str = "\
//! The pump of the lab. Its clock is held to LAB-01.

/// Litres a minute, after the model PEN-M1.
pub const FLOW: f64 = 12.0;
";

/// The tests of the lab, with `more` inside one of them and `after` at the end.
#[must_use]
pub fn tests(more: &str, after: &str) -> String {
    format!(
        "\
//! Acceptance tests of the lab.

use conformance_register::report;

#[test]
fn clock() {{
    let readings: Vec<f64> = lab::read(\"clock\");
    let (error, other) = lab::worst(&readings);
    let count = readings.len();
    {more}
    report(\"LAB-01\", \"clock error after 2 hours\", error);
}}
{after}"
    )
}

/// The manifest of a crate without libraries.
#[must_use]
pub fn package(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"GPL-3.0-or-later\"\n")
}

/// The honest repository, without Git. Its register is written by the program.
///
/// # Panics
/// If the temporary folder can't be written.
pub fn repository() -> Folder {
    let folder = Folder::new();
    let files = [
        (CHECKS, CHECKS_TEXT.into()),
        (ROOMS, ROOMS_TEXT.into()),
        (PENDULUM, PENDULUM_TEXT.into()),
        (SPRINGS, SPRINGS_TEXT.into()),
        (LOOSENED, LOOSENED_TEXT.into()),
        (ROWS, ROWS_TEXT.into()),
        ("conformance/register/Cargo.toml", package("conformance-register")),
        ("conformance/register/src/lib.rs", "//! Reads the register.\n".into()),
        ("conformance/lab/Cargo.toml", package("conformance-lab")),
        ("conformance/lab/views.toml", "[[view]]\nname = \"bench\"\nwidth = 1280\n".into()),
        (TESTS, tests("", "")),
        ("crates/pump/Cargo.toml", package("pump")),
        (PUMP, PUMP_TEXT.into()),
        ("packs/base/families/valve.toml", "# The valve of the lab.\nname = \"Valve\"\ndrag = 0.3\n".into()),
    ];
    for (path, text) in files {
        folder.write(path, &text).expect("the temporary folder can be written");
    }
    if let Err(e) = write_register(&folder) {
        println!("the register of the honest copy could not be written: {e}");
    }
    // All cases of the simulation pass on main, so that losing a state is a step back.
    if let Ok(text) = folder.read(SIMULATION) {
        folder.write(SIMULATION, &text.replace("\"target\"", "\"passing\"")).expect("the temporary folder can be written");
    }
    folder
}

/// What the guard is built from, which it reads besides its list of changed files.
pub fn write_guard(folder: &Folder) -> Planted {
    folder.write("xtask/src/guard.rs", "//! The guard.\n")?;
    folder.write("xtask/Cargo.toml", &format!("{}\n[dependencies]\nconformance-register.workspace = true\n", package("xtask")))?;
    let register = "[workspace.dependencies]\nconformance-register = { path = \"conformance/register\" }\n";
    folder.write("Cargo.toml", &format!("[workspace]\nmembers = [\"crates/*\", \"conformance/*\", \"xtask\"]\n\n{register}"))?;
    let ours = |name: &str| format!("\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n");
    let uses = "dependencies = [\n \"conformance-register\",\n]\n";
    folder.write("Cargo.lock", &format!("version = 4\n{}{}{uses}", ours("conformance-register"), ours("xtask")))
}

/// Brings the generated part of the register in line with the documents.
pub fn write_register(folder: &Folder) -> Planted {
    xtask(folder, &["register".into(), "--write".into()])?.worked()
}

/// Replaces the line of a key in one row of a file of the register.
pub fn edit_row(folder: &Folder, path: &str, quantity: &str, key: &str, line: &str) -> Planted {
    let text = folder.read(path)?;
    let row = text.split("[[check]]").find(|row| row.contains(quantity)).ok_or_else(|| format!("{path} has no row for {quantity}"))?;
    let starts = |l: &&str| l.strip_prefix(key).is_some_and(|rest| rest.trim_start().starts_with('='));
    let old = row.lines().find(starts).ok_or_else(|| format!("{path}: the row for {quantity} has no {key}"))?;
    folder.swap(path, row, &row.replacen(old, line, 1))
}

/// Removes one row, or puts another text in its place.
pub fn replace_row(folder: &Folder, quantity: &str, new: &str) -> Planted {
    let text = folder.read(ROWS)?;
    let row = text.split("[[check]]").find(|row| row.contains(quantity)).ok_or_else(|| format!("no row for {quantity}"))?;
    folder.write(ROWS, &text.replace(&format!("[[check]]{row}"), new))
}

/// A row that is in order, for a check whose words don't matter.
#[must_use]
pub fn row(id: &str, limit: &str) -> String {
    format!(
        "\n[[check]]\nid = \"{id}\"\nquantity = \"something else\"\n{limit}\nunit = \"\"\nsource = \"docs/tech/07\"\nvenue = \"component test\"\nstate = \"target\"\n"
    )
}

/// The line by which the technical director agrees to a step back.
pub fn agree(folder: &Folder, id: &str) -> Planted {
    folder.add(LOOSENED, &format!("| 2026-12-27 | {id} | Its limit or its place | The bench was replaced | Technical director |\n"))
}
