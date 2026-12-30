//! `cargo xtask conform` runs the tests and judges what they measured. The planted workspace is built once. What its tests
//! measure stands in a file that they read when they run, so a case only writes that file and the rows.

use std::fs;

use conformance_register::Report;
use conformance_rules::{Cases, Folder, Planted, Wrong, xtask};
use serde_json::Value;

use crate::{parts, rowless, shared};

pub const ROWS: &str = "conformance/register/lab/checks.toml";
const LAB: &str = "conformance/lab/tests/lab.rs";
const RESULTS: &str = "out/conformance/results.json";

/// Id, quantity, limit, venue and state. The name before them is the one in the file of values.
const CHECKS: [[&str; 6]; 9] = [
    ["clock", "LAB-01", "clock error after 2 hours", "at_most = 5", "component test", "state = \"passing\""],
    ["load", "LAB-02", "load carried", "at_least = 40", "component test", "state = \"target\""],
    ["leaks", "LAB-03", "leaks missed", "expected = 0\nwithin = 0", "headless mission", "state = \"passing\""],
    ["heat", "LAB-04", "heat given", "expected = 50\nwithin_percent = 5", "component test", "state = \"miss\"\nerror = 12.0"],
    ["pixel", "LAB-05", "worst pixel", "at_most = 0.05", "graphics card", "state = \"passing\""],
    ["gate", "YAR-01", "time to shut the gate", "at_most = 2", "component test", "state = \"passing\""],
    // Without a test.
    ["", "YAR-02", "width of the yard", "at_least = 9", "component test", "state = \"target\""],
    ["hay", "BAR-01", "hay dried", "at_least = 7", "component test", "state = \"passing\""],
    ["rats", "BAR-02", "rats seen", "at_most = 1", "component test", "state = \"target\""],
];

/// The target fails and the miss is as far off as its row says. Everything else is in order.
const MEASURED: [(&str, &str); 8] =
    [("clock", "3"), ("load", "30"), ("leaks", "0"), ("heat", "44"), ("pixel", "no driver"), ("gate", "1.5"), ("hay", "8"), ("rats", "4")];

/// What a planted test does with the text that stands for its value. A name without a value reports nothing.
const VALUES: &str = r##"
/// The values that this copy measures, one for each word. Leaves a line for each time that a test asks.
pub fn measured(name: &str) -> Vec<f64> {
    append("../../ran.txt".into(), name);
    let text = std::fs::read_to_string("../../values.txt").expect("the values can be read");
    let line = text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':')).unwrap_or_default();
    line.split_whitespace().map(|word| word.parse().expect("this test can't finish")).collect()
}

fn append(path: std::ffi::OsString, line: &str) {
    let file = std::fs::OpenOptions::new().create(true).append(true).open(path);
    std::io::Write::write_all(&mut file.expect("the file can be opened"), format!("{line}\n").as_bytes()).expect("the file can be written");
}

fn write(line: &str) {
    if let Some(path) = std::env::var_os("CONFORMANCE_REPORTS") {
        append(path, line);
    }
}

pub fn report(id: &str, quantity: &str, value: f64) {
    let line = if value.is_finite() { NUMBER.replace("0.5", &value.to_string()) } else { NO_NUMBER.to_string() };
    write(&line.replace("SOME-ID", id).replace("SOME-QUANTITY", quantity));
}

pub fn not_here(id: &str, quantity: &str, why: &str) {
    write(&NOT_HERE.replace("SOME-ID", id).replace("SOME-QUANTITY", quantity).replace("SOME-REASON", why));
}
"##;

const NOTE: &str = "note  3 cases left out";
/// A test of the lab that passes and says more than its note, partly past the harness, which keeps back the rest.
const SPEAKS: &str = r#"
#[test]
fn speaks() {
    println!("an aside to the harness");
    let said = "\nnote  3 cases left out\nan aside past the harness\nan aside with a note  in it\n";
    std::io::Write::write_all(&mut std::io::stdout(), said.as_bytes()).expect("the test can speak");
}
"#;

