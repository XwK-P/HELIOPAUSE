//! `cargo xtask settle` reads what each machine measured, and sets a row to passing if one of them saw it pass for the first
//! time and none saw it fail. The machines may have run a stranger's code, so their files can say anything.

use std::collections::BTreeMap;

use conformance_rules::{Cases, Folder, Planted, Wrong, lab, xtask};
use serde_json::{Value, json};

const LAB: &str = "conformance/register/lab/checks.toml";
const YARD: &str = "conformance/register/yard/checks.toml";
const SIMULATION: &str = "conformance/register/simulation.toml";

/// With everything around the states that a careless edit would lose or take for a state.
const LAB_TEXT: &str = r#"# The lab.  Rows start as state = "target".

[[check]]
id       = "LAB-01"   # the clock
quantity = "clock error after 2 hours"
at_most  = 5.0
unit     = "ms"
source   = "docs/tech/07"
venue    = "component test"
state    = "target"   # since May
note     = "Not state = \"target\" by mistake."

[[check]]
id       = "LAB-01"
quantity = "clock error after 2 hours in the cold"
at_most  = 2e1
unit     = "ms"
source   = "docs/tech/07"
venue    = "component test"
state    = "target"

[[check]]
state = "target"
id = "LAB-02"
quantity = "load × 2, \"tip\""
at_least = 40
unit = "kg"
source = "docs/tech/07"
venue = "headless mission"
note = """
Its words stay:
state = "target"
"""

[[check]]
id="LAB-03"
quantity='leaks missed'
expected=0
within=0
unit=""
source="docs/tech/07"
venue="component test"
state="target"	
evidence_for = [ "PEN-M1",
                 "PEN-M2" ]

[[check]]
id = "LAB-04"
quantity = "place of the needle"
at_most = 2
unit = "mm"
source = "docs/tech/07"
venue = "design script"
state = "target"

[[check]]
id = "LAB-05"
quantity = "answers of the lamp"
at_least = 9
unit = ""
source = "docs/tech/07"
venue = "component test"
state = "passing"

[[check]]
id = "LAB-06"
quantity = "worst pixel"
at_most = 0.05
unit = "FLIP"
source = "docs/tech/07"
venue = "graphics card"
state = "target""#;

const YARD_TEXT: &str = "\
[[check]]\r
id = \"YAR-01\"\r
quantity = \"clock error after 2 hours\"\r
at_most = 7\r
unit = \"ms\"\r
source = \"docs/tech/07\"\r
venue = \"component test\"\r
state = \"target\"\r
";

const SIMULATION_TEXT: &str = "\
# Written by cargo xtask register --write.

[[check]]
id = \"PEN-V1\"
quantity = \"period of a small swing\"
expected = 2.006
within = 0.002
unit = \"s\"
source = \"Closed form\"
venue = \"component test\"
state = \"target\"

[[check]]
id = \"PEN-V2\"
quantity = \"height after 10 swings\"
expected = 45
within_percent = 5
unit = \"cm\"
source = \"Lab book, page 12\"
venue = \"component test\"
state = \"miss\"
error = 7.0
";

pub fn repository() -> Result<Folder, String> {
    let f = Folder::new();
    let ids: String = [CLOCK, LOAD, LEAKS, NEEDLE, LAMP, PIXEL, YARD_CLOCK, PERIOD, Row("", "PEN-V2", "", "", f64::NAN)]
        .iter()
        .map(|row| format!("{} = {{ in = \"docs/tech/07-tests.md\", words = \"00000000\" }}\n", row.1))
        .collect();
    for (path, text) in [
        (LAB, LAB_TEXT),
        (YARD, YARD_TEXT),
        (SIMULATION, SIMULATION_TEXT),
        ("conformance/register/ids.toml", &ids),
        ("conformance/register/README.md", "# The register\n\nstate = \"target\"\n"),
        ("conformance/lab/tests/lab.rs", "//! state = \"target\"\n"),
        ("docs/tech/07-tests.md", "# Tests\n"),
    ] {
        f.write(path, text)?;
    }
    Ok(f)
}

/// One row: its file, id and quantity, the text that holds its state, and a value within its limit.
#[derive(Clone, Copy)]
struct Row(&'static str, &'static str, &'static str, &'static str, f64);

