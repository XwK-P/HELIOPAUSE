//! The first recorded hashes, in `baselines/`. They show what moved and stop nothing.

use std::fmt::Write;

use toml::{Table, Value};

use crate::compare::{Machine, NOT_OURS};
use crate::machine::repository;
use crate::maths::fingerprint;
use crate::sheet::{Answer, Sheet};

pub const FILE: &str = "baselines/flights.toml";
const HEAD: &str = "\
# What every machine agreed on, written by: cargo run --release --package conformance-same-bits -- record <folder>
# hash is that of the World at the end of a flight, as `helio run` prints it, and all is the fingerprint of every answer of
# the flight. content is that of its file and of what was asked, so with another content the flight itself is another one.
";
/// So many flights are named in the one line that is shown even if all is well, and so much of each name.
const NAMED: usize = 5;
const LONG: usize = 60;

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
    writeln!(text, "# From {} at commit {}.\n", names.join(", "), first.sheet.commit()).map_err(|e| e.to_string())?;
    for (flight, record) in of(&first.sheet) {
        writeln!(text, "{} = {}", Value::from(flight), Value::from(record)).map_err(|e| e.to_string())?;
    }
    Ok(text)
}

/// What is recorded, or nothing as long as there is no file.
pub fn read() -> Result<Table, String> {
    match std::fs::read_to_string(repository().join(FILE)) {
        Ok(text) => text.parse().map_err(|e| format!("{FILE}: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Table::new()),
        Err(e) => Err(format!("{FILE}: {e}")),
    }
}

/// How many are not as recorded and the first of them in one line, and then a line for each.
pub fn told(recorded: &Table, sheet: &Sheet) -> Vec<String> {
    let now = of(sheet);
    let mut moved: Vec<(&str, String)> = Vec::new();
    for (flight, record) in &now {
        let Some(old) = recorded.get(*flight).and_then(Value::as_table) else {
            moved.push((flight, "is not recorded yet".into()));
            continue;
        };
        let parts: Vec<&str> = record.iter().filter(|(key, value)| old.get(*key) != Some(value)).map(|(key, _)| key.as_str()).collect();
        if parts.contains(&"content") {
            moved.push((flight, "is another flight than the recorded one".into()));
        } else if !parts.is_empty() {
            moved.push((flight, format!("is not as recorded, its {}", parts.join(" and "))));
        }
    }
    let gone = recorded.keys().filter(|flight| now.iter().all(|(name, _)| name != flight));
    moved.extend(gone.map(|flight| (flight.as_str(), "is recorded and not flown any more".into())));
    let short = |name: &str| name.chars().take(LONG).collect::<String>();
    let mut names: Vec<String> = moved.iter().take(NAMED).map(|(flight, _)| short(flight)).collect();
    // not a limit: how many are named to people
    if moved.len() > NAMED {
        names.push("others".into());
    }
    let first = match moved.len() {
        0 => format!("all {} flights and functions are as recorded in {FILE}", now.len()),
        n => format!("{n} not as recorded in {FILE}: {}", names.join(", ")),
    };
    std::iter::once(first).chain(moved.iter().map(|(flight, what)| format!("{flight} {what}"))).collect()
}
