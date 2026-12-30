//! REC-01: the program calls things as the Record's documents do (docs/design/record). A name or a number in a log can never change
//! once somebody has a campaign.

use std::collections::BTreeSet;

use conformance_documents::{code, section, tables};
use conformance_register::report;
use helio_record::{CallQuantity, Condition, Kind, LinkKind, Mechanism, Quantity, Severity, What};

const CALLS: &str = "docs/design/record/02-the-call.md";
const LOG: &str = "docs/design/record/03-the-log.md";
const HERITAGE: &str = "docs/design/record/06-heritage.md";

/// The lists that the check names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum List {
    Call,
    /// The words of type 45.
    Seen,
    Severity,
    Type,
    /// All words of the other types.
    Word,
    Link,
    Failure,
    Quantity,
    Condition,
}

/// A number and an id. That of a word is its type and its place in it, as in `1, 2` and `engine-started/did-not-light`. A severity has
/// no id of its own. The table says which events have it, and so does this.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Name {
    list: List,
    number: (u16, u16),
    id: String,
}

impl Name {
    fn new(list: List, number: impl Into<u16>, id: impl Into<String>) -> Name {
        Name { list, number: (0, number.into()), id: id.into() }
    }

    fn word(kind: (u16, &str), word: u16, id: &str) -> Name {
        if kind.0 == u16::from(Kind::Observation.number()) {
            return Name::new(List::Seen, word, id);
        }
        Name { list: List::Word, number: (kind.0, word), id: format!("{}/{id}", kind.1) }
    }

    /// REC-01 counts the names that the Stand freezes. What came later stands in the same tables behind them, and REC-31 names it
    /// (docs/design/record/12-checks-second-half.md). Type 46 came with the document on the Crew.
    fn is_of_the_first_half(&self) -> bool {
        let last = match (self.list, self.number.0) {
            (List::Call, _) => 3,
            (List::Condition, _) => 21,
            (List::Type, _) => 45,
            (List::Word, 40) => 5,
            (List::Word, 44) => 7,
            (List::Word, 46) => 0,
            _ => u16::MAX,
        };
        // not a limit: which of the names this check is about
        self.number.1 <= last
    }
}

type Names = BTreeSet<Name>;

#[test]
fn the_program_has_the_names_of_the_record() {
    let (printed, program) = (printed(), program());
    let agrees = |name: &Name| program.contains(name) && leads_to(name);
    let half: Vec<&Name> = printed.iter().filter(|name| name.is_of_the_first_half()).collect();
    let wrong: Vec<&&Name> = half.iter().filter(|name| !agrees(name)).collect();
    let unknown: Vec<&Name> = program.iter().filter(|name| !printed.contains(name)).collect();
    wrong.iter().for_each(|name| println!("printed, and not so in the program: {name:?}"));
    unknown.iter().for_each(|name| println!("in the program, and not so in any table: {name:?}"));
    let count = |list| half.iter().filter(|name| name.list == list && agrees(name)).count() as f64;
    let is_whole = |kind: &Name| half.iter().filter(|name| name.list == List::Word && name.number.0 == kind.number.1).all(|name| agrees(name));
    report("REC-01", "names of the first half that are missing in the program or have another id or number", wrong.len() as f64);
    report("REC-01", "names in the program that aren't in a table", unknown.len() as f64);
    report("REC-01", "quantities of a Call that agree", count(List::Call));
    report("REC-01", "kinds of observation that agree", count(List::Seen));
    report("REC-01", "severities that agree, each with its events", count(List::Severity));
    let types = half.iter().filter(|name| name.list == List::Type && agrees(name) && is_whole(name)).count();
    report("REC-01", "types that agree, each with its words", types as f64);
    report("REC-01", "kinds of link that agree", count(List::Link));
    report("REC-01", "failures that agree", count(List::Failure));
    report("REC-01", "quantities that agree", count(List::Quantity));
    report("REC-01", "conditions that agree", count(List::Condition));
}

/// Whoever asks the program for an id gets the number that is printed.
fn leads_to(name: &Name) -> bool {
    let number = match name.list {
        List::Call => CallQuantity::from_id(&name.id).map(|found| found as u16),
        List::Failure => Mechanism::from_id(&name.id).map(|found| found.number().into()),
        List::Quantity => Quantity::from_id(&name.id).map(Quantity::number),
        List::Condition => Condition::from_id(&name.id).map(|found| found.number().into()),
        // The program has no such question for the others.
        List::Seen | List::Severity | List::Type | List::Word | List::Link => return true,
    };
    number == Some(name.number.1)
}

/// Everything that the program has a name for, found by its lists and by every number there could be.
fn program() -> Names {
    let numbers = || 0..=u8::MAX;
    let mut names = Names::new();
    names.extend(
        CallQuantity::ALL.iter().copied().chain(numbers().filter_map(CallQuantity::from_number)).map(|one| Name::new(List::Call, one as u16, one.id())),
    );
    names.extend(Severity::ALL.iter().map(|one| Name::new(List::Severity, *one as u16, events(*one))));
    let kinds = || Kind::ALL.iter().copied().chain(numbers().filter_map(Kind::from_number));
    names.extend(kinds().map(|one| Name::new(List::Type, one.number(), one.id())));
    let words = kinds().flat_map(|kind| numbers().filter_map(move |word| What::from_numbers(kind.number(), word)));
    names.extend(What::ALL.iter().copied().chain(words).map(|one| Name::word((one.kind().number().into(), one.kind().id()), one.word().into(), one.word_id())));
    names.extend(LinkKind::ALL.iter().map(|one| Name::new(List::Link, *one as u16, one.id())));
    names.extend(Mechanism::all().chain(numbers().filter_map(Mechanism::from_number)).map(|one| Name::new(List::Failure, one.number(), one.id())));
    names.extend(
        Condition::ALL.iter().copied().chain(numbers().filter_map(Condition::from_number)).map(|one| Name::new(List::Condition, one.number(), one.id())),
    );
    names.extend(Quantity::ALL.iter().copied().chain((0..=u16::MAX).filter_map(Quantity::from_number)).map(quantity));
    names
}