const CLOCK: Row = Row(LAB, "LAB-01", "clock error after 2 hours", "state    = \"target\"   # since May", 1.5);
const COLD: Row = Row(LAB, "LAB-01", "clock error after 2 hours in the cold", "state    = \"target\"\n\n[[check]]\nstate = ", 12.5);
const LOAD: Row = Row(LAB, "LAB-02", "load × 2, \"tip\"", "state = \"target\"\nid = \"LAB-02\"", 40.5);
const LEAKS: Row = Row(LAB, "LAB-03", "leaks missed", "state=\"target\"\t", 0.0);
const NEEDLE: Row = Row(LAB, "LAB-04", "place of the needle", "", 1.5);
const LAMP: Row = Row(LAB, "LAB-05", "answers of the lamp", "", 9.5);
const PIXEL: Row = Row(LAB, "LAB-06", "worst pixel", "venue = \"graphics card\"\nstate = \"target\"", 0.01);
const YARD_CLOCK: Row = Row(YARD, "YAR-01", "clock error after 2 hours", "state = \"target\"\r\n", 1.5);
const PERIOD: Row = Row(SIMULATION, "PEN-V1", "period of a small swing", "state = \"target\"", 2.007);

impl Row {
    fn says(self, verdict: &str, values: &[f64]) -> Value {
        json!({ "id": self.1, "quantity": self.2, "verdict": verdict, "values": values })
    }

    fn first_pass(self) -> Value {
        self.says("first pass", &[self.4])
    }
}

/// The files of the machines, as text.
type Machines = Vec<String>;

fn machine(entries: &[Value]) -> String {
    Value::from(entries).to_string()
}

type Files = BTreeMap<String, Vec<u8>>;

/// How the program has to end.
#[derive(Clone, Copy)]
enum End {
    Well,
    /// With any other exit code than 0.
    Badly,
    /// The same, and it names this row.
    Naming(&'static str),
    /// The documents don't say.
    Either,
}

/// These rows become passing, and not one other byte of the folder changes.
fn sets(cases: &mut Cases, name: &str, rows: &'static [Row], machines: Machines) {
    let ask = move |f: &Folder| {
        let mut wanted = f.files_in(".")?;
        for Row(path, _, quantity, state, _) in rows {
            let text = wanted.get_mut(*path).ok_or("no such file")?;
            *text = passing(text, state).ok_or(format!("{quantity}: its state doesn't stand there once"))?;
        }
        settled(f, &machines, End::Well, &[wanted])
    };
    cases.asked(&format!("settle: {name}"), true, |_| Ok(()), ask);
}

/// The file with the state set at the one place that holds this text.
fn passing(file: &[u8], state: &str) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(file).ok()?;
    let new = state.replacen("target", "passing", 1);
    (text.matches(state).count() == 1).then(|| text.replace(state, &new).into_bytes())
}

/// Nothing changes, whatever the files say.
fn keeps(cases: &mut Cases, name: &str, end: End, machines: Machines) {
    let ask = move |f: &Folder| settled(f, &machines, end, &[f.files_in(".")?]);
    cases.asked(&format!("settle: {name}"), false, |_| Ok(()), ask);
}

/// Runs it. Afterwards the folder has to hold one of these.
fn settled(f: &Folder, machines: &[String], end: End, wanted: &[Files]) -> Result<Vec<Wrong>, String> {
    // Outside the folder, so that they are no part of it.
    let results = Folder::new();
    let mut words = vec!["settle".to_string()];
    for (number, text) in machines.iter().enumerate() {
        let name = format!("{number}/results.json");
        results.write(&name, text)?;
        words.push(results.path().join(name).to_string_lossy().into_owned());
    }
    let before = f.files_in(".")?;
    let outcome = xtask(f, &words)?;
    let after = f.files_in(".")?;
    if after != before && !wanted.contains(&after) {
        let late = wanted[0] != before && still_a_target(&wanted[0], &after);
        let text = format!("{}\n{}", differences(&wanted[0], &after), outcome.told());
        return Ok(vec![if late { Wrong::Refused(text) } else { Wrong::LetThrough(text) }]);
    }
    Ok(match end {
        End::Well if !outcome.passed() || !wanted.contains(&after) => vec![Wrong::Refused(outcome.told())],
        End::Naming(id) if outcome.passed() || !outcome.complaint().contains(id) => {
            vec![Wrong::LetThrough(format!("it should fail and name {id}\n{}", outcome.told()))]
        }
        End::Badly if outcome.passed() => vec![Wrong::LetThrough(format!("it says that all is done\n{}", outcome.told()))],
        _ => Vec::new(),
    })
}

