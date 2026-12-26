//! The license ledger: every file that ships has an entry that says where it comes from (packs/base/licenses/README.md).

mod names;
mod terms;

use std::collections::BTreeMap;
use std::fs;

use serde::Deserialize;

use crate::{files, fingerprint};

const LEDGER: &str = "licenses.toml";
/// Folders whose every file ships.
const SHIPPED: [&str; 2] = ["packs", "marketing"];
/// What is code, or for us alone, in a crate.
const CODE: [&str; 5] = ["rs", "wgsl", "toml", "md", "py"];
const NOT_SHIPPED: [&str; 3] = ["tests", "benches", "examples"];
/// Keys of our TOML files that name a source and are never shown.
const SOURCES: [&str; 3] = ["source", "evidence", "reference"];

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Entry {
    id: String,
    files: Vec<String>,
    source: String,
    license: String,
    class: String,
    origin: String,
    #[serde(rename = "use")]
    used_as: String,
    evidence: String,
    notice: String,
    conditions: Option<String>,
    made_with: Option<String>,
    sha256: Option<String>,
    // Named only to refuse them by name.
    territory: Option<toml::Value>,
    revenue_cap: Option<toml::Value>,
}

struct Placed {
    ledger: String,
    entry: Entry,
    /// The files it covers, as paths from the root.
    covers: Vec<String>,
}

impl Placed {
    fn name(&self) -> String {
        format!("{}: {}", self.ledger, self.entry.id)
    }
}

pub fn check() -> Vec<String> {
    problems().unwrap_or_else(|e| vec![e])
}

/// Prints what belongs in each entry's `sha256`.
pub fn fingerprints() -> Result<(), String> {
    for placed in entries(&shipped()?)?.iter().filter(|p| !p.covers.is_empty()) {
        println!("{}  {}", fingerprint_of(placed)?, placed.name());
    }
    Ok(())
}

fn problems() -> Result<Vec<String>, String> {
    let shipped = shipped()?;
    let all = entries(&shipped)?;
    let mut found = Vec::new();
    for path in files::below(".").map_err(|e| e.to_string())? {
        if files::extension(&path).to_lowercase().starts_with("blend") {
            found.push(format!("{path}: Blender files stay out of the repository"));
        }
    }
    for placed in &all {
        found.extend(faults(&placed.entry, &all).into_iter().map(|f| format!("{}: {f}", placed.name())));
        found.extend(changed(placed)?);
    }
    for file in &shipped {
        let claims: Vec<&Placed> = all.iter().filter(|p| p.covers.contains(file)).collect();
        match claims[..] {
            [] => found.push(format!("{file}: ships and has no entry in a {LEDGER}")),
            [one] if one.entry.used_as == "citation" => {}
            [_] => found.extend(real_names(file)?),
            _ => found.push(format!("{file}: has more than one entry: {}", claims.iter().map(|p| p.name()).collect::<Vec<_>>().join(", "))),
        }
    }
    Ok(found)
}

/// Every file that reaches a player and is not code.
fn shipped() -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for top in SHIPPED {
        found.extend(files::below(top).map_err(|e| format!("{top}: {e}"))?);
    }
    let in_crates = files::below("crates").map_err(|e| format!("crates: {e}"))?;
    found.extend(in_crates.into_iter().filter(|p| !CODE.contains(&files::extension(p)) && !p.split('/').skip(2).any(|part| NOT_SHIPPED.contains(&part))));
    found.retain(|p| !matches!(p.rsplit('/').next(), Some(LEDGER | "README.md")));
    Ok(found)
}

fn entries(shipped: &[String]) -> Result<Vec<Placed>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Ledger {
        #[serde(default)]
        asset: Vec<Entry>,
    }
    let mut all = Vec::new();
    for top in SHIPPED.into_iter().chain(["crates"]) {
        let ledgers = files::below(top).map_err(|e| format!("{top}: {e}"))?;
        for path in ledgers.into_iter().filter(|p| p.rsplit('/').next() == Some(LEDGER)) {
            let read: Ledger = toml::from_str(&files::read(&path)?).map_err(|e| format!("{path}: {e}"))?;
            let folder = &path[..path.len() - LEDGER.len()];
            for entry in read.asset {
                let covers = |file: &&String| file.strip_prefix(folder).is_some_and(|rest| entry.files.iter().any(|pattern| matches(pattern, rest)));
                let covers = shipped.iter().filter(covers).cloned().collect();
                all.push(Placed { ledger: path.clone(), entry, covers });
            }
        }
    }
    Ok(all)
}