/// Numbers from 301 on are conditions and those from 10,001 on failures (3.9), so they have to agree with the tables of these.
fn quantity(one: Quantity) -> Name {
    let of = |list, first| Name::new(list, one.number().wrapping_sub(first), one.id());
    match (one.condition(), one.mechanism()) {
        (Some(_), _) => of(List::Condition, 300),
        (_, Some(_)) => of(List::Failure, 10_000),
        _ => of(List::Quantity, 0),
    }
}

/// The events that have a severity, in one line. Severity 0 has all that the table doesn't name.
fn events(severity: Severity) -> String {
    let all = What::ALL.iter().filter(|what| severity != Severity::ForTheRecord && what.severity() == severity);
    line(all.map(|what| format!("{}/{}", what.kind().id(), what.word_id())).collect())
}

fn line(mut names: Vec<String>) -> String {
    names.sort();
    names.join(" ")
}

/// Everything that the tables have a name for.
fn printed() -> Names {
    let mut names = Names::new();
    names.extend(pairs(CALLS, "2.1", List::Call));
    names.extend(pairs(LOG, "3.8", List::Failure));
    names.extend(pairs(LOG, "3.9", List::Quantity));
    names.extend(pairs(HERITAGE, "6.6", List::Condition));
    let types = types();
    names.extend(severities(&types));
    names.extend(types);
    names.extend(links());
    names
}

/// The columns `No.` and `Id`, which a wide table has several times.
fn pairs(document: &str, number: &str, list: List) -> Vec<Name> {
    let mut names = Vec::new();
    for table in tables(&section(document, number), "No.") {
        for (no, id) in table.columns("No.").into_iter().zip(table.columns("Id")) {
            // The last column of a wide table may be shorter.
            let rows = table.rows.iter().filter(|row| !(row[no].is_empty() && row[id].is_empty()));
            names.extend(rows.map(|row| Name::new(list, whole(&row[no]), only(&row[id]))));
        }
    }
    names
}

/// Such as 12, or F01 for a failure.
fn whole(cell: &str) -> u16 {
    cell.trim_start_matches('F').parse().unwrap_or_else(|_| panic!("{cell:?} is no number"))
}

fn only(cell: &str) -> &str {
    match code(cell)[..] {
        [id] => id,
        _ => panic!("{cell:?} doesn't name one id"),
    }
}

/// The types of 3.4 and their words, `1 lit, 2 did-not-light`. Those of an observation are in 3.2.
fn types() -> Vec<Name> {
    let mut names = Vec::new();
    for table in tables(&section(LOG, "3.4"), "`words`") {
        let [no, id, words] = ["No.", "Id", "`words`"].map(|name| table.columns(name)[0]);
        for row in &table.rows {
            let kind = (whole(&row[no]), only(&row[id]));
            names.push(Name::new(List::Type, kind.0, kind.1));
            if row[words] != "those of 3.2" {
                names.extend(row[words].split(", ").map(numbered).map(|(n, id)| Name::word(kind, n, id)));
            }
        }
    }
    for table in tables(&section(LOG, "3.2"), "Word") {
        let words = table.rows.iter().map(|row| numbered(&row[0]));
        names.extend(words.map(|(n, id)| Name::new(List::Seen, n, id.trim_matches('`'))));
    }
    names
}

/// Such as `2 did-not-light`.
fn numbered(word: &str) -> (u16, &str) {
    let (number, id) = word.split_once(' ').unwrap_or_else(|| panic!("{word:?} is no word"));
    (whole(number), id)
}

/// The table of 3.3. It names single words, or a type for all its words but those that end a state (3.6). A word with a condition, as in
/// "when the plan didn't say so", has that severity only then, and otherwise 0.
fn severities(types: &[Name]) -> Vec<Name> {
    let words_of = |id: &str| -> Vec<String> {
        let words = types.iter().filter(|name| name.list == List::Word).map(|name| name.id.clone());
        words.filter(|word| word == id || word.starts_with(&format!("{id}/")) && !word.ends_with("/works-again")).collect()
    };
    let table = tables(&section(LOG, "3.3"), "Severity").swap_remove(0);
    let events = |cell: &str| line(cell.split(", ").filter(|item| item.ends_with('`')).flat_map(code).flat_map(words_of).collect());
    let named = table.rows.iter().map(|row| (whole(&row[0]), &row[2]));
    named.map(|(number, cell)| Name::new(List::Severity, number, if number == 0 { String::new() } else { events(cell) })).collect()
}

/// "The kinds are `caused` 1, `enabled` 2, …: from the row …"
fn links() -> Vec<Name> {
    let text = section(LOG, "3.5");
    let kinds = text.split_once("The kinds are ").and_then(|(_, after)| after.split_once(':')).expect("3.5 names the kinds of links").0;
    let parts: Vec<&str> = kinds.split('`').skip(1).collect();
    parts
        .chunks(2)
        .map(|pair| Name::new(List::Link, whole(pair[1].trim_matches([' ', ',']).split([',', ' ']).next().expect("a split has a first part")), pair[0]))
        .collect()
}