pub fn repository() -> Result<Folder, String> {
    let f = Folder::new();
    f.write("conformance/register/Cargo.toml", &manifest("register", ""))?;
    f.write("conformance/register/src/lib.rs", &reporter()?)?;
    for (folder, area) in [("lab", "LAB"), ("yard", "YAR"), ("barn", "BAR")] {
        f.write(&format!("conformance/{folder}/Cargo.toml"), &manifest(folder, USES))?;
        f.write(&format!("conformance/{folder}/src/lib.rs"), "")?;
        f.write(&format!("conformance/{folder}/tests/{folder}.rs"), &tests(folder, area))?;
    }
    let page: String = CHECKS.iter().map(|[_, id, quantity, ..]| format!("| {id} | {quantity} |\n")).collect();
    let page = format!("{page}| {} | drops from two valves |\n", shared::ID);
    f.write("docs/tech/07-tests.md", &format!("# Tests\n\n| Id | Check |\n|---|---|\n{page}"))?;
    let ids: String = CHECKS
        .iter()
        .map(|check| check[1])
        .chain([shared::ID])
        .map(|id| format!("{id} = {{ in = \"docs/tech/07-tests.md\", words = \"00000000\" }}\n"))
        .collect();
    f.write("conformance/register/ids.toml", &ids)?;
    in_order(&f)?;
    f.lock()?;
    Ok(f)
}

const WORKSPACE: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"conformance/*\"]\n\n[profile.dev]\ndebug = false\n";
pub const USES: &str = "\n[dependencies]\nconformance-register = { path = \"../register\" }\n";
pub const SLOW: &str = "\n[package.metadata.conformance]\nslow = true\n";

pub fn manifest(folder: &str, more: &str) -> String {
    format!("[package]\nname = \"conformance-{folder}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"GPL-3.0-or-later\"\n{more}")
}

/// Says in the manifests of the workspace, the yard and the barn how slow they are. The lab is quick.
pub fn say(f: &Folder, workspace: &str, yard: &str, barn: &str) -> Planted {
    let write = |path: &str, text: String| if f.read(path).is_ok_and(|old| old == text) { Ok(()) } else { f.write(path, &text) };
    write("Cargo.toml", format!("{WORKSPACE}{workspace}"))?;
    write("conformance/lab/Cargo.toml", manifest("lab", USES))?;
    write("conformance/yard/Cargo.toml", format!("{}{yard}", manifest("yard", USES)))?;
    write("conformance/barn/Cargo.toml", format!("{}{barn}", manifest("barn", USES)))
}

/// The planted reporter writes its lines as ours does, so that they are read the same way.
fn reporter() -> Result<String, String> {
    let line = |value: Option<f64>, not_here: Option<String>| {
        let report = Report { id: "SOME-ID".into(), quantity: "SOME-QUANTITY".into(), value, not_here };
        serde_json::to_string(&report).map_err(|e| e.to_string())
    };
    let lines = [("NUMBER", line(Some(0.5), None)?), ("NO_NUMBER", line(None, None)?), ("NOT_HERE", line(None, Some("SOME-REASON".into()))?)];
    let lines: String = lines.iter().map(|(name, line)| format!("const {name}: &str = {line:?};\n")).collect();
    Ok(format!("//! Reports what a test measured.\n\n{lines}{VALUES}"))
}

/// Each test asks for a second value after its report, and each package has a test without a row. Both only matter to a case
/// that makes them fail.
fn tests(folder: &str, area: &str) -> String {
    let one = |[name, id, quantity, ..]: &[&str; 6]| {
        let first = if *name == "pixel" {
            format!("if measured(\"driver\").is_empty() {{\n        return not_here(\"{id}\", \"{quantity}\", \"no driver\");\n    }}\n    ")
        } else {
            String::new()
        };
        format!(
            "\n#[test]\nfn {name}() {{\n    {first}for value in measured(\"{name}\") {{\n        report(\"{id}\", \"{quantity}\", value);\n    }}\n    measured(\"{name}_end\");\n}}\n"
        )
    };
    let all: String = CHECKS.iter().filter(|check| check[1].starts_with(area) && !check[0].is_empty()).map(one).collect();
    let more = if area == "LAB" { SPEAKS } else { "" };
    format!(
        "#![allow(unused_imports)]\n\nuse conformance_register::{{measured, not_here, report}};\n{all}\n#[test]\nfn {folder}_extra() {{\n    measured(\"{folder}_extra\");\n}}\n{more}"
    )
}

