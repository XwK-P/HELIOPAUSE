//! The words that a player reads: `text/`, with the guided steps (docs/tech/10, section 5, and docs/design/teaching/02, section 2.4).

use std::collections::BTreeMap;

use helio_content::acts::Spot;
use helio_content::bracket::Mark;
use helio_content::{Fact, Says, Step, Term, Texts};

use crate::tree::{Fields, Item};

/// The file with the steps and the terms. Every other one holds sentences by their keys.
pub const STEPS: &str = "steps.toml";

/// What fills a name in braces in a sentence of the steps (section 2.5).
const FILLED: [&str; 9] = ["control", "engine", "step-in", "step-out", "pause", "opens", "test", "fired", "spare"];

/// Adds the sentences of a file. A key is the path of the tables above it with dots between.
pub fn words(file: &Fields, words: &mut BTreeMap<String, String>) {
    for item in file.all() {
        if item.is_table() {
            item.table().iter().for_each(|table| self::words(table, words));
            continue;
        }
        let Some(text) = item.text() else { continue };
        if let Err(why) = places(text) {
            item.wrong(why);
        }
        if words.insert(item.path.clone(), text.into()).is_some() {
            item.wrong_key(format!("there is a sentence `{}` already", item.path));
        }
    }
}

/// The names in braces, without the sign that may stand before one.
pub fn places(text: &str) -> Result<Vec<&str>, String> {
    if text.trim().is_empty() {
        return Err("this sentence is empty".into());
    }
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        let end = rest[at..].find('}').filter(|end| *end > 0);
        let name = end.map(|end| rest[at + 1..at + end].trim_start_matches('+'));
        let good = |name: &&str| !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'));
        let (Some(end), Some(name)) = (end, name.filter(good)) else {
            return Err("a name stands in braces, such as {measured}, and braces stand nowhere else".into());
        };
        names.push(name);
        rest = &rest[at + end + 1..];
    }
    Ok(names)
}

pub fn steps(file: &Fields, texts: &mut Texts) {
    for item in file.get("step").and_then(Item::list).unwrap_or_default() {
        texts.steps.extend(step(&item, &texts.steps));
    }
    for item in file.get("term").and_then(Item::list).unwrap_or_default() {
        texts.terms.extend(term(&item, &texts.terms, &texts.steps));
    }
}

fn step(item: &Item, before: &[Step]) -> Option<Step> {
    let table = item.table()?;
    let id = table.must("id")?;
    if before.iter().any(|step| Some(step.id.as_str()) == id.text()) {
        id.wrong("there is a step with this id already");
    }
    let step = Step {
        id: id.text()?.into(),
        when: all(table.must("when")?, Says::read)?,
        until: all(table.must("until")?, Fact::read)?,
        at: known(table.get("at"), "a bracket can't stand there", Mark::from_id),
        leads: known(table.get("leads"), "there is no such place", Spot::from_id),
        words: sentence(table.must("words")?)?,
        at_without_strips: known(table.get("at-without-strips"), "a bracket can't stand there", Mark::from_id),
        words_without_strips: table.get("words-without-strips").and_then(sentence),
        asked: table.get("asked").and_then(sentence),
    };
    if step.at.is_some() && step.leads.is_some() {
        item.wrong("a step has `at` or `leads`, because its bracket stands in one place");
    }
    table.unknown();
    Some(step)
}

fn term(item: &Item, before: &[Term], steps: &[Step]) -> Option<Term> {
    let table = item.table()?;
    let name = table.must("name")?;
    if before.iter().any(|term| Some(term.name.as_str()) == name.text()) {
        name.wrong("there is a term with this name already");
    }
    let is_step = |item: &Item| {
        let id = item.text()?;
        if steps.iter().all(|step| step.id != id) {
            item.wrong(format!("there is no step `{id}`"));
        }
        Some(id.to_owned())
    };
    let term = Term {
        name: name.text()?.into(),
        with: table.get("with").and_then(Item::list).unwrap_or_default().iter().filter_map(is_step).collect(),
        given_by: table.get("given-by").and_then(is_step),
        when: table.get("when").map_or(Some(Vec::new()), |when| all(when, Says::read))?,
        words: sentence(table.must("words")?)?,
    };
    table.unknown();
    Some(term)
}

/// A list of facts.
fn all<T>(item: &Item, read: impl Fn(&str) -> Option<T>) -> Option<Vec<T>> {
    let one = |item: &Item| {
        let fact = read(item.text()?);
        if fact.is_none() {
            item.wrong("no fact is written like this (docs/design/teaching/02, section 2.3)");
        }
        fact
    };
    item.list()?.iter().map(one).collect::<Vec<_>>().into_iter().collect()
}

fn known<T>(item: Option<&Item>, why: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
    let item = item?;
    let known = read(item.text()?);
    if known.is_none() {
        item.wrong(why);
    }
    known
}

fn sentence(item: &Item) -> Option<String> {
    let text = item.text()?;
    for name in item.or_wrong(places(text))? {
        if !FILLED.contains(&name) {
            item.wrong(format!("nothing fills {{{name}}} in a step. There are {}", FILLED.join(", ")));
        }
    }
    Some(text.into())
}
