//! TCH-02: the file of the guided steps holds the rows of docs/design/teaching/02, to the letter.

use conformance_register::report;
use conformance_stand::doc::{Page, code};
use conformance_stand::found::Found;
use conformance_stand::pack::{base, file};
use helio_content::acts::Spot;
use helio_content::bracket::Mark;
use helio_content::{Fact, Says};
use toml::{Table, Value};

const STEPS: &str = "docs/design/teaching/02-guided-steps.md";
pub const FILE: &str = "text/stand/steps.toml";

pub fn rows(table: &Table, kind: &str) -> Vec<Table> {
    let rows = table.get(kind).and_then(Value::as_array).unwrap_or_else(|| panic!("there is no [[{kind}]]"));
    rows.iter().map(|row| row.as_table().expect("a row is a table").clone()).collect()
}

pub fn read() -> Table {
    file(FILE).parse().unwrap_or_else(|e| panic!("{FILE}: {e}"))
}

fn text<'a>(row: &'a Table, key: &str) -> Option<&'a str> {
    row.get(key).map(|value| value.as_str().unwrap_or_else(|| panic!("{key} should be a text and is {value}")))
}

fn list(row: &Table, key: &str) -> Vec<String> {
    let entries = row.get(key).map(|value| value.as_array().unwrap_or_else(|| panic!("{key} should be a list and is {value}")));
    entries.into_iter().flat_map(|all| all.iter().map(|one| one.as_str().unwrap_or_else(|| panic!("{key} holds {one}")).to_owned())).collect()
}

/// Rows against those that are printed, in their order. Those behind them are left to the caller.
fn printed(found: &mut Found, kind: &str, key: &str, are: &[Table], should: &[Table]) {
    found.holds(!should.is_empty(), || format!("the document prints no {kind}"));
    for (index, row) in should.iter().enumerate() {
        let id = text(row, key).expect("a printed row has a name");
        let Some(is) = are.get(index) else {
            found.note(format!("{kind} {id} is missing"));
            continue;
        };
        for name in row.keys().chain(is.keys().filter(|name| !row.contains_key(*name))) {
            found.same(&format!("{kind} {}, {id}: {name}", index + 1), &is.get(name), &row.get(name));
        }
    }
}

#[test]
fn the_file_holds_the_printed_rows() {
    let page = Page::read(STEPS);
    let steps = rows(&page.section("## 2.4 ").toml("step"), "step");
    let terms = rows(&page.section("## 2.6 ").toml("term"), "term");
    let file = read();
    let (are, words) = (rows(&file, "step"), rows(&file, "term"));
    let mut found = Found::about(FILE);
    printed(&mut found, "step", "id", &are, &steps);
    printed(&mut found, "term", "name", &words, &terms);
    found.same("the number of steps", &are.len(), &steps.len());
    // Behind the printed terms may stand others that only Ask shows.
    let mut names: Vec<&str> = terms.iter().filter_map(|term| text(term, "name")).collect();
    for term in words.iter().skip(terms.len()) {
        let name = text(term, "name").unwrap_or("");
        found.holds(!name.is_empty() && !names.contains(&name), || format!("a term has no name, or it is there twice: \"{name}\""));
        found.holds(term.keys().all(|key| ["name", "words"].contains(&key.as_str())), || format!("{name} is in no table and could come up by itself"));
        found.holds(text(term, "words").is_some_and(|words| !words.is_empty()), || format!("{name} has no sentence"));
        names.push(name);
    }
    report("TCH-02", "steps and terms that aren't those of 2.4 and 2.6, to the letter and in their order", found.count());
}

/// The names in braces of a sentence.
fn braces(sentence: &str) -> Vec<&str> {
    sentence.split('{').skip(1).map(|rest| rest.split('}').next().unwrap_or(rest)).collect()
}