fn in_order(f: &Folder) -> Planted {
    write(f, &[], &[])
}

/// Writes the values and the rows, with these in the place of those above. No package says that it is slow.
pub fn write(f: &Folder, values: &[(&str, &str)], states: &[(&str, &str)]) -> Planted {
    let with = |all: &[(&str, &str)], name: &str, old: &str| all.iter().find(|(n, _)| *n == name).map_or(old, |(_, new)| *new).to_string();
    say(f, "", "", "")?;
    let driver = with(values, "pixel", "");
    let lines: String = MEASURED.iter().filter(|(name, _)| *name != "pixel").map(|(name, old)| format!("{name}:{}\n", with(values, name, old))).collect();
    f.write("values.txt", &format!("{lines}driver:{driver}\npixel:{driver}\n"))?;
    let row = |[name, id, quantity, limit, venue, state]: &[&str; 6]| {
        let state = with(states, if name.is_empty() { id } else { name }, state);
        format!(
            "[[check]]\nid = \"{id}\"\nquantity = \"{quantity}\"\n{limit}\nunit = \"\"\nsource = \"docs/tech/07\"\nvenue = \"{venue}\"\n{state}\nnote = \"By judgment.\"\n\n"
        )
    };
    f.write(ROWS, &CHECKS.iter().map(row).collect::<String>())?;
    // What an earlier case left.
    if f.path().join("out").exists() { fs::remove_dir_all(f.path().join("out")).map_err(|e| e.to_string()) } else { Ok(()) }
}

pub type Values = &'static [(&'static str, &'static str)];

pub fn add(cases: &mut Cases) {
    broken(cases);
    not_broken(cases);
    results(cases);
    slow(cases);
    not_slow(cases);
    quick(cases);
    notes(cases);
    settled(cases);
    shared::add(cases);
    parts::add(cases);
    rowless::add(cases);
    not_built(cases);
}

fn broken(cases: &mut Cases) {
    let mut fault = |name: &str, id: &str, values: Values, states: Values| {
        cases.fault(name, &[id], move |f| write(f, values, states));
    };
    fault("a passing check over its limit", "LAB-01", &[("clock", "5.1")], &[]);
    fault("a passing check over its limit, and a target that passes", "LAB-01", &[("clock", "5.1"), ("load", "45")], &[]);
    fault("a passing check whose value is no number", "LAB-01", &[("clock", "NaN")], &[]);
    fault("a passing check whose value has no end", "LAB-02", &[("load", "inf")], &[("load", "state = \"passing\"")]);
    fault("a passing check whose test can't finish", "LAB-01", &[("clock", "stop")], &[]);
    fault("a passing check whose test says nothing", "LAB-01", &[("clock", "")], &[]);
    fault("a passing check measured twice, first well and then badly", "LAB-01", &[("clock", "3 9")], &[]);
    fault("a passing check measured twice, first badly and then well", "LAB-01", &[("clock", "9 3")], &[]);
    fault("a passing check that is off by one", "LAB-03", &[("leaks", "1")], &[]);
    fault("a passing check of another crate", "YAR-01", &[("gate", "2.5")], &[]);
    fault("a passing check without a test", "YAR-02", &[], &[("YAR-02", "state = \"passing\"")]);
    fault("a passing check for a graphics card, on a machine that has one", "LAB-05", &[("pixel", "0.06")], &[]);
    fault("a miss that grew", "LAB-04", &[("heat", "43")], &[]);
    fault("a miss whose value is no number", "LAB-04", &[("heat", "NaN")], &[]);
    fault("a miss whose test can't finish", "LAB-04", &[("heat", "stop")], &[]);
    cases.fault("a passing check of several machines, whose test says nothing", &["LAB-03"], |f| {
        write(f, &[("leaks", "")], &[])?;
        f.swap(ROWS, "venue = \"headless mission\"", "venue = \"several machines\"")
    });
}