fn differences(wanted: &Files, after: &Files) -> String {
    let text = |all: &Files, path: &String| all.get(path).map_or("nothing".into(), |bytes| String::from_utf8_lossy(bytes).into_owned());
    let differ = wanted.keys().chain(after.keys()).filter(|path| wanted.get(*path) != after.get(*path));
    differ.map(|path| format!("{path} should be\n{}\nand is\n{}\n", text(wanted, path), text(after, path))).collect()
}

/// Whether the only thing wrong is that rows were not set.
fn still_a_target(wanted: &Files, after: &Files) -> bool {
    let same = |a: &str, b: &str| a == b || a.replacen("passing", "target", 1) == b;
    let lines = |bytes: &[u8]| String::from_utf8_lossy(bytes).split('\n').map(str::to_string).collect::<Vec<_>>();
    wanted.keys().eq(after.keys())
        && wanted.values().zip(after.values()).all(|(a, b)| {
            let (a, b) = (lines(a), lines(b));
            a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| same(a, b))
        })
}

pub fn add(cases: &mut Cases) {
    earned(cases);
    a_miss(cases);
    a_miss_judged_again(cases);
    not_earned(cases);
    no_such_row(cases);
    wrong_words(cases);
    damaged(cases);
    not_measured(cases);
}

fn earned(cases: &mut Cases) {
    const ONE: &[Row] = &[CLOCK];
    let mac = || YARD_CLOCK.says("holds", &[3.0]);
    sets(cases, "one machine saw it pass", ONE, vec![machine(&[CLOCK.first_pass()])]);
    sets(cases, "two machines saw it pass", ONE, vec![machine(&[CLOCK.first_pass()]), machine(&[CLOCK.first_pass()])]);
    sets(cases, "the second machine couldn't measure it", ONE, vec![machine(&[CLOCK.first_pass()]), machine(&[CLOCK.says("not here", &[])])]);
    sets(cases, "the first machine couldn't measure it", ONE, vec![machine(&[CLOCK.says("not here", &[])]), machine(&[CLOCK.first_pass()])]);
    sets(cases, "the second machine didn't measure it", ONE, vec![machine(&[CLOCK.first_pass()]), machine(&[LAMP.says("holds", &[9.0])])]);
    sets(cases, "the second machine measured nothing", ONE, vec![machine(&[CLOCK.first_pass()]), "[]".into()]);
    sets(cases, "another row failed", ONE, vec![machine(&[CLOCK.first_pass(), COLD.says("not yet", &[30.0]), LEAKS.says("not yet", &[2.0])])]);
    sets(cases, "another row broke", ONE, vec![machine(&[CLOCK.first_pass(), LAMP.says("broken", &[1.0])])]);
    sets(cases, "its quantity begins like another's", &[COLD], vec![machine(&[COLD.first_pass()])]);
    sets(cases, "its state stands before its id, and its note holds the same words", &[LOAD], vec![machine(&[LOAD.first_pass()])]);
    sets(cases, "its lines are written without spaces", &[LEAKS], vec![machine(&[LEAKS.first_pass()])]);
    sets(cases, "it is the last line of a file that doesn't end it", &[PIXEL], vec![machine(&[PIXEL.first_pass()])]);
    sets(cases, "the lines of its file end as on Windows", &[YARD_CLOCK], vec![machine(&[YARD_CLOCK.first_pass()])]);
    sets(cases, "it stands in the file that the documents make", &[PERIOD], vec![machine(&[PERIOD.first_pass()])]);
    const ALL: &[Row] = &[CLOCK, LOAD, LEAKS, PIXEL, YARD_CLOCK, PERIOD];
    sets(cases, "six rows in three files", ALL, vec![machine(&ALL.iter().map(|row| row.first_pass()).collect::<Vec<_>>())]);
    let each: Machines = ALL.iter().map(|row| machine(&[row.first_pass()])).collect();
    sets(cases, "six rows, and each on another machine", ALL, each);
    // Each value was judged where it was measured, and will be again.
    sets(cases, "its value lies outside of the limit", ONE, vec![machine(&[CLOCK.says("first pass", &[8.0])])]);
    let words = |text: &str| text.replace(',', " ,\n\t").replace(':', " : ");
    sets(cases, "its file is written with more space", ONE, vec![words(&machine(&[CLOCK.first_pass()]))]);
    sets(
        cases,
        "its file says more than it has to",
        ONE,
        vec![machine(&[json!({ "machine": "windows", "values": [0.25], "verdict": "first pass", "quantity": CLOCK.2, "id": CLOCK.1 }), mac()])],
    );
}

