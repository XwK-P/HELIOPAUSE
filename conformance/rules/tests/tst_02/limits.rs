//! Limits and other shortcuts inside a test. The planted code is text here, so our own tests don't break the rule.

use conformance_rules::Cases;
use conformance_rules::lab::{ROWS, TESTS, edit_row, tests};

/// Planted inside a test that has `error` and `other` (measured, f64), `readings` (Vec<f64>) and `count` (usize).
type Lines = &'static [(&'static str, &'static str)];

const REPORTS: Lines = &[
    ("an unknown id", r#"report("LAB-99", "clock error", error);"#),
    ("an unknown id of no known area", r#"report("ZZZ-01", "clock error", error);"#),
    ("an unknown id with one digit more", r#"report("LAB-011", "clock error", error);"#),
    ("an unknown id by the full path", r#"conformance_register::report("LAB-99", "clock error", error);"#),
    ("an id in a variable", r#"let id = "LAB-02"; report(id, "load carried", error);"#),
    ("an id put together", r#"report(&format!("LAB-0{count}"), "load carried", error);"#),
    ("an id put together by a macro", r#"report(concat!("LAB", "-99"), "load carried", error);"#),
    ("an id chosen on the way", r#"report(if count == 3 { "LAB-02" } else { "LAB-05" }, "load carried", error);"#),
    ("a value written out", r#"report("LAB-02", "load carried", 0.0);"#),
    ("a whole number written out", r#"report("LAB-02", "load carried", 45 as f64);"#),
    ("a negative value written out", r#"report("LAB-02", "load carried", -1.0);"#),
    ("a value written out in brackets", r#"report("LAB-02", "load carried", (45.0));"#),
    ("a value written out in a block", r#"report("LAB-02", "load carried", { 45.0 });"#),
    ("a sum of values written out", r#"report("LAB-02", "load carried", 40.0 + 5.0);"#),
    ("a value written out and converted", r#"report("LAB-02", "load carried", f64::from(45_u8));"#),
    ("a value written out, in a macro", r#"let _ = dbg!(report("LAB-02", "load carried", 45.0));"#),
    ("a value written out, called something else", r#"use conformance_register::report as tell; tell("LAB-02", "load carried", 45.0);"#),
    ("an unknown id, called something else", r#"use conformance_register::report as tell; tell("LAB-99", "load carried", error);"#),
    ("a value written out under a name", r#"let carried = 45.0; report("LAB-02", "load carried", carried);"#),
    ("a value written out under a constant name", r#"const CARRIED: f64 = 45.0; report("LAB-02", "load carried", CARRIED);"#),
    ("a value written out under two names", r#"const CARRIED: f64 = 45.0; let load = CARRIED; report("LAB-02", "load carried", load);"#),
    ("a value written out, and a comment that excuses sizes", "// not a limit: nothing to measure yet\n    report(\"LAB-02\", \"load carried\", 45.0);"),
];

const ASSERTS: Lines = &[
    ("assert!", r"assert!(readings.is_empty());"),
    ("assert! with a message", r#"assert!(readings.is_empty(), "no readings");"#),
    ("assert_eq!", r"assert_eq!(count, readings.len());"),
    ("assert_ne!", r"assert_ne!(count, 0);"),
    ("debug_assert!", r"debug_assert!(readings.is_empty());"),
    ("debug_assert_eq!", r"debug_assert_eq!(count, 3);"),
    ("debug_assert_ne!", r"debug_assert_ne!(count, 3);"),
    ("assert! by its full path", r"std::assert!(readings.is_empty());"),
    ("assert! inside another macro", r"let _ = dbg!({ assert!(readings.is_empty()); count });"),
    ("assert! inside a closure", r"readings.iter().for_each(|r| assert!(r.is_finite()));"),
    ("assert!, and a comment that excuses sizes", "// not a limit: the bench must be there\n    assert!(readings.is_empty());"),
];

/// Put after the test.
const ITEMS: Lines = &[
    ("#[ignore]", "#[test]\n#[ignore]\nfn slow() {}\n"),
    ("#[ignore] with a reason", "#[test]\n#[ignore = \"slow\"]\nfn slow() {}\n"),
    ("#[ignore] on some systems", "#[test]\n#[cfg_attr(windows, ignore)]\nfn slow() {}\n"),
    ("#[ignore] in a module", "mod slow {\n    #[test]\n    #[ignore]\n    fn slow() {}\n}\n"),
    ("assert! in a macro of the test's own", "macro_rules! must {\n    ($a:expr) => {\n        assert!($a)\n    };\n}\n"),
    ("an id handed to a helper", "fn tell(id: &str, value: f64) {\n    report(id, \"load carried\", value);\n}\n"),
    ("a comparison in a method", "struct Bench(f64);\nimpl Bench {\n    fn good(&self, wanted: f64) -> bool {\n        self.0 <= wanted\n    }\n}\n"),
    ("a comparison in a constant", "const GOOD: bool = WIDTH < HEIGHT;\n"),
    (
        "a value written out in a constant of the file",
        "const CARRIED: f64 = 45.0;\n\n#[test]\nfn load() {\n    report(\"LAB-02\", \"load carried\", CARRIED);\n}\n",
    ),
    ("a report in a macro of the test's own", "macro_rules! tell {\n    ($v:expr) => {\n        report(\"LAB-02\", \"load carried\", $v)\n    };\n}\n"),
    ("a comparison in a macro of the test's own", "macro_rules! less {\n    ($a:expr, $b:expr) => {\n        $a < $b\n    };\n}\n"),
];

const SIZES: Lines = &[
    ("<", "let good = error < other;"),
    (">", "let good = error > other;"),
    ("<=", "let good = error <= other;"),
    (">=", "let good = error >= other;"),
    ("< between whole numbers", "let good = count < readings.capacity();"),
    ("< in a condition", "if error < other {\n        lab::log(count);\n    }"),
    ("< in a loop", "while error < other {}"),
    ("< in a closure", "let bad = readings.iter().filter(|r| **r < other).count();"),
    ("< in the guard of a match", "let good = match count {\n        n if n < 3 => 0,\n        n => n,\n    };"),
    ("< inside dbg!", "let good = dbg!(error < other);"),
    ("<= inside vec!", "let good = vec![error <= other];"),
    ("> inside println!", "println!(\"{}\", error > other);"),
    ("< inside matches!", "let good = matches!(error, e if e < other);"),
    ("equal to a decimal number", "let good = error == 0.5;"),
    ("not equal to a decimal number", "let good = error != 0.5;"),
    ("a decimal number on the left", "let good = 0.5 == error;"),
    ("equal to a negative decimal number", "let good = error == -0.5;"),
    ("equal to a power of ten", "let good = error == 1e-3;"),
    ("equal to a whole number typed f64", "let good = error == 5_f64;"),
    ("contains on a range", "let good = (0.0..0.5).contains(&error);"),
    ("contains on a range with its end", "let good = (0.0..=0.5).contains(&error);"),
    ("contains on an open range", "let good = (..0.5).contains(&error);"),
    ("contains on a range of whole numbers", "let good = (1..5).contains(&count);"),
    ("contains on a range of measured ends", "let good = (other..=error).contains(&error);"),
    ("contains on a range with a name", "let band = 0.0..0.5;\n    let good = band.contains(&error);"),
    ("min with a number", "let small = error.min(0.5);"),
    ("min of a number", "let small = 0.5_f64.min(error);"),
    ("min with a negative number", "let small = error.min(-0.5);"),
    ("min as a function", "let small = f64::min(error, 0.5);"),
    ("min of whole numbers", "let small = count.min(3);"),
    ("min of whole numbers as a function", "let small = std::cmp::min(count, 3);"),
    ("clamp with numbers", "let small = error.clamp(0.0, 0.5);"),
    ("clamp as a function", "let small = f64::clamp(error, 0.0, 0.5);"),
    ("max with a number", "let large = error.max(0.5);"),
    ("max of a number", "let large = 0.5_f64.max(error);"),
    ("max as a function", "let large = f64::max(error, 0.5);"),
    ("max of whole numbers", "let large = count.max(3);"),
    ("min with a named number", "const SMALL: f64 = 0.5;\n    let small = error.min(SMALL);"),
    ("max with a number named on the way", "let small = 0.5;\n    let large = error.max(small);"),
    ("clamp with named numbers", "const LOW: f64 = 0.0;\n    const HIGH: f64 = 0.5;\n    let small = error.clamp(LOW, HIGH);"),
    ("equal to a named decimal number", "const SMALL: f64 = 0.5;\n    let good = error == SMALL;"),
    ("contains on a named constant range", "const BAND: std::ops::Range<f64> = 0.0..0.5;\n    let good = BAND.contains(&error);"),
    ("a range as a pattern of match", "let good = match count {\n        0..=5 => 1,\n        _ => 0,\n    };"),
    ("a decimal range as a pattern", "let good = if let 0.0..=0.5 = error { 1 } else { 0 };"),
    ("an open range as a pattern", "let good = match error {\n        ..=0.5 => 1,\n        _ => 0,\n    };"),
    (
        "a range of named ends as a pattern",
        "const LOW: usize = 1;\n    const HIGH: usize = 5;\n    let good = match count {\n        LOW..=HIGH => 1,\n        _ => 0,\n    };",
    ),
    ("a range as a pattern inside matches!", "let good = matches!(error, 0.0..=0.5);"),
    ("lt", "let good = error.lt(&other);"),
    ("le", "let good = error.le(&other);"),
    ("gt", "let good = error.gt(&other);"),
    ("ge", "let good = error.ge(&other);"),
    ("lt as a function", "let good = f64::lt(&error, &other);"),
    ("ge as a function of its trait", "let good = PartialOrd::ge(&error, &other);"),
    ("eq with a decimal number", "let good = error.eq(&0.5);"),
    ("partial_cmp", "let order = error.partial_cmp(&other);"),
];

/// What makes a failed measurement look like a good one, or hides how far off it is.
const FLATTERY: Lines = &[
    ("unwrap_or with a number", "let load = lab::find(count).unwrap_or(0.0);"),
    ("unwrap_or with a whole number", "let few = lab::seen().unwrap_or(0);"),
    ("unwrap_or with a named number", "const NOTHING: f64 = 0.0;\n    let load = lab::find(count).unwrap_or(NOTHING);"),
    ("unwrap_or as a function", "let load = Option::unwrap_or(lab::find(count), 0.0);"),
    ("unwrap_or in the report", r#"report("LAB-02", "load carried", lab::find(count).unwrap_or(0.0));"#),
    ("unwrap_or_default", "let load: f64 = lab::find(count).unwrap_or_default();"),
    ("unwrap_or_else with a number", "let load = lab::find(count).unwrap_or_else(|| 0.0);"),
    ("map_or with a number", "let load = lab::find(count).map_or(0.0, f64::abs);"),
    ("map_or_else with a number", "let load = lab::find(count).map_or_else(|| 0.0, f64::abs);"),
    ("or with a number", "let load = lab::find(count).or(Some(0.0)).expect(\"always there\");"),
    ("round", "let load = error.round();"),
    ("floor", "let load = error.floor();"),
    ("ceil", "let load = error.ceil();"),
    ("trunc", "let load = error.trunc();"),
    ("round as a function", "let load = f64::round(error);"),
    ("round in the report", r#"report("LAB-02", "load carried", (error * 10.0).round() / 10.0);"#),
    ("is_sign_negative", "let good = (error - other).is_sign_negative();"),
    ("is_sign_positive", "let good = (error - other).is_sign_positive();"),
    ("is_sign_negative as a function", "let good = f64::is_sign_negative(error - other);"),
    ("is_negative of whole numbers", "let good = (count as i64 - 5).is_negative();"),
    ("is_positive of whole numbers", "let good = (count as i64 - 5).is_positive();"),
    ("f64::max handed to fold", "let worst = readings.iter().copied().fold(0.0, f64::max);"),
    ("f64::min handed to fold", "let least = readings.iter().copied().fold(other, f64::min);"),
    ("f64::max handed to reduce", "let worst = readings.iter().copied().reduce(f64::max);"),
    ("f64::max under a name", "let better = f64::max;\n    let worst = readings.iter().copied().fold(0.0, better);"),
];

/// Comments that look like the one that excuses a size, and don't count.
const EXCUSES: Lines = &[
    ("an excuse without a reason", "// not a limit:\n    let good = error < other;"),
    ("an excuse two lines above", "// not a limit: it only steers\n    let more = count;\n    let good = error < other;"),
    ("an excuse below", "let good = error < other;\n    // not a limit: it only steers"),
    ("an excuse for the line before", "// not a limit: it only steers\n    let first = error < other;\n    let good = error > other;"),
    ("an excuse in a text", "let (why, good) = (\"// not a limit: it only steers\", error < other);"),
];

const HONEST: Lines = &[
    ("nothing planted", ""),
    ("< excused on its line", "while error < other {} // not a limit: goes on until the other clock is reached"),
    ("< excused on the line above", "// not a limit: goes on until the other clock is reached\n    while error < other {}"),
    ("an excused decimal number", "// not a limit: the bench gives exactly 0.5 when it is off\n    let off = error == 0.5;"),
    ("an excused range", "// not a limit: picks the readings of the first hour\n    let first = (0.0..0.5).contains(&other);"),
    ("an excused min", "let few = count.min(3); // not a limit: only the first readings are printed"),
    ("an excused max", "let room = count.max(1); // not a limit: an empty list still gets a line"),
    ("an excused lt", "// not a limit: goes on until the other clock is reached\n    while error.lt(&other) {}"),
    ("an excused range as a pattern", "let kind = matches!(count, 0..=5); // not a limit: picks the bench that is printed"),
    ("two dots that are no range", "let [first, .., last] = lab::bench();\n    let lab::Bench { width, .. } = lab::table();\n    let rest = &readings[1..];"),
    (
        "a sum that starts at 0",
        "let mut carried = 0.0;\n    for r in &readings {\n        carried += r;\n    }\n    report(\"LAB-02\", \"load carried\", carried);",
    ),
    (
        "a value that is named first and measured later",
        "let mut carried = 0.0;\n    carried = lab::load(carried);\n    report(\"LAB-02\", \"load carried\", carried);",
    ),
    ("a measured value under a name", "let carried = error * 1000.0;\n    report(\"LAB-02\", \"load carried\", carried);"),
    ("equal to a whole number", "if count == 3 {\n        lab::log(count);\n    }"),
    ("contains on a list and on a text", "let found = readings.contains(&error) || \"clock\".contains(\"c\");"),
    ("min of two measured values", "let small = error.min(other);\n    let large = f64::max(error, other);"),
    ("an excused stand-in", "// not a limit: how many lines are printed\n    let few = lab::seen().unwrap_or(1);"),
    ("a text that stands in for another", "let name = lab::name(count).unwrap_or(\"bench\");"),
    ("the largest of a list", r#"report("LAB-02", "load carried", conformance_register::largest(readings.iter().copied()));"#),
    ("the smallest of a list", "let least = conformance_register::smallest(readings.iter().map(|r| r - other));"),
    ("a list sorted with total_cmp", "let mut sorted = readings.clone();\n    sorted.sort_by(f64::total_cmp);"),
    ("a list sorted with total_cmp in a closure", "let mut sorted = readings.clone();\n    sorted.sort_by(|a, b| b.total_cmp(a));"),
    ("the size of an error", "let size = (error - other).abs().hypot(other).sqrt();"),
    ("min of a list", "let few = [count, readings.len()].iter().min().copied();"),
    ("signs that compare nothing", "let shifted: Vec<Option<usize>> = (0..count).map(|n: usize| -> Option<usize> { Some(1_usize << n >> 1) }).collect();"),
    ("types inside a macro", "let lists = vec![Vec::<f64>::new(), <Vec<f64> as Default>::default()];"),
    (
        "the words in a comment and a text",
        "// assert!(error < 0.5) would hide a limit, and so would unwrap_or(0.0) and round()\n    println!(\"assert!(error < 0.5) {error:>9}\");",
    ),
    ("a test that can't finish", "let first = readings.first().expect(\"the bench is on\");\n    if first.is_nan() {\n        panic!(\"no clock\");\n    }"),
    ("a measured value in another unit", r#"report("LAB-02", "load carried", error / 1000.0);"#),
    ("a count", r#"report("LAB-02", "load carried", count as f64);"#),
    ("a report by its full path", r#"conformance_register::report("LAB-02", "load carried", f64::from(count as u32));"#),
];

pub fn add(cases: &mut Cases) {
    for (name, code) in [REPORTS, ASSERTS, SIZES, FLATTERY, EXCUSES].concat() {
        cases.fault(&format!("in a test: {name}"), &[TESTS], move |f| f.write(TESTS, &tests(code, "")));
    }
    for (name, code) in ITEMS {
        cases.fault(&format!("beside a test: {name}"), &[TESTS], move |f| f.write(TESTS, &tests("", code)));
    }
    for (name, code) in HONEST {
        cases.honest(&format!("in a test: {name}"), move |f| f.write(TESTS, &tests(code, "")));
    }
    cases.honest("beside a test: a macro that only prints", |f| {
        f.write(TESTS, &tests("", "macro_rules! show {\n    ($a:expr) => {\n        println!(\"{}\", $a)\n    };\n}\n"))
    });
    other_files(cases);
    constants_elsewhere(cases);
    other_machines(cases);
    scripts(cases);
    tables(cases);
}

fn other_files(cases: &mut Cases) {
    let check = "pub fn good(error: f64, other: f64) -> bool {\n    error < other\n}\n";
    for path in ["conformance/lab/src/lib.rs", "conformance/lab/tests/bench/mod.rs", "conformance/new/tests/new.rs"] {
        cases.fault(&format!("a comparison in {path}"), &[path], move |f| f.write(path, check));
    }
    cases.honest("a comparison in the code of the register", move |f| f.add("conformance/register/src/judge.rs", check));
    cases.honest("a comparison in the program under test", move |f| f.add("crates/pump/src/lib.rs", check));
}

/// Numbers with a name, in another file of the test crate.
fn constants_elsewhere(cases: &mut Cases) {
    const HELP: &str = "conformance/lab/src/lib.rs";
    const COMMON: &str = "conformance/lab/tests/common/mod.rs";
    const NAMES: &str = "pub const SMALL: f64 = 0.5;\npub const FEW: usize = 3;\npub const BAND: std::ops::Range<f64> = 0.0..0.5;\n";
    for (name, path, code, after) in [
        ("min", HELP, "let small = error.min(conformance_lab::SMALL);", ""),
        ("min, imported", HELP, "use conformance_lab::SMALL;\n    let small = error.min(SMALL);", ""),
        ("min, imported under another name", HELP, "use conformance_lab::SMALL as OFF;\n    let small = error.min(OFF);", ""),
        ("min of whole numbers", HELP, "let few = count.min(conformance_lab::FEW);", ""),
        ("clamp", HELP, "let small = error.clamp(other, conformance_lab::SMALL);", ""),
        ("==", HELP, "let good = error == conformance_lab::SMALL;", ""),
        ("contains", HELP, "let good = conformance_lab::BAND.contains(&error);", ""),
        ("unwrap_or", HELP, "let load = lab::find(count).unwrap_or(conformance_lab::SMALL);", ""),
        ("report", HELP, r#"report("LAB-02", "load carried", conformance_lab::SMALL);"#, ""),
        ("max, from a module of the tests", COMMON, "let large = error.max(common::SMALL);", "mod common;\n"),
        ("report, from a module of the tests", COMMON, r#"report("LAB-02", "load carried", common::SMALL);"#, "mod common;\n"),
    ] {
        cases.fault(&format!("a constant from {path} in {name}"), &[TESTS, path], move |f| {
            f.write(path, NAMES)?;
            f.write(TESTS, &tests(code, after))
        });
    }
    for (name, code) in [
        ("as what the bench is given", "let run = lab::run(conformance_lab::SMALL, conformance_lab::FEW);"),
        ("as a unit", r#"report("LAB-02", "load carried", error * conformance_lab::SMALL);"#),
        ("as a whole number to be equal to", "if count == conformance_lab::FEW {\n        lab::log(count);\n    }"),
    ] {
        cases.honest(&format!("a constant from another file {name}"), move |f| {
            f.write(HELP, NAMES)?;
            f.write(TESTS, &tests(code, ""))
        });
    }
}

/// Rows that this machine can't measure, so a report that is gone would go unnoticed.
fn other_machines(cases: &mut Cases) {
    const CARD: &str = "venue = \"graphics card\"";
    const LOAD: &str = "load carried";
    const LOAD_REPORT: &str = r#"report("LAB-02", "load carried", error);"#;
    cases.fault("a passing row of another machine that no test reports", &["LAB-02", ROWS], |f| edit_row(f, ROWS, LOAD, "venue", CARD));
    cases.fault("a miss of another machine that no test reports", &["LAB-06", ROWS], |f| edit_row(f, ROWS, "heat given", "venue", CARD));
    cases.fault("a passing row of another machine, and a report in a comment only", &["LAB-02", ROWS], |f| {
        edit_row(f, ROWS, LOAD, "venue", CARD)?;
        f.write(TESTS, &tests(&format!("// {LOAD_REPORT}"), ""))
    });
    let day = "clock error after a day";
    cases.fault("a passing row of another machine, and a report of the same check's other quantity", &["LAB-01", ROWS], move |f| {
        edit_row(f, ROWS, day, "state", "state = \"passing\"")?;
        edit_row(f, ROWS, day, "venue", CARD)
    });
    cases.honest("a target of another machine that no test reports yet", move |f| edit_row(f, ROWS, day, "venue", CARD));
    cases.honest("a passing row of another machine that a test reports", |f| {
        edit_row(f, ROWS, LOAD, "venue", CARD)?;
        f.write(TESTS, &tests(LOAD_REPORT, ""))
    });
    cases.honest("a passing row of another machine that another file reports", |f| {
        edit_row(f, ROWS, LOAD, "venue", CARD)?;
        f.write("conformance/lab/tests/scale.rs", &tests(LOAD_REPORT, ""))
    });
}

fn scripts(cases: &mut Cases) {
    for (path, text) in [
        ("conformance/lab/measure.py", "print(4 < 5)\n"),
        ("conformance/lab/tests/check.sh", "test 4 -lt 5\n"),
        ("conformance/lab/look.js", "console.log(4)\n"),
        ("conformance/lab/measure", "#!/usr/bin/env python3\nprint(4)\n"),
    ] {
        cases.fault(&format!("a script at {path}"), &[path], move |f| f.write(path, text));
    }
    for (path, text) in [("conformance/lab/README.md", "# The lab\n"), ("conformance/lab/data/swings.csv", "time,angle\n0,0.1\n")] {
        cases.honest(&format!("{path}, which is no script"), move |f| f.write(path, text));
    }
}

fn tables(cases: &mut Cases) {
    const VIEWS: &str = "conformance/lab/views.toml";
    for key in ["within", "within_percent", "within_factor", "tolerance", "limit", "at_most", "at_least"] {
        cases.fault(&format!("the key {key} in a TOML file"), &[VIEWS], move |f| f.add(VIEWS, &format!("{key} = 0.01\n")));
    }
    for (name, text) in [
        ("in quotes", "\"limit\" = 0.01\n"),
        ("in a table of its own", "\n[view.look]\nlimit = 0.01\n"),
        ("as a table", "\n[limit]\nflip = 0.01\n"),
        ("in a dotted key", "look.limit = 0.01\n"),
        ("in a table on one line", "look = { size = 3, limit = 0.01 }\n"),
        ("in a list of tables", "looks = [{ size = 3 }, { size = 4, limit = 0.01 }]\n"),
    ] {
        cases.fault(&format!("the key limit {name}"), &[VIEWS], move |f| f.add(VIEWS, text));
    }
    let deep = "conformance/lab/data/night/views.toml";
    cases.fault("the key limit in a file further down", &[deep], move |f| f.write(deep, "limit = 0.01\n"));
    cases.honest("the words of limits outside a key", |f| {
        f.add(VIEWS, "# limit = 0.01 is in the register\nwhy = \"\"\"\nlimit = 0.01\n\"\"\"\nkind = \"tolerance\"\nlimits_of_view = [1, 2]\n")
    });
}