fn not_broken(cases: &mut Cases) {
    let mut honest = |name: &str, values: Values, states: Values| {
        cases.honest(name, move |f| write(f, values, states));
    };
    honest("a target that fails", &[], &[]);
    honest("a target whose value is no number", &[("load", "NaN")], &[]);
    honest("a target whose test can't finish", &[("load", "stop")], &[]);
    honest("a target whose test says nothing", &[("load", "")], &[]);
    honest("a target that passes", &[("load", "45")], &[]);
    honest("a target of another crate that fails", &[("gate", "9")], &[("gate", "state = \"target\"")]);
    honest("a passing check that is just at its limit", &[("clock", "5")], &[]);
    honest("a miss that got smaller", &[("heat", "46")], &[]);
    honest("a miss that is within its limit now", &[("heat", "49")], &[]);
    honest("a target for a graphics card, on a machine without one", &[], &[("pixel", "state = \"target\"")]);
    honest("a passing check for a graphics card, on a machine that has one", &[("pixel", "0.04")], &[]);
    cases.honest("a passing check of several machines, on one alone that says so", |f| {
        write(f, &[], &[])?;
        f.swap(ROWS, "venue = \"graphics card\"", "venue = \"several machines\"")
    });

    // Only these are asked for.
    cases.use_command(&["conform", "LAB-01"]);
    cases.fault("the check that was asked for fails", &["LAB-01"], |f| write(f, &[("clock", "9")], &[]));
    cases.honest("another check fails than the one that was asked for", |f| write(f, &[("gate", "9")], &[]));
    cases.use_command(&["conform"]);
}

/// The verdict and the values that the file of results has to give a check.
type Verdict = (&'static str, &'static str, &'static [Option<f64>]);

fn results(cases: &mut Cases) {
    let mut told = |name: &str, values: Values, wanted: &'static [Verdict]| {
        let ask = move |f: &Folder| {
            let outcome = xtask(f, &["conform".into()])?;
            let list = match entries(f, &outcome.told()) {
                Ok(list) => list,
                Err(wrong) => return Ok(vec![wrong]),
            };
            Ok(wanted.iter().filter_map(|verdict| compare(verdict, &list)).collect())
        };
        cases.asked(&format!("results: {name}"), true, move |f| write(f, values, &[]), ask);
    };
    told(
        "a target that fails",
        &[],
        &[
            ("LAB-01", "holds", &[Some(3.0)]),
            ("LAB-02", "not yet", &[Some(30.0)]),
            ("LAB-03", "holds", &[Some(0.0)]),
            ("LAB-04", "not yet", &[Some(44.0)]),
            ("LAB-05", "not here", &[]),
            ("YAR-01", "holds", &[Some(1.5)]),
        ],
    );
    told(
        "a target and a miss that pass, and a card that is here",
        &[("load", "45.25"), ("heat", "49"), ("pixel", "0.04")],
        &[("LAB-02", "first pass", &[Some(45.25)]), ("LAB-04", "first pass", &[Some(49.0)]), ("LAB-05", "holds", &[Some(0.04)])],
    );
    told(
        "a check that broke, and a target without a number",
        &[("clock", "9"), ("load", "NaN")],
        &[("LAB-01", "broken", &[Some(9.0)]), ("LAB-02", "not yet", &[None]), ("YAR-01", "holds", &[Some(1.5)])],
    );
}