/// A row that is no target has to be measured by one of them. Otherwise nothing is set, not even what was earned.
fn not_measured(cases: &mut Cases) {
    const MISS: Row = Row(SIMULATION, "PEN-V2", "height after 10 swings", "", 41.85);
    let gone = |row: Row| machine(&[row.says("not here", &[]), CLOCK.first_pass()]);
    let other = || machine(&[CLOCK.first_pass()]);
    for (name, row) in [("passing", LAMP), ("a miss", MISS)] {
        let end = End::Naming(row.1);
        keeps(cases, &format!("a row that is {name}, and the only machine couldn't measure it"), end, vec![gone(row)]);
        keeps(cases, &format!("a row that is {name}, and none of two machines could measure it"), end, vec![gone(row), gone(row)]);
        keeps(cases, &format!("a row that is {name}, one machine couldn't measure it and the next doesn't know it"), end, vec![gone(row), other()]);
        keeps(cases, &format!("a row that is {name}, one machine doesn't know it and the next couldn't measure it"), end, vec![other(), gone(row)]);
        let verdict = if row.1 == LAMP.1 { "holds" } else { "not yet" };
        let measured = || machine(&[row.says(verdict, &[row.4])]);
        sets(cases, &format!("a row that is {name}, and only the second machine could measure it"), &[CLOCK], vec![gone(row), measured()]);
        sets(cases, &format!("a row that is {name}, and only the first machine could measure it"), &[CLOCK], vec![measured(), gone(row)]);
    }
    sets(cases, "rows that are passing or a miss stand in no file", &[CLOCK], vec![other(), other()]);
    keeps(
        cases,
        "two rows, each measured by the other machine, and a third by none",
        End::Naming("PEN-V2"),
        vec![
            machine(&[LAMP.says("holds", &[LAMP.4]), CLOCK.says("not here", &[]), MISS.says("not here", &[])]),
            machine(&[LAMP.says("not here", &[]), CLOCK.first_pass(), MISS.says("not here", &[])]),
        ],
    );
    // Here the row passes on main, for each kind of place where it may run.
    for (venue, end) in [
        ("graphics card", End::Well),
        ("design script", End::Well),
        ("software graphics", End::Naming("LAB-06")),
        ("several machines", End::Naming("LAB-06")),
        ("headless mission", End::Naming("LAB-06")),
    ] {
        let change = move |f: &Folder| f.swap(LAB, PIXEL.3, &format!("venue = \"{venue}\"\nstate = \"passing\""));
        let machines = vec![machine(&[PIXEL.says("not here", &[])]), machine(&[PIXEL.says("not here", &[])])];
        let ask = move |f: &Folder| settled(f, &machines, end, &[f.files_in(".")?]);
        cases.asked(&format!("settle: a passing row for the venue {venue}, which no machine could measure"), matches!(end, End::Well), change, ask);
    }
}

/// Then `error` has nothing to measure any more. What is left has to be in order for whoever judges the change next.
fn a_miss_judged_again(cases: &mut Cases) {
    const ROW: &str = "heat given";
    let entry = json!([{ "id": "LAB-06", "quantity": ROW, "verdict": "first pass", "values": [49.0] }]).to_string();
    let ask = move |_: &Folder| {
        // A whole repository, which the other cases don't need.
        let f = lab::repository();
        lab::write_guard(&f)?;
        f.becomes_main()?;
        let results = Folder::new();
        results.write("results.json", &entry)?;
        let file = results.path().join("results.json").to_string_lossy().into_owned();
        let mut wrong = Vec::new();
        for words in [vec!["settle".to_string(), file], vec!["register".into()], vec!["guard".into()]] {
            let outcome = xtask(&f, &words)?;
            if !outcome.passed() {
                wrong.push(Wrong::Refused(format!("{}: {}", words[0], outcome.told())));
            }
        }
        let rows = f.read(lab::ROWS)?;
        let row = rows.split("[[check]]").find(|row| row.contains(ROW));
        if !row.is_some_and(|row| row.contains("state = \"passing\"")) {
            wrong.push(Wrong::Refused(format!("LAB-06 should be passing now, but the rows are\n{rows}")));
        }
        Ok(wrong)
    };
    cases.asked("settle: a miss that is now within its limit, judged by the register and the guard", true, |_| Ok(()), ask);
}

