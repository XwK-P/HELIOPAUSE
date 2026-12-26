//! `ids.toml`: every id the documents define, with a fingerprint of its words.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

use serde::Deserialize;

use super::{FOLDER, HINT};
use crate::documents::Defined;
use crate::{files, fingerprint};

pub const FILE: &str = "conformance/register/ids.toml";
const HEAD: &str = "\
# Every check id the documents define. Written by `cargo xtask register --write`. Do not edit.
# in = the document that defines it. limit = its tolerance as written there. words = a fingerprint of all its words.

";

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(rename = "in")]
    pub place: String,
    #[serde(default)]
    pub limit: String,
    pub words: String,
}

pub type Index = BTreeMap<String, Entry>;

pub fn read() -> Result<Index, String> {
    if Path::new(FILE).exists() { parse(&files::read(FILE)?) } else { Ok(Index::new()) }
}

pub fn parse(text: &str) -> Result<Index, String> {
    toml::from_str(text).map_err(|e| format!("{FILE}: {e}"))
}

fn entry(d: &Defined) -> Entry {
    Entry { place: d.place.clone(), limit: d.limit.clone(), words: fingerprint(d.words.as_bytes())[..8].to_owned() }
}

pub fn text(defined: &BTreeMap<String, Defined>) -> String {
    let mut out = String::from(HEAD);
    for (id, d) in defined {
        let e = entry(d);
        let quoted = |s: &str| toml::Value::from(s).to_string();
        let limit = if e.limit.is_empty() { String::new() } else { format!("limit = {}, ", quoted(&e.limit)) };
        let _ = writeln!(out, "{id} = {{ in = {}, {limit}words = {} }}", quoted(&e.place), quoted(&e.words));
    }
    out
}

/// Where the documents and the list say different things.
pub fn compare(defined: &BTreeMap<String, Defined>, index: &Index) -> Vec<String> {
    let mut found = Vec::new();
    let mut missing: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, d) in defined {
        let new = entry(d);
        match index.get(id) {
            None => missing.entry(&d.place).or_default().push(id),
            Some(old) if *old == new => {}
            Some(old) => {
                let what = if old.limit == new.limit {
                    format!("the words of {id} changed")
                } else {
                    format!("the limit of {id} is \"{}\" here and \"{}\" in the register", new.limit, old.limit)
                };
                found.push(format!("{}: {what}. Check that its rows in {FOLDER} still say the same. {HINT}", d.place));
            }
        }
    }
    found.extend(missing.iter().map(|(place, ids)| format!("{place}: not in the register: {}. {HINT}", ids.join(", "))));
    let gone = index.keys().filter(|id| !defined.contains_key(*id));
    found.extend(gone.map(|id| format!("{FILE}: no document defines {id} any more. {HINT}")));
    found
}
