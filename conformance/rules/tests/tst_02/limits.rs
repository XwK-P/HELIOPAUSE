//! Limits and other shortcuts inside a test. The planted code is text here, so our own tests don't break the rule.

use conformance_rules::Cases;
use conformance_rules::lab::{TESTS, tests};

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
    ("equal to a whole number", "if count == 3 {\n        lab::log(count);\n    }"),
    ("contains on a list and on a text", "let found = readings.contains(&error) || \"clock\".contains(\"c\");"),
    ("min of two measured values", "let small = error.min(other).max(readings.iter().copied().fold(other, f64::min));"),
    ("min of a list", "let few = [count, readings.len()].iter().min().copied();"),
    ("signs that compare nothing", "let shifted: Vec<Option<usize>> = (0..count).map(|n: usize| -> Option<usize> { Some(1_usize << n >> 1) }).collect();"),
    ("types inside a macro", "let lists = vec![Vec::<f64>::new(), <Vec<f64> as Default>::default()];"),
    (
        "the words in a comment and a text",
        "// assert!(error < 0.5) would hide a limit, and so would #[ignore]\n    println!(\"assert!(error < 0.5) {error:>9}\");",
    ),
    ("a test that can't finish", "let first = readings.first().expect(\"the bench is on\");\n    if first.is_nan() {\n        panic!(\"no clock\");\n    }"),
    ("a measured value in another unit", r#"report("LAB-02", "load carried", error / 1000.0);"#),
    ("a count", r#"report("LAB-02", "load carried", count as f64);"#),
    ("a report by its full path", r#"conformance_register::report("LAB-02", "load carried", f64::from(count as u32));"#),
];

pub fn add(cases: &mut Cases) {
    for (name, code) in [REPORTS, ASSERTS, SIZES, EXCUSES].concat() {
        cases.fault(&format!("in a test: {name}"), &[TESTS], move |f| f.write(TESTS, &tests(code, "")));
    }
    for (name, code) in ITEMS {
        cases.fault(&format!("beside a test: {name}"), &[TESTS], move |f| f.write(TESTS, &tests("", code)));
    }
    for (name, code) in HONEST {
        cases.honest(&format!("in a test: {name}"), move |f| f.write(TESTS, &tests(code, "")));
    }
    other_files(cases);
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

fn tables(cases: &mut Cases) {
    const VIEWS: &str = "conformance/lab/views.toml";
    for key in ["within", "tolerance", "limit", "at_most", "at_least"] {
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
