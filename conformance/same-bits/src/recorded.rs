//! The recorded hashes, in `baselines/`. A change that alters one goes in only if it says so (docs/tech/07, section 3).

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

use toml::{Table, Value};

use crate::compare::{Machine, NOT_OURS};
use crate::machine::repository;
use crate::maths::fingerprint;
use crate::sheet::{Answer, Sheet, shown};

pub const FILE: &str = "baselines/flights.toml";
const HEAD: &str = "\
# What the machines agreed on, written by the merge job, or by: cargo run --release --package conformance-same-bits -- record <folder>
# hash is that of the World at the end of a flight, as `helio run` prints it, and all is the fingerprint of every answer of
# the flight. content is that of its file and of what was asked, so with another content the flight itself is another one.
";
/// The label on a pull request that says so.
pub const LABEL: &str = "alters results";
/// So many flights are named in the one line that is shown even if all is well.
const NAMED: usize = 5;
/// The name of a flight stands on `main` for good, so it is short and has only letters, digits and these.
const SIGNS: &str = " ,:_-";
const LONGEST: usize = 80;

/// For each flight of ours its content, its last hash and the fingerprint of all its answers, as far as it has them.
fn of(sheet: &Sheet) -> Vec<(&str, Table)> {
    let flights = sheet.answers.chunk_by(|a, b| a.to.flight == b.to.flight).filter(|answers| !answers[0].to.flight.starts_with(NOT_OURS));
    let record = |answers: &[Answer]| {
        let last = |what: &str| answers.iter().rfind(|answer| answer.to.what == what).map(|answer| answer.is.clone());
        let all: Vec<String> = answers.iter().map(|answer| format!("{}\t{}\t{}", answer.to.moment, answer.to.what, answer.is)).collect();
        // `helio drive` answers {"hash":"c5e441620ac606a8"}.
        let hash = last("hash").map(|answer| answer.trim_start_matches(r#"{"hash":""#).trim_end_matches(r#""}"#).to_string());
        let parts = [("content", last("content")), ("hash", hash), ("all", Some(fingerprint(&all)))];
        parts.into_iter().filter_map(|(key, value)| Some((key.to_string(), value?.into()))).collect()
    };
    flights.map(|answers| (answers[0].to.flight.as_str(), record(answers))).collect()
}

/// What the file says when the machines agree on this sheet.
pub fn text(machines: &[Machine]) -> Result<String, String> {
    let first = machines.first().ok_or("There is no sheet to record.")?;
    let mut text = String::from(HEAD);
    let names: Vec<&str> = machines.iter().map(|machine| machine.name.as_str()).collect();
    writeln!(text, "# From {} at commit {}.\n", names.join(", "), first.sheet.commit().unwrap_or("unknown")).map_err(|e| e.to_string())?;
    for (flight, record) in of(&first.sheet) {
        writeln!(text, "{} = {}", Value::from(flight), Value::from(record)).map_err(|e| e.to_string())?;
    }
    Ok(text)
}

/// What is recorded here, or nothing as long as there is no file.
pub fn read() -> Result<Table, String> {
    read_in(repository())
}

/// The same in another copy of the repository.
pub fn read_in(copy: &Path) -> Result<Table, String> {
    match std::fs::read_to_string(copy.join(FILE)) {
        Ok(text) => text.parse().map_err(|e| format!("{FILE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Table::new()),
        Err(e) => Err(format!("{FILE}: {e}")),
    }
}

/// A flight that isn't as recorded.
struct Moved<'a> {
    flight: &'a str,
    what: String,
    how: How,
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    /// An old result is another one now, or gone.
    Altered,
    /// Nobody had recorded it, or it flies something else than the recorded one, whose result says nothing about it then.
    New,
}

fn moved<'a>(recorded: &'a Table, sheet: &'a Sheet) -> Vec<Moved<'a>> {
    let now = of(sheet);
    let mut moved = Vec::new();
    for (flight, record) in &now {
        let Some(old) = recorded.get(*flight).and_then(Value::as_table) else {
            moved.push(Moved { flight, what: "is not recorded yet".into(), how: How::New });
            continue;
        };
        // One that the sheet lacks moved too.
        let keys: BTreeSet<&str> = record.keys().chain(old.keys()).map(String::as_str).collect();
        let parts: Vec<&str> = keys.into_iter().filter(|key| old.get(*key) != record.get(*key)).collect();
        if parts.contains(&"content") {
            moved.push(Moved { flight, what: "is another flight than the recorded one".into(), how: How::New });
        } else if !parts.is_empty() {
            moved.push(Moved { flight, what: format!("is not as recorded, its {}", parts.join(" and ")), how: How::Altered });
        }
    }
    let gone = recorded.keys().filter(|flight| now.iter().all(|(name, _)| name != flight));
    moved.extend(gone.map(|flight| Moved { flight, what: "is recorded and not flown any more".into(), how: How::Altered }));
    moved
}

/// The first of them by name.
fn named(moved: &[&Moved]) -> String {
    let mut names: Vec<String> = moved.iter().take(NAMED).map(|one| shown(one.flight)).collect();
    // not a limit: how many are named to people
    if moved.len() > NAMED {
        names.push("others".into());
    }
    names.join(", ")
}

/// How many are not as recorded and the first of them in one line, and then a line for each.
pub fn told(recorded: &Table, sheet: &Sheet) -> Vec<String> {
    let moved = moved(recorded, sheet);
    let first = match moved.len() {
        0 => format!("all {} flights and functions are as recorded in {FILE}", of(sheet).len()),
        n => format!("{n} not as recorded in {FILE}: {}", named(&moved.iter().collect::<Vec<_>>())),
    };
    std::iter::once(first).chain(moved.iter().map(|one| format!("{} {}", shown(one.flight), one.what))).collect()
}

/// What stands in the sheet and may not be recorded. Anybody's code wrote the sheet, and the file is protected.
fn unfit(sheet: &Sheet) -> Vec<String> {
    let mut seen = BTreeSet::new();
    // not a limit: which names a protected file may hold
    let is_name = |flight: &str| flight.len() <= LONGEST && !flight.is_empty() && flight.chars().all(|c| c.is_ascii_alphanumeric() || SIGNS.contains(c));
    let is_print = |value: &Value| value.as_str().is_some_and(|text| text.len() == 16 && text.chars().all(|c| c.is_ascii_hexdigit()));
    let unfit = of(sheet).into_iter().filter_map(|(flight, record)| {
        // not a limit: which of three words says what is wrong
        let what = match () {
            () if !is_name(flight) => "has a name that can't be recorded",
            () if !seen.insert(flight) => "is in the sheet in two places",
            () if !record.values().all(is_print) => "has a hash that is none",
            () => return None,
        };
        Some(format!("{} {what}", shown(flight)))
    });
    unfit.collect()
}

/// What a change says of itself.
#[derive(Clone, Copy)]
pub struct Says {
    /// Its pull request has the label.
    pub alters: bool,
    /// It touches this package, where the flights and the questions are. No other change can bring a new one.
    pub asks: bool,
}

/// What comes of a change whose flights are on these sheets, which agree.
pub struct Settled {
    /// Whether it may go in: it alters no recorded result, or says that it does.
    pub may: bool,
    /// What the file has to say then, if that is something new.
    pub text: Option<String>,
    /// The first line says it all.
    pub lines: Vec<String>,
}

/// `recorded` is what `main` has, because a change can't excuse itself with what it writes there. `its` is what the change has.
pub fn settle(recorded: &Table, its: &Table, machines: &[Machine], says: Says) -> Result<Settled, String> {
    let sheet = &machines.first().ok_or("There is no sheet to compare with the recorded results.")?.sheet;
    let refused = |first: String, lines: Vec<String>| Ok(Settled { may: false, text: None, lines: [vec![first], lines].concat() });
    let unfit = unfit(sheet);
    if let Some(one) = unfit.first() {
        return refused(format!("The flights can't be recorded: {one}"), unfit.clone());
    }
    let all = moved(recorded, sheet);
    let lines: Vec<String> = all.iter().map(|one| format!("{} {}", shown(one.flight), one.what)).collect();
    let (altered, new): (Vec<&Moved>, Vec<&Moved>) = all.iter().partition(|one| one.how == How::Altered);
    // not a limit: whether there is one at all
    if !new.is_empty() && !says.asks {
        return refused(format!("New flights, and the change doesn't touch conformance/same-bits, where they are: {}", named(&new)), lines);
    }
    let first = match altered.len() {
        0 if says.alters => "Labeled as altering results, and it alters none".into(),
        0 => told(recorded, sheet).swap_remove(0),
        n if says.alters => format!("Alters recorded results, as its label says, {n} in all: {}", named(&altered)),
        n => {
            return refused(format!("Alters recorded results. If that is meant, label it \"{LABEL}\" and ask again. {n} in all: {}", named(&altered)), lines);
        }
    };
    let text = if moved(its, sheet).is_empty() { None } else { Some(text(machines)?) };
    Ok(Settled { may: true, text, lines: [vec![first], lines].concat() })
}