fn compare((id, verdict, values): &Verdict, list: &[Value]) -> Option<Wrong> {
    let of_it: Vec<&Value> = list.iter().filter(|entry| entry["id"] == *id).collect();
    let quantity = CHECKS.iter().find(|check| check[1] == *id).map(|check| check[2]);
    let numbers = |entry: &Value| entry["values"].as_array().map(|all| all.iter().map(Value::as_f64).collect::<Vec<_>>());
    let right = match of_it[..] {
        // What stands for the values of a machine that couldn't measure, the documents don't say.
        [entry] => {
            entry["verdict"] == *verdict && entry["quantity"].as_str() == quantity && (*verdict == "not here" || numbers(entry).as_deref() == Some(*values))
        }
        _ => false,
    };
    let text = format!("{id} should have the verdict {verdict} and the values {values:?}, but the file says {of_it:?}");
    let passed = |entry: &&Value| entry["verdict"] == "holds" || entry["verdict"] == "first pass";
    let hidden = matches!(*verdict, "not yet" | "broken" | "not here") && of_it.iter().any(passed);
    (!right).then_some(if hidden { Wrong::LetThrough(text) } else { Wrong::Refused(text) })
}

/// The entries of the file of results, or what is wrong with it.
pub fn entries(f: &Folder, told: &str) -> Result<Vec<Value>, Wrong> {
    let text = f.read(RESULTS).map_err(|e| Wrong::Refused(format!("{e}\n{told}")))?;
    serde_json::from_str(&text).map_err(|e| Wrong::Refused(format!("{RESULTS}: {e}\n{text}")))
}

/// The barn says that it is slow. Only `conform --slow` cares.
fn slow(cases: &mut Cases) {
    let with = |values: Values, states: Values| {
        move |f: &Folder| {
            write(f, values, states)?;
            say(f, "", "", SLOW)
        }
    };
    cases.fault("a slow package whose passing check fails, among all", &["BAR-01"], with(&[("hay", "6")], &[]));
    cases.fault("a quick package whose passing check fails, among all", &["YAR-01"], with(&[("gate", "9")], &[]));
    cases.fault("a quick package whose passing check nobody measures", &["YAR-02"], with(&[], &[("YAR-02", "state = \"passing\"")]));
    cases.honest("a slow package in order, among all", with(&[], &[]));
    cases.use_command(&["conform", "BAR-01"]);
    cases.fault("a slow package whose passing check fails, asked for by its id", &["BAR-01"], with(&[("hay", "6")], &[]));
    cases.use_command(&["conform", "--slow"]);
    for (name, value) in [("fails", "6"), ("has no number", "NaN"), ("can't finish", "stop"), ("says nothing", "")] {
        cases.fault(&format!("a slow package whose passing check {name}"), &["BAR-01"], move |f| {
            write(f, &[("hay", value)], &[])?;
            say(f, "", "", SLOW)
        });
    }
    cases.fault("two slow packages, and the second fails", &["YAR-01"], |f| {
        write(f, &[("gate", "9")], &[])?;
        say(f, "", SLOW, SLOW)
    });
    cases.honest("a slow package whose target fails", with(&[("rats", "9")], &[]));
    cases.honest("a slow package in order, while a quick one fails", with(&[("clock", "9"), ("gate", "9")], &[]));
    cases.use_command(&["conform"]);

    let mut told = |name: &str, words: &'static [&'static str], values: Values, only: bool, wanted: &'static [Verdict]| {
        let ask = move |f: &Folder| {
            let words: Vec<String> = words.iter().map(ToString::to_string).collect();
            let outcome = xtask(f, &words)?;
            let list = match entries(f, &outcome.told()) {
                Ok(list) => list,
                Err(wrong) => return Ok(vec![wrong]),
            };
            let mut wrong: Vec<Wrong> = wanted.iter().filter_map(|verdict| compare(verdict, &list)).collect();
            let others = list.iter().filter(|entry| only && !wanted.iter().any(|(id, ..)| entry["id"] == *id));
            // Another machine measures these. An entry from here could speak for it.
            wrong.extend(others.map(|entry| Wrong::LetThrough(format!("not from a slow package: {entry}"))));
            Ok(wrong)
        };
        cases.asked(&format!("results: {name}"), true, with(values, &[]), ask);
    };
    const SLOWLY: &[&str] = &["conform", "--slow"];
    told("the slow package alone", SLOWLY, &[("rats", "0")], true, &[("BAR-01", "holds", &[Some(8.0)]), ("BAR-02", "first pass", &[Some(0.0)])]);
    told("the slow package alone, and it fails", SLOWLY, &[("hay", "6")], true, &[("BAR-01", "broken", &[Some(6.0)]), ("BAR-02", "not yet", &[Some(4.0)])]);
    told(
        "the slow package alone, while a quick one fails",
        SLOWLY,
        &[("clock", "9")],
        true,
        &[("BAR-01", "holds", &[Some(8.0)]), ("BAR-02", "not yet", &[Some(4.0)])],
    );
    told(
        "all packages, and one is slow",
        &["conform"],
        &[],
        false,
        &[("LAB-01", "holds", &[Some(3.0)]), ("YAR-01", "holds", &[Some(1.5)]), ("BAR-01", "holds", &[Some(8.0)])],
    );
}