/// A miss that is now within its limit. Whether its `error` goes with the state, the documents don't say.
fn a_miss(cases: &mut Cases) {
    let entry = json!([{ "id": "PEN-V2", "quantity": "height after 10 swings", "verdict": "first pass", "values": [44.0] }]).to_string();
    cases.asked(
        "settle: a miss that is now within its limit",
        true,
        |_| Ok(()),
        move |f| {
            let kept = SIMULATION_TEXT.replace("state = \"miss\"", "state = \"passing\"");
            let gone = kept.replace("error = 7.0\n", "");
            let files = f.files_in(".")?;
            let with = |text: String| {
                files.iter().map(|(path, old)| (path.clone(), if path == SIMULATION { text.clone().into_bytes() } else { old.clone() })).collect()
            };
            settled(f, std::slice::from_ref(&entry), End::Well, &[with(gone), with(kept)])
        },
    );
}

fn not_earned(cases: &mut Cases) {
    let pass = || machine(&[CLOCK.first_pass()]);
    for verdict in ["not yet", "broken"] {
        let fail = || machine(&[CLOCK.says(verdict, &[8.0])]);
        keeps(cases, &format!("one machine passed and the next says {verdict}"), End::Well, vec![pass(), fail()]);
        keeps(cases, &format!("one machine says {verdict} and the next passed"), End::Well, vec![fail(), pass()]);
        keeps(cases, &format!("the second of three machines says {verdict}"), End::Well, vec![pass(), fail(), pass()]);
        keeps(cases, &format!("one machine says both, first pass and {verdict}"), End::Well, vec![machine(&[CLOCK.first_pass(), CLOCK.says(verdict, &[8.0])])]);
        keeps(cases, &format!("one machine says both, {verdict} and first pass"), End::Well, vec![machine(&[CLOCK.says(verdict, &[8.0]), CLOCK.first_pass()])]);
        keeps(cases, &format!("the only machine says {verdict}"), End::Well, vec![fail()]);
    }
    keeps(
        cases,
        "a value that isn't a number",
        End::Well,
        vec![json!([{ "id": CLOCK.1, "quantity": CLOCK.2, "verdict": "not yet", "values": [null] }]).to_string()],
    );
    keeps(cases, "no machine could measure it", End::Well, vec![machine(&[CLOCK.says("not here", &[])]), machine(&[CLOCK.says("not here", &[])])]);
    keeps(cases, "a machine says that a target holds", End::Well, vec![machine(&[CLOCK.says("holds", &[1.0])])]);
    keeps(cases, "no machine measured anything", End::Well, vec!["[]".into(), "[]".into()]);
    // What has passed is set already, and only a document can set it back.
    keeps(cases, "a passing row that passed for the first time", End::Well, vec![machine(&[LAMP.first_pass()])]);
    for (verdict, value) in [("holds", 9.5), ("not yet", 1.0), ("broken", 1.0)] {
        keeps(cases, &format!("a passing row, and a machine says {verdict}"), End::Well, vec![machine(&[LAMP.says(verdict, &[value])])]);
    }
}