/// `*` stands for any text without a slash, `**` for any text, and `**/` for any folders or none.
fn matches(pattern: &str, path: &str) -> bool {
    let Some(star) = pattern.find('*') else { return pattern == path };
    let Some(rest) = path.strip_prefix(&pattern[..star]) else { return false };
    let deep = pattern[star..].starts_with("**");
    if (star == 0 || pattern[..star].ends_with('/')) && pattern[star..].strip_prefix("**/").is_some_and(|after| matches(after, rest)) {
        return true;
    }
    let after = &pattern[star + if deep { 2 } else { 1 }..];
    let ends = rest.char_indices().map(|(i, _)| i).chain([rest.len()]);
    ends.take_while(|&i| deep || !rest[..i].contains('/')).any(|i| matches(after, &rest[i..]))
}

/// Whether a value only holds the place of one, as "", "...", "TODO: ask", "n/a" and "unknown" do.
fn says_nothing(value: &str) -> bool {
    let value = value.trim().to_lowercase();
    let first = value.split(|c: char| !c.is_alphanumeric()).find(|word| !word.is_empty());
    first.is_none_or(|word| ["todo", "tbd", "tbc", "fixme", "xxx", "unknown", "unclear"].contains(&word)) || ["n/a", "na"].contains(&value.as_str())
}

/// What is wrong with an entry's words.
fn faults(e: &Entry, all: &[Placed]) -> Vec<String> {
    let mut found = Vec::new();
    for (key, value) in [("id", &e.id), ("source", &e.source), ("license", &e.license), ("evidence", &e.evidence), ("notice", &e.notice)] {
        if says_nothing(value) || key != "notice" && value.trim().eq_ignore_ascii_case("none") {
            found.push(format!("has no {key}: \"{value}\""));
        }
    }
    for (key, value, words) in [("class", &e.class, &terms::CLASSES[..]), ("origin", &e.origin, &terms::ORIGINS), ("use", &e.used_as, &terms::USES)] {
        if !words.contains(&value.as_str()) {
            found.push(format!("{key} = \"{value}\" is not one of {}", words.join(", ")));
        }
    }
    found.extend(terms::refused(&e.license, &e.class));
    if e.class == "attribution" && e.notice.trim().to_lowercase() == "none" {
        found.push("is of the class attribution, so its notice is the text to show".into());
    }
    for (key, given) in [("territory", &e.territory), ("revenue_cap", &e.revenue_cap)] {
        if given.is_some() {
            found.push(format!("has a {key}. We only ship what we may sell everywhere and without a limit"));
        }
    }
    if e.conditions.as_deref().is_some_and(says_nothing) {
        found.push("has empty conditions".into());
    }
    if all.iter().filter(|p| p.entry.id == e.id).count() > 1 {
        found.push("another entry has the same id".into());
    }
    let tool = |id: &str| all.iter().any(|p| p.entry.id == id && p.entry.used_as == "tool");
    if e.origin == "generated" {
        if !terms::GENERATED_USES.contains(&e.used_as.as_str()) {
            found.push(format!("may not be generated: only {} may", terms::GENERATED_USES.join(", ")));
        }
        if !e.made_with.as_deref().is_some_and(tool) {
            found.push("is generated, and made_with doesn't name the entry of a tool".into());
        }
    } else if e.made_with.is_some() {
        found.push("has made_with, so its origin is generated".into());
    }
    found
}

/// Patterns that match nothing, and files that are not what the entry was written for.
fn changed(placed: &Placed) -> Result<Vec<String>, String> {
    let (e, name) = (&placed.entry, placed.name());
    let folder = &placed.ledger[..placed.ledger.len() - LEDGER.len()];
    let used = |pattern: &&String| placed.covers.iter().any(|f| matches(pattern, &f[folder.len()..]));
    let mut found: Vec<String> = e.files.iter().filter(|p| !used(p)).map(|p| format!("{name}: no shipped file matches {p}")).collect();
    if e.files.is_empty() && e.used_as != "tool" {
        found.push(format!("{name}: names no files, which only the entry of a tool may"));
    }
    let blanket = |pattern: &&String| pattern.rsplit('/').next().is_some_and(|file| file.contains('*') && matches!(files::extension(file), "" | "*" | "**"));
    found.extend(e.files.iter().filter(blanket).map(|p| format!("{name}: {p} takes in every kind of file. End it with one, such as *.toml")));
    if placed.covers.is_empty() || e.class == "ours" && e.sha256.is_none() && all_text(&placed.covers)? {
        return Ok(found);
    }
    let now = fingerprint_of(placed)?;
    match &e.sha256 {
        None if e.class == "ours" => {
            found.push(format!("{name}: covers files that are not text, so that a picture from elsewhere can't pass as ours. Add sha256 = \"{now}\""))
        }
        None => found.push(format!("{name}: has no sha256. It is {now}")),
        Some(then) if *then != now => {
            found.push(format!("{name}: {} changed since the entry was written. If the terms still hold, sha256 is now {now}", placed.covers.join(", ")));
        }
        Some(_) => {}
    }
    Ok(found)
}