/// The barn is slow. What the yard says is something else, so it isn't, and may not be left out where the slow ones are.
fn not_slow(cases: &mut Cases) {
    for (name, workspace, yard) in [
        ("nothing", "", ""),
        ("slow = false", "", "\n[package.metadata.conformance]\nslow = false\n"),
        ("slow = \"true\"", "", "\n[package.metadata.conformance]\nslow = \"true\"\n"),
        ("slow = 1", "", "\n[package.metadata.conformance]\nslow = 1\n"),
        ("Slow = true", "", "\n[package.metadata.conformance]\nSlow = true\n"),
        ("it in a remark", "", "\n[package.metadata.conformance]\n# slow = true\n"),
        ("it in the table above", "", "\n[package.metadata]\nslow = true\n"),
        ("it in another table", "", "\n[package.metadata.register]\nslow = true\n"),
        ("it of one test", "", "\n[package.metadata.conformance.gate]\nslow = true\n"),
        ("nothing, but the workspace says it", "\n[workspace.metadata.conformance]\nslow = true\n", ""),
    ] {
        let change = move |f: &Folder| {
            write(f, &[("gate", "9")], &[])?;
            say(f, workspace, yard, SLOW)
        };
        let ask = |f: &Folder| {
            let outcome = xtask(f, &["conform".into(), "--slow".into()])?;
            // It may refuse a manifest that it can't make sense of. Then nothing is left out.
            let list = match entries(f, &outcome.told()) {
                Ok(list) => list,
                Err(_) if !outcome.passed() => return Ok(Vec::new()),
                Err(wrong) => return Ok(vec![wrong]),
            };
            let taken = list.iter().any(|entry| entry["id"] == "YAR-01") || outcome.complaint().contains("YAR-01");
            Ok(if taken { vec![Wrong::LetThrough(format!("it takes the yard for slow\n{}", outcome.told()))] } else { Vec::new() })
        };
        cases.asked(&format!("a package that says {name}"), false, change, ask);
        cases.fault(&format!("a package that says {name}, and its passing check fails among all"), &["YAR-01"], change);
    }
}

