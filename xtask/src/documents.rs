//! The check ids that the documents define: every table row that starts with one, under a header that says so.

use std::collections::{BTreeMap, BTreeSet};

use crate::{files, ids, numbers};

const FOLDER: &str = "docs";
/// Headers of a first column that holds check ids.
const FIRST: [&str; 6] = ["id", "case", "check", "check id", "test", "target"];
/// Columns that say how it went and not what is wanted. They change with every run of a design script.
const OUTCOMES: [&str; 4] = ["computed", "result", "status", "error"];
/// Columns that say where a number comes from or where it is measured. Page numbers in them limit nothing.
const NOTES: [&str; 8] = ["source", "sources", "source of the pass value", "venue", "where it runs", "runs on", "evidence for", "tuned"];
/// A table of checks in docs/simulation with all of these has the full form: each row becomes one of the register.
const FULL: [&str; 8] = ["quantity", "expected", "tolerance", "unit", "source", "venue", "evidence for", "tuned"];
const LIMITS: [&str; 3] = ["tolerance", "allowed", "limit"];

/// What the documents say about one id.
#[derive(Debug, Default, PartialEq)]
pub struct Defined {
    /// The document that names it first.
    pub place: String,
    /// The cells that say what is wanted, row by row.
    pub words: String,
    /// The same without notes: only numbers in here can limit something.
    pub promised: String,
    /// Its tolerance as written, if the table has a column for it.
    pub limit: String,
    /// What else is promised, without that column.
    pub rest: String,
    /// Every cell, also those that say how it went.
    pub all: String,
    /// How many rows of tables are about it.
    pub rows: usize,
}

/// One row of a table, by column name.
pub struct TableRow {
    pub place: String,
    pub ids: Vec<String>,
    pub cells: Vec<(String, String)>,
}

impl TableRow {
    pub fn cell(&self, name: &str) -> Option<&str> {
        self.cells.iter().find(|(header, _)| header == name).map(|(_, cell)| cell.as_str())
    }

    pub fn is_full(&self) -> bool {
        self.place.starts_with("docs/simulation/") && FULL.iter().all(|c| self.cell(c).is_some())
    }
}

#[derive(Default)]
pub struct Documents {
    pub rows: Vec<TableRow>,
    problems: Vec<String>,
    /// Ids that start a row under a header that doesn't say so, with the place.
    strays: Vec<(String, String)>,
}

pub fn read() -> Result<Documents, String> {
    let mut all = Documents::default();
    for path in files::below(FOLDER).map_err(|e| format!("{FOLDER}: {e}"))? {
        if files::extension(&path) == "md" {
            all.add(&path, &files::read(&path)?);
        }
    }
    Ok(all)
}

/// The documents as they were at a commit.
pub fn at(commit: &str) -> Result<Documents, String> {
    let listing = files::git(&["ls-tree", "-r", "-z", "--name-only", commit, "--", FOLDER])?;
    let paths: Vec<&str> = listing.split('\0').filter(|p| files::extension(p) == "md").collect();
    let mut all = Documents::default();
    for (path, text) in paths.iter().zip(files::at(commit, &paths)?) {
        all.add(path, &text.unwrap_or_default());
    }
    Ok(all)
}

impl Documents {
    pub fn add(&mut self, path: &str, text: &str) {
        let mut header: Option<Vec<String>> = None;
        let mut defines = false;
        let mut last = Vec::new();
        let mut above = "";
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if !line.starts_with('|') {
                header = None;
            } else if is_rule(line) {
                let names: Vec<String> = cells(above).iter().map(|c| plain(c).to_lowercase()).collect();
                defines = FIRST.contains(&names[0].as_str());
                header = Some(names);
                last.clear();
            } else if let Some(names) = &header {
                let row = cells(line);
                let first = plain(&row[0]);
                if !defines {
                    self.strays.extend(ids::leading(&first).filter(|id| ids::ours(id)).map(|id| (format!("{path}: line {}", number + 1), id.to_owned())));
                    continue;
                }
                match ids::listed(&first) {
                    Some(Ok(ids)) => last = ids,
                    Some(Err(cell)) => {
                        self.problems.push(format!("{path}: line {}: these ids can't be read, write each in full: {cell}", number + 1));
                        last.clear();
                    }
                    // An empty first cell goes on with the check above it.
                    None if !first.is_empty() => last.clear(),
                    None => {}
                }
                if !last.is_empty() {
                    let cells = names.iter().cloned().zip(row).collect();
                    self.rows.push(TableRow { place: path.to_owned(), ids: last.clone(), cells });
                }
            }
            above = line;
        }
    }

    /// Ids that can't be read, that would be lost because of a table's form, or that two documents define.
    pub fn problems(&self) -> Vec<String> {
        let defined = self.defined();
        let lost = self.strays.iter().filter(|(_, id)| !defined.keys().any(|known| ids::means(id, known)));
        let lost = lost.map(|(place, id)| {
            format!("{place}: no table defines {id}. One that does has a first column named {}", FIRST.map(|f| format!("\"{f}\"")).join(", "))
        });
        let mut homes: BTreeMap<&str, &str> = BTreeMap::new();
        let mut twice = BTreeSet::new();
        for row in &self.rows {
            for id in &row.ids {
                let home = homes.entry(id).or_insert(&row.place);
                if *home != row.place {
                    twice.insert(format!("{}: {id} is defined in {home} already. Keep the table in one of them", row.place));
                }
            }
        }
        self.problems.iter().cloned().chain(lost).chain(twice).collect()
    }

    pub fn defined(&self) -> BTreeMap<String, Defined> {
        let mut found: BTreeMap<String, Defined> = BTreeMap::new();
        for row in &self.rows {
            let outcome = |name: &str| OUTCOMES.iter().any(|o| name.contains(o)) && !is_limit(name) && !name.contains("expected");
            let pick = |keep: &dyn Fn(&str) -> bool, between: &str| {
                let kept = row.cells.iter().skip(1).filter(|(name, _)| keep(name)).map(|(name, cell)| only_limit(name, cell));
                kept.collect::<Vec<_>>().join(between)
            };
            let mut limit = pick(&|name| is_limit(name), " ");
            // `1` in a table with a column of units is the `1 m` of a table without one.
            if let (Some((_, "")), Some(unit)) = (numbers::leading(&limit), row.cell("unit").filter(|u| !u.is_empty())) {
                limit = format!("{limit} {unit}");
            }
            for id in &row.ids {
                let entry = found.entry(id.clone()).or_default();
                if entry.place.is_empty() {
                    entry.place.clone_from(&row.place);
                }
                join(&mut entry.words, &pick(&|name| !outcome(name), " | "));
                join(&mut entry.promised, &pick(&|name| !outcome(name) && !NOTES.contains(&name), " | "));
                join(&mut entry.rest, &pick(&|name| !outcome(name) && !is_limit(name) && !NOTES.contains(&name), " | "));
                join(&mut entry.all, &row.cells.iter().skip(1).map(|(_, cell)| cell.as_str()).collect::<Vec<_>>().join(" | "));
                entry.rows += 1;
                if !limit.is_empty() && !entry.limit.split("; ").any(|l| l == limit) {
                    join(&mut entry.limit, &limit);
                }
            }
        }
        found
    }
}