fn all_text(paths: &[String]) -> Result<bool, String> {
    for path in paths {
        if String::from_utf8(fs::read(path).map_err(|e| format!("{path}: {e}"))?).is_err() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Of one file its SHA-256. Of several, that of the list of theirs.
fn fingerprint_of(placed: &Placed) -> Result<String, String> {
    let mut each = BTreeMap::new();
    for file in &placed.covers {
        each.insert(file, fingerprint(&fs::read(file).map_err(|e| format!("{file}: {e}"))?));
    }
    if each.len() == 1 {
        return Ok(each.into_values().next().unwrap_or_default());
    }
    let folder = placed.ledger.len() - LEDGER.len();
    let list: String = each.iter().map(|(file, sha)| format!("{sha}  {}\n", &file[folder..])).collect();
    Ok(fingerprint(list.as_bytes()))
}

fn real_names(file: &str) -> Result<Vec<String>, String> {
    let mut found = names::in_path(file);
    let bytes = fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    // Pictures and sounds are looked at by people.
    if let Ok(text) = String::from_utf8(bytes) {
        if files::extension(file) == "toml" {
            let table: toml::Table = toml::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
            shown(&toml::Value::Table(table), &mut found);
        } else {
            found.extend(names::found(&text));
        }
    }
    found.sort_unstable();
    found.dedup();
    Ok(found.into_iter().map(|name| format!("{file}: names {name}, a real name the game may not show")).collect())
}

/// Collects the real names in all keys and strings that a player might see.
fn shown(value: &toml::Value, found: &mut Vec<&'static str>) {
    match value {
        toml::Value::String(text) => found.extend(names::found(text)),
        toml::Value::Array(all) => all.iter().for_each(|v| shown(v, found)),
        toml::Value::Table(table) => {
            for (key, value) in table.iter().filter(|(key, _)| !SOURCES.contains(&key.as_str())) {
                found.extend(names::in_path(key));
                shown(value, found);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_held_open_is_not_a_value() {
        for nothing in ["", " ", "...", "?", "TODO", "TODO: ask the seller", "todo - look up", "tbd.", "Unknown", "unknown, from the web", "N/A"] {
            assert!(says_nothing(nothing), "{nothing}");
        }
        for value in ["none", "MIT", "Todorov 1999", "https://example.org/unknown", "NASA", "我们"] {
            assert!(!says_nothing(value), "{value}");
        }
    }

    #[test]
    fn a_star_stops_at_a_slash_and_two_do_not() {
        for (pattern, path, is) in [
            ("a.bin", "a.bin", true),
            ("a.bin", "b/a.bin", false),
            ("*.bin", "a.bin", true),
            ("*.bin", "b/a.bin", false),
            ("**", "b/a.bin", true),
            ("b/**.bin", "b/c/d/a.bin", true),
            ("b/*/a.*", "b/c/a.bin", true),
            ("b/*/a.*", "b/c/d/a.bin", false),
            ("*", "é", true),
            ("b/**/*.bin", "b/a.bin", true),
            ("b/**/*.bin", "b/c/d/a.bin", true),
            ("**/*.bin", "a.bin", true),
            ("b**/a.bin", "ba.bin", false),
        ] {
            assert_eq!(matches(pattern, path), is, "{pattern} {path}");
        }
    }

    fn entry() -> Entry {
        let text = "id='a'\nsource='s'\nlicense='CC-BY-4.0'\nclass='attribution'\norigin='measured-data'\nuse='terrain'\nevidence='e'\nnotice='n'";
        toml::from_str(text).unwrap()
    }

    #[test]
    fn refuses_every_term_we_could_not_sell_under() {
        assert!(faults(&entry(), &[]).is_empty());
        let wrong = |change: fn(&mut Entry)| {
            let mut e = entry();
            change(&mut e);
            faults(&e, &[]).len()
        };
        assert_eq!(wrong(|e| e.notice = " ".into()), 1);
        assert_eq!(wrong(|e| e.origin.clear()), 1);
        assert_eq!(wrong(|e| e.license = "CC-BY-NC-4.0".into()), 1);
        assert_eq!(wrong(|e| e.license = "CC-BY-SA-4.0".into()), 1);
        assert_eq!(wrong(|e| e.license = "Found on a forum".into()), 1);
        assert_eq!(wrong(|e| e.class = "public-domain".into()), 1);
        assert_eq!(wrong(|e| e.territory = Some("EU".into())), 1);
        assert_eq!(wrong(|e| e.revenue_cap = Some(5.into())), 1);
        assert_eq!(wrong(|e| e.origin = "generated".into()), 2);
        assert_eq!(wrong(|e| e.made_with = Some("x".into())), 1);
    }
}