#[test]
fn every_name_in_the_file_is_on_a_list() {
    let table = Page::read(STEPS).section("## 2.5 ").table("Name");
    let known: Vec<String> = table.rows.iter().flat_map(|row| code(&row[0])).map(|name| name.trim_matches(['{', '}']).to_owned()).collect();
    let file = read();
    let (steps, terms) = (rows(&file, "step"), rows(&file, "term"));
    let ids: Vec<&str> = steps.iter().filter_map(|step| text(step, "id")).collect();
    let mut found = Found::about(FILE);
    for row in steps.iter().chain(&terms) {
        let of = text(row, "id").or(text(row, "name")).unwrap_or("a row without a name");
        for says in list(row, "when") {
            found.holds(Says::read(&says).is_some(), || format!("{of}: there is no fact \"{says}\""));
        }
        for fact in list(row, "until") {
            found.holds(Fact::read(&fact).is_some(), || format!("{of}: there is no fact \"{fact}\""));
        }
        for mark in ["at", "at-without-strips"].iter().filter_map(|key| text(row, key)) {
            found.holds(Mark::from_id(mark).is_some(), || format!("{of}: there is nothing called {mark} for a bracket"));
        }
        if let Some(spot) = text(row, "leads") {
            found.holds(Spot::from_id(spot).is_some(), || format!("{of}: there is no place {spot}"));
        }
        for step in list(row, "with").iter().map(String::as_str).chain(text(row, "given-by")) {
            found.holds(ids.contains(&step), || format!("{of}: there is no step {step}"));
        }
        for sentence in ["words", "words-without-strips", "asked"].iter().filter_map(|key| text(row, key)) {
            for name in braces(sentence) {
                found.holds(known.iter().any(|one| one == name), || format!("{of}: nothing fills {{{name}}}"));
            }
        }
    }
    report("TCH-02", "facts, names for a bracket and names in braces that are on no list", found.count());
}

#[test]
fn the_program_reads_the_file_as_it_stands() {
    let (texts, file) = (&base().texts, read());
    let (steps, terms) = (rows(&file, "step"), rows(&file, "term"));
    let mut found = Found::about("the steps as the game has them");
    let owned = |row: &Table, key: &str| text(row, key).map(String::from);
    found.same("the number of steps", &texts.steps.len(), &steps.len());
    for (is, row) in texts.steps.iter().zip(&steps) {
        found.same("a step", &Some(is.id.clone()), &owned(row, "id"));
        found.same("its when", &is.when.iter().cloned().map(Some).collect::<Vec<_>>(), &list(row, "when").iter().map(|says| Says::read(says)).collect());
        found.same("its until", &is.until.iter().cloned().map(Some).collect::<Vec<_>>(), &list(row, "until").iter().map(|fact| Fact::read(fact)).collect());
        found.same("its at", &is.at.as_ref().map(Mark::id), &owned(row, "at"));
        found.same("its leads", &is.leads.map(|spot| spot.id().to_owned()), &owned(row, "leads"));
        found.same("its words", &Some(is.words.clone()), &owned(row, "words"));
        found.same("its at without strips", &is.at_without_strips.as_ref().map(Mark::id), &owned(row, "at-without-strips"));
        found.same("its words without strips", &is.words_without_strips, &owned(row, "words-without-strips"));
        found.same("what Ask shows on it", &is.asked, &owned(row, "asked"));
    }
    found.same("the number of terms", &texts.terms.len(), &terms.len());
    for (is, row) in texts.terms.iter().zip(&terms) {
        found.same("a term", &Some(is.name.clone()), &owned(row, "name"));
        found.same("its with", &is.with, &list(row, "with"));
        found.same("the step that gives it", &is.given_by, &owned(row, "given-by"));
        found.same("its when", &is.when.iter().cloned().map(Some).collect::<Vec<_>>(), &list(row, "when").iter().map(|says| Says::read(says)).collect());
        found.same("its words", &Some(is.words.clone()), &owned(row, "words"));
    }
    report("TCH-02", "steps and terms that the program holds otherwise than the file says", found.count());
}
