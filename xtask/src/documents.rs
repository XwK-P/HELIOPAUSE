//! The check ids that the documents define: every table row that starts with one, under a header that says so.

use std::collections::BTreeMap;

use crate::{files, ids};

/// Headers of a first column that holds check ids.
const FIRST: [&str; 4] = ["id", "case", "check", "target"];
/// Columns that say how it went and not what is wanted. They change with every run of a design script.
const OUTCOMES: [&str; 4] = ["computed", "result", "status", "error"];
const LIMITS: [&str; 3] = ["tolerance", "allowed", "limit"];

/// What the documents say about one id.
#[derive(Debug, Default, PartialEq)]
pub struct Defined {
    /// The document that names it first.
    pub place: String,
    /// The cells that say what is wanted, row by row.
    pub words: String,
    /// Its tolerance as written, if the table has a column for it.
    pub limit: String,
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
}

#[derive(Default)]
pub struct Documents {
    pub rows: Vec<TableRow>,
    pub problems: Vec<String>,
}

pub fn read() -> Result<Documents, String> {
    let mut all = Documents::default();
    for path in files::below("docs").map_err(|e| format!("docs: {e}"))? {
        if files::extension(&path) == "md" {
            all.add(&path, &files::read(&path)?);
        }
    }
    Ok(all)
}

impl Documents {
    pub fn add(&mut self, path: &str, text: &str) {
        let mut header: Option<Vec<String>> = None;
        let mut last = Vec::new();
        let mut above = "";
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if !line.starts_with('|') {
                header = None;
            } else if is_rule(line) {
                header = Some(cells(above).iter().map(|c| c.to_lowercase()).collect())
                    .filter(|h: &Vec<String>| h.first().is_some_and(|f| FIRST.contains(&f.as_str())));
                last.clear();
            } else if let Some(names) = &header {
                let row = cells(line);
                match ids::listed(&row[0]) {
                    Some(Ok(ids)) => last = ids,
                    Some(Err(cell)) => {
                        self.problems.push(format!("{path}: line {}: these ids can't be read, write each in full: {cell}", number + 1));
                        last.clear();
                    }
                    // An empty first cell goes on with the check above it.
                    None if !row[0].is_empty() => last.clear(),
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

    pub fn defined(&self) -> BTreeMap<String, Defined> {
        let mut found: BTreeMap<String, Defined> = BTreeMap::new();
        for row in &self.rows {
            let outcome = |name: &str| OUTCOMES.iter().any(|o| name.contains(o)) && !is_limit(name);
            let wanted: Vec<&str> = row.cells.iter().skip(1).filter(|(name, _)| !outcome(name)).map(|(name, cell)| only_limit(name, cell)).collect();
            let limit = row.cells.iter().skip(1).filter(|(name, _)| is_limit(name)).map(|(name, cell)| only_limit(name, cell)).collect::<Vec<_>>().join(" ");
            for id in &row.ids {
                let entry = found.entry(id.clone()).or_default();
                if entry.place.is_empty() {
                    entry.place.clone_from(&row.place);
                }
                join(&mut entry.words, &wanted.join(" | "));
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
        assert_eq!(documents.problems.len(), 1);
    }
}