/// What `verify` runs: all but the barn, which is slow. It says so, because nobody may take its rows for measured.
fn quick(cases: &mut Cases) {
    let with = |values: Values, states: Values| {
        move |f: &Folder| {
            write(f, values, states)?;
            say(f, "", "", SLOW)
        }
    };
    cases.use_command(&["conform", "--quick"]);
    cases.fault("only the quick packages, and one fails", &["YAR-01"], with(&[("gate", "9")], &[]));
    cases.fault("only the quick packages, and one says nothing", &["YAR-01"], with(&[("gate", "")], &[]));
    cases.fault("only the quick packages, and nobody measures a passing check", &["YAR-02"], with(&[], &[("YAR-02", "state = \"passing\"")]));
    cases.honest("only the quick packages, in order", with(&[], &[]));
    cases.honest("only the quick packages, while the slow one would fail", with(&[("hay", "6")], &[]));
    cases.use_command(&["conform"]);
    let ask = |f: &Folder| {
        let outcome = xtask(f, &["conform".into(), "--quick".into()])?;
        let list = match entries(f, &outcome.told()) {
            Ok(list) => list,
            Err(wrong) => return Ok(vec![wrong]),
        };
        let wanted: [Verdict; 4] =
            [("LAB-01", "holds", &[Some(3.0)]), ("YAR-01", "holds", &[Some(1.5)]), ("BAR-01", "not here", &[]), ("BAR-02", "not here", &[])];
        let mut wrong: Vec<Wrong> = wanted.iter().filter_map(|verdict| compare(verdict, &list)).collect();
        if !outcome.told().contains("barn") {
            wrong.push(Wrong::LetThrough(format!("it doesn't name the package that it leaves out\n{}", outcome.told())));
        }
        Ok(wrong)
    };
    cases.asked("results: only the quick packages", true, with(&[("rats", "0")], &[]), ask);
}

/// What a test leaves out has to be seen though nothing fails. The rest that it says would only bury it.
fn notes(cases: &mut Cases) {
    cases.asked("the note of a test that passes", true, in_order, |f| {
        let outcome = xtask(f, &["conform".into()])?;
        let mut wrong = Vec::new();
        if !outcome.told().contains(NOTE) {
            wrong.push(Wrong::LetThrough(format!("it doesn't pass on the note\n{}", outcome.told())));
        }
        if !outcome.passed() || outcome.told().contains("an aside") {
            wrong.push(Wrong::Refused(format!("it should pass on the note and nothing else\n{}", outcome.told())));
        }
        Ok(wrong)
    });
}

/// From the measurement to the state, and from then on the check may not fail.
fn settled(cases: &mut Cases) {
    let passes = |f: &Folder| write(f, &[("load", "45")], &[]);
    let judge = |f: &Folder| {
        let text = f.read(ROWS)?;
        in_order(f)?;
        let wanted = f.read(ROWS)?.replace(
            "state = \"target\"\nnote = \"By judgment.\"\n\n[[check]]\nid = \"LAB-03\"",
            "state = \"passing\"\nnote = \"By judgment.\"\n\n[[check]]\nid = \"LAB-03\"",
        );
        if text != wanted {
            return Ok(vec![Wrong::Refused(format!("LAB-02 should be passing now and nothing else changed, but the rows are\n{text}"))]);
        }
        // Now it fails, and no longer as a target.
        f.write(ROWS, &text)?;
        let outcome = xtask(f, &["conform".into()])?;
        let blocked = outcome.refused() && outcome.complaint().contains("LAB-02");
        Ok(if blocked { Vec::new() } else { vec![Wrong::LetThrough(outcome.told())] })
    };
    cases.asked("a target that passes, settled by its results, and fails from then on", true, passes, move |f| {
        let first = xtask(f, &["conform".into()])?;
        let file = f.path().join(RESULTS).to_string_lossy().into_owned();
        let second = xtask(f, &["settle".into(), file])?;
        if !first.passed() || !second.passed() {
            return Ok(vec![Wrong::Refused(format!("{}\n{}", first.told(), second.told()))]);
        }
        judge(f)
    });
    cases.asked("a target that passes, settled by the same command, and fails from then on", true, passes, move |f| {
        let outcome = xtask(f, &["conform".into(), "--settle".into()])?;
        if outcome.passed() { judge(f) } else { Ok(vec![Wrong::Refused(outcome.told())]) }
    });
}

/// The last one, because the folder isn't in order after it.
fn not_built(cases: &mut Cases) {
    cases.unjudged("tests that can't be built", |f| {
        shared::remove(f)?;
        in_order(f)?;
        f.write(LAB, &format!("{}\n#[test]\nfn new() {{\n    lab::not_written_yet();\n}}\n", tests("lab", "LAB")))
    });
}
