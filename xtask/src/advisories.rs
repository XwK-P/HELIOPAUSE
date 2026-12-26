//! Asks osv.dev, which carries the Rust project's own list, whether a library we use has a known vulnerability.
//! It is sent the names and versions of other people's libraries in Cargo.lock and nothing else.

use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::{files, lock};

pub const SERVICE: &str = "https://api.osv.dev";
/// Advisories we have read and that can't touch us, with the reason. The technical director adds one.
const ACCEPTED: [(&str, &str); 0] = [];

pub fn check(service: &str) -> Vec<String> {
    problems(service).unwrap_or_else(|e| vec![format!("known vulnerabilities could not be checked: {e}")])
}

fn problems(service: &str) -> Result<Vec<String>, String> {
    let patched = patched()?;
    let mut libraries = lock::read(&files::read("Cargo.lock")?)?;
    libraries.retain(|p| p.source.is_some() || patched.contains(&p.name));
    if libraries.is_empty() {
        return Ok(Vec::new());
    }
    let queries: Vec<Value> = libraries.iter().map(|p| json!({"package": {"name": p.name, "ecosystem": "crates.io"}, "version": p.version})).collect();
    let answer = curl(&format!("{service}/v1/querybatch"), Some(&json!({"queries": queries}).to_string()))?;
    let results = answer["results"].as_array().ok_or("the answer has no results")?;
    if results.len() != libraries.len() {
        return Err(format!("asked about {} libraries and got {} answers", libraries.len(), results.len()));
    }
    let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (library, result) in libraries.iter().zip(results) {
        if !result["next_page_token"].is_null() {
            return Err(format!("the answer about {} is not complete", library.name));
        }
        for vuln in result["vulns"].as_array().into_iter().flatten() {
            let id = vuln["id"].as_str().ok_or("an advisory has no id")?;
            named.entry(id.to_owned()).or_default().push(format!("{} {}", library.name, library.version));
        }
    }
    let mut found = Vec::new();
    for (id, libraries) in &named {
        let details = curl(&format!("{service}/v1/vulns/{id}"), None)?;
        let text = format!("{}: {id}, {}", libraries.join(", "), details["summary"].as_str().unwrap_or("no summary"));
        match dismissed(id, &details, &named) {
            Some(why) => println!("note  {text} ({why})"),
            None => found.push(text),
        }
    }
    Ok(found)
}

/// Libraries we patched. Cargo.lock doesn't tell them from our own crates.
fn patched() -> Result<Vec<String>, String> {
    let manifests = files::below("third_party").map_err(|e| format!("third_party: {e}"))?;
    let mut found = Vec::new();
    for path in manifests.iter().filter(|p| p.ends_with("/Cargo.toml")) {
        let table: toml::Table = toml::from_str(&files::read(path)?).map_err(|e| format!("{path}: {e}"))?;
        found.extend(table.get("package").and_then(|p| p.get("name")).and_then(toml::Value::as_str).map(str::to_owned));
    }
    Ok(found)
}

/// Why an advisory doesn't stop us, if it doesn't.
fn dismissed(id: &str, details: &Value, named: &BTreeMap<String, Vec<String>>) -> Option<String> {
    if let Some((_, why)) = ACCEPTED.iter().find(|(accepted, _)| *accepted == id) {
        return Some((*why).to_owned());
    }
    if !details["withdrawn"].is_null() {
        return Some("withdrawn".into());
    }
    // GitHub repeats advisories of the Rust project. The original decides.
    let mut aliases = details["aliases"].as_array().into_iter().flatten().filter_map(Value::as_str);
    if let Some(original) = aliases.find(|a| !id.starts_with("RUSTSEC-") && a.starts_with("RUSTSEC-") && named.contains_key(*a)) {
        return Some(format!("same as {original}"));
    }
    // Set for libraries nobody maintains and the like, which is no hole by itself.
    let affected = details["affected"].as_array().filter(|a| !a.is_empty())?;
    let kinds: Option<Vec<&str>> = affected.iter().map(|a| a["database_specific"]["informational"].as_str()).collect();
    kinds.map(|k| k[0].to_owned())
}

/// Asks with curl, which every system we build on has.
fn curl(url: &str, body: Option<&str>) -> Result<Value, String> {
    let mut command = Command::new("curl");
    command.args(["--silent", "--show-error", "--fail", "--location", "--max-time", "60", "--retry", "2"]);
    if body.is_some() {
        command.args(["--header", "Content-Type: application/json", "--data-binary", "@-"]);
    }
    let mut child = command.arg(url).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("curl: {e}"))?;
    if let (Some(mut pipe), Some(body)) = (child.stdin.take(), body) {
        // A failure to write shows in curl's own answer.
        let _ = pipe.write_all(body.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err(format!("{url}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("{url}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_real_hole_stops_us() {
        let named = BTreeMap::from([("RUSTSEC-1".to_owned(), vec![])]);
        let why = |id: &str, details: Value| dismissed(id, &details, &named);
        assert_eq!(why("RUSTSEC-1", json!({"aliases": ["GHSA-1"], "affected": [{"database_specific": {}}]})), None);
        assert_eq!(why("RUSTSEC-1", json!({})), None);
        assert_eq!(why("GHSA-2", json!({"aliases": ["RUSTSEC-9"]})), None);
        assert_eq!(why("GHSA-1", json!({"aliases": ["RUSTSEC-1"]})), Some("same as RUSTSEC-1".into()));
        assert_eq!(why("RUSTSEC-1", json!({"withdrawn": "2026-01-01"})), Some("withdrawn".into()));
        let old = json!({"database_specific": {"informational": "unmaintained"}});
        assert_eq!(why("RUSTSEC-1", json!({"affected": [old]})), Some("unmaintained".into()));
        assert_eq!(why("RUSTSEC-1", json!({"affected": [old, {"database_specific": {}}]})), None);
    }
}