fn is_limit(column: &str) -> bool {
    LIMITS.iter().any(|l| column.contains(l))
}

/// In a column such as `Error (limit)` only what stands in the last brackets is a promise.
fn only_limit<'a>(column: &str, cell: &'a str) -> &'a str {
    if !(is_limit(column) && column.contains("error")) {
        return cell;
    }
    cell.rfind('(').map_or(cell, |open| cell[open..].trim_matches(['(', ')']))
}

fn join(text: &mut String, more: &str) {
    if !text.is_empty() {
        text.push_str("; ");
    }
    text.push_str(more);
}

/// The line of hyphens under a table's header.
fn is_rule(line: &str) -> bool {
    line.contains('-') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// The cells of a table row, with spaces evened out. `\|` doesn't end a cell.
pub fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').filter(|i| !i.ends_with('\\')).unwrap_or(inner);
    let hidden = inner.replace("\\|", "\u{0}");
    hidden.split('|').map(|c| c.split_whitespace().collect::<Vec<_>>().join(" ").replace('\u{0}', "|")).collect()
}

/// A cell without its Markdown: `**ID**`, `<a id="x"></a>TST-01` and `[TST-01](#x)` say what a reader sees.
pub fn plain(cell: &str) -> String {
    let mut out = String::new();
    let mut rest = cell;
    while let Some(c) = rest.chars().next() {
        let skip = match c {
            '*' | '`' | '[' => 1,
            '<' if rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') => rest.find('>').map_or(1, |end| end + 1),
            ']' if rest[1..].starts_with('(') => rest.find(')').map_or(1, |end| end + 1),
            ']' => 1,
            _ => {
                out.push(c);
                c.len_utf8()
            }
        };
        rest = &rest[skip..];
    }
    out.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "
| Case | Quantity | Computed | Error (limit) |
|---|---|---|---|
| ABC-V1a, b | Speed | 3 | +1% (5%) |
| | Height \\| depth | 4 | (10%) |
| Other | Not a check | | |
| | Nor this | | |

| Mission | What |
|---|---|
| STS-1 | Not a check either |
";

    #[test]
    fn keeps_what_is_promised_and_leaves_out_how_it_went() {
        let mut documents = Documents::default();
        documents.add("docs/a.md", TEXT);
        documents.add("docs/b.md", "| Id | Check |\n|---|---|\n| ABC-V1a | Again |\n| ABC-V2 to V4 | Lost |");
        let found = documents.defined();
        assert_eq!(found.keys().collect::<Vec<_>>(), ["ABC-V1a", "ABC-V1b"]);
        let b = &found["ABC-V1b"];
        assert_eq!((b.place.as_str(), b.words.as_str(), b.limit.as_str()), ("docs/a.md", "Speed | 5%; Height | depth | 10%", "5%; 10%"));
        assert_eq!(found["ABC-V1a"].words, "Speed | 5%; Height | depth | 10%; Again");
        let mut full = Documents::default();
        full.add("docs/c.md", "| ID | Tolerance | Unit |\n|---|---|---|\n| ABC-V1 | 1 | m |\n| ABC-V2 | 1% | m |\n| ABC-V3 | 1 | |");
        assert_eq!(full.defined().values().map(|d| d.limit.as_str()).collect::<Vec<_>>(), ["1 m", "1%", "1"]);
        assert!(matches!(&documents.problems()[..], [unread, twice] if unread.contains("V4") && twice.starts_with("docs/b.md: ABC-V1a")));
    }

    #[test]
    fn an_id_is_found_or_missed_aloud() {
        let mut documents = Documents::default();
        documents.add("docs/a.md", "| **ID** | Check |\n|---|---|\n| <a id=\"x\"></a>ABC-01 | One |\n| [ABC-02](#y) | Two |");
        documents.add("docs/b.md", "| Rule | Check |\n|---|---|\n| ABC-01 | Known |\n| XYZ-01 | Lost |\n| Plain | |");
        assert_eq!(documents.defined().keys().collect::<Vec<_>>(), ["ABC-01", "ABC-02"]);
        assert!(matches!(&documents.problems()[..], [one] if one.starts_with("docs/b.md: line 4: no table defines XYZ-01")));
    }
}
