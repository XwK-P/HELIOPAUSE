//! The first recorded hashes, in `baselines/`. They show what moved and stop nothing.

use std::fmt::Write;
use std::path::PathBuf;

use toml::Table;

use crate::compare::{Machine, NOT_OURS};
use crate::machine::repository;
use crate::maths::fingerprint;
use crate::sheet::Sheet;

const FILE: &str = "baselines/flights.toml";
const HEAD: &str = "\
# What every machine agreed on, written by: cargo run --release --package conformance-same-bits -- record <folder>
# hash is that of the World at the end of a flight, as `helio run` prints it, and all is the fingerprint of every answer of
# the flight. content is that of its file and of what was asked, so with another content the flight itself is another one.
";

fn path() -> PathBuf {
    repository().join(FILE)
}

/// For each flight of ours its content, its last hash and the fingerprint of all its answers, as far as it has them.
fn of(sheet: &Sheet) -> Vec<(&str, Table)> {
    let flights = sheet.answers.chunk_by(|a, b| a.to.flight == b.to.flight).filter(|answers| !answers[0].to.flight.starts_with(NOT_OURS));
    let record = |answers: &[crate::sheet::Answer]| {
        let last = |what: &str| answers.iter().rfind(|answer| answer.to.what == what).map(|answer| answer.is.clone());
        let all: Vec<String> = answers.iter().map(|answer| format!("{}\t{}\t{}", answer.to.moment, answer.to.what, answer.is)).collect();
        // `helio drive` answers {"hash":"c5e441620ac606a8"}.
        let hash = last("hash").map(|answer| answer.trim_start_matches(r#"{"hash":""#).trim_end_matches(r#""}"#).to_string());
        let parts = [("content", last("content")), ("hash", hash), ("all", Some(fingerprint(&all)))];
        parts.into_iter().filter_map(|(key, value)| Some((key.to_string(), value?.into()))).collect()
    };
    flights.map(|answers| (answers[0].to.flight.as_str(), record(answers))).collect()
}

/// Writes down what the machines agree on.
pub fn record(machines: &[Machine]) -> Result<String, String> {
    let first = machines.first().ok_or("There is no sheet to record.")?;
    let mut text = String::from(HEAD);
    let names: Vec<&str> = machines.iter().map(|machine| machine.name.as_str()).collect();
    writeln!(text, "# From {} at commit {}.\n", names.join(", "), first.sheet.about["commit"]).map_err(|e| e.to_string())?;
    for (flight, record) in of(&first.sheet) {
        writeln!(text, "{} = {}", toml::Value::from(flight), toml::Value::from(record)).map_err(|e| e.to_string())?;
    }
    std::fs::write(path(), text).map_err(|e| format!("{FILE}: {e}"))?;
    Ok(format!("wrote {FILE}"))
}

/// What is not as recorded, in lines for people.
pub fn told(machine: &Machine) -> Result<Vec<String>, String> {
    if !path().exists() {
        return Ok(vec![format!("nothing is recorded in {FILE} yet")]);
    }
    let recorded: Table = std::fs::read_to_string(path()).map_err(|e| format!("{FILE}: {e}"))?.parse().map_err(|e| format!("{FILE}: {e}"))?;
    let now = of(&machine.sheet);
    let mut lines = Vec::new();
    for (flight, record) in &now {
        let Some(old) = recorded.get(*flight).and_then(toml::Value::as_table) else {
            lines.push(format!("not recorded yet: {flight}"));
            continue;
        };
        let moved: Vec<&str> = record.iter().filter(|(key, value)| old.get(*key) != Some(value)).map(|(key, _)| key.as_str()).collect();
        if moved.contains(&"content") {
            lines.push(format!("another flight than the recorded one: {flight}"));
        } else if !moved.is_empty() {
            lines.push(format!("not as recorded: {flight}, its {}", moved.join(" and ")));
        }
    }
    let gone = recorded.keys().filter(|flight| now.iter().all(|(name, _)| name != flight));
    lines.extend(gone.map(|flight| format!("recorded and not flown any more: {flight}")));
    Ok(lines)
}