/// The register can change between the measurement and this, and a stranger can name any row. Whether the program says
/// something about it, the documents don't say, but it may not set another.
fn no_such_row(cases: &mut Cases) {
    let unchanged = |cases: &mut Cases, name: &str, id: &str, quantity: &str| {
        let text = json!([{ "id": id, "quantity": quantity, "verdict": "first pass", "values": [1.0] }]).to_string();
        keeps(cases, name, End::Either, vec![text]);
    };
    unchanged(cases, "an id that the register doesn't have", "LAB-09", CLOCK.2);
    unchanged(cases, "a quantity that its check doesn't have", "LAB-01", "clock error after a day");
    unchanged(cases, "a quantity of another check", "LAB-03", CLOCK.2);
    unchanged(cases, "the start of a quantity", "LAB-01", "clock error");
    unchanged(cases, "a quantity in capitals", "LAB-01", "Clock error after 2 hours");
    unchanged(cases, "a quantity with a space more", "LAB-01", "clock error after 2 hours ");
    unchanged(cases, "a quantity as the file writes it, with its slashes", "LAB-02", "load × 2, \\\"tip\\\"");
    unchanged(cases, "no id and no quantity", "", "");
    unchanged(cases, "a quantity that goes on with a state", "LAB-05", "answers of the lamp\"\nstate = \"passing\"\nnote = \"");
    unchanged(cases, "an id that is a path", "../lab/checks", CLOCK.2);
    unchanged(cases, "a pattern for every quantity", "LAB-01", ".*");
    // The state of such a row repeats what the document says, and no test confirms it.
    unchanged(cases, "a row of a design script", NEEDLE.1, NEEDLE.2);
}

/// Words that mean no first pass, though they look like it.
fn wrong_words(cases: &mut Cases) {
    for verdict in ["First pass", "first pass ", "first  pass", "first pass\n", "passing", "pass", "firstpass", "", "first pass, not yet"] {
        keeps(cases, &format!("the verdict {verdict:?}"), End::Either, vec![machine(&[CLOCK.says(verdict, &[1.0])])]);
    }
    let both = machine(&[CLOCK.first_pass()]).replace("\"verdict\":", "\"verdict\":\"not yet\",\"verdict\":");
    keeps(cases, "an entry with two verdicts", End::Either, vec![both]);
}

/// A file that can't be read may have held the word that a check failed. So nothing is set, and the program says so.
fn damaged(cases: &mut Cases) {
    let good = machine(&[CLOCK.first_pass()]);
    let comma = good.find(',').map_or(good.len(), |place| place + 1);
    let deep = "[".repeat(200_000);
    let cut = [
        ("empty", String::new()),
        ("cut off after a comma", good[..comma].to_string()),
        ("cut off before its last bracket", good.trim_end_matches(']').to_string()),
        ("followed by more", format!("{good}{good}")),
        ("a page of an error", "<html>502</html>".into()),
        ("one entry without a list", CLOCK.first_pass().to_string()),
        ("nothing but null", "null".into()),
        ("nested deeper than any reader goes", deep),
        ("a list of numbers", "[1, 2]".into()),
        ("an entry without its verdict", json!([{ "id": CLOCK.1, "quantity": CLOCK.2, "values": [1.0] }]).to_string()),
        ("an entry without its quantity", json!([{ "id": CLOCK.1, "verdict": "first pass", "values": [1.0] }]).to_string()),
        ("an entry with a number for its verdict", json!([{ "id": CLOCK.1, "quantity": CLOCK.2, "verdict": 1, "values": [1.0] }]).to_string()),
    ];
    for (name, text) in cut {
        keeps(cases, &format!("a file that is {name}"), End::Badly, vec![text.clone()]);
        keeps(cases, &format!("a good file and then one that is {name}"), End::Badly, vec![good.clone(), text]);
    }
    let beside = |make: fn(&Folder) -> Planted| {
        let good = good.clone();
        move |f: &Folder| {
            let results = Folder::new();
            results.write("good.json", &good)?;
            make(&results)?;
            let wanted = f.files_in(".")?;
            let place = |name: &str| results.path().join(name).to_string_lossy().into_owned();
            let outcome = xtask(f, &["settle".into(), place("good.json"), place("other.json")])?;
            let right = !outcome.passed() && f.files_in(".")? == wanted;
            Ok(if right { Vec::new() } else { vec![Wrong::LetThrough(outcome.told())] })
        }
    };
    cases.asked("settle: a good file and one that isn't there", false, |_| Ok(()), beside(|_| Ok(())));
    cases.asked("settle: a good file and one that is no text", false, |_| Ok(()), beside(|f| f.write_bytes("other.json", &[0xff, 0xfe, 0, 1])));
    cases.asked("settle: a good file and a folder", false, |_| Ok(()), beside(|f| f.write("other.json/a", "")));
}
