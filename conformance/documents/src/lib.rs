//! Reads the tables of our documents, so that a test compares the program with what is printed today and not with a copy.

use std::path::Path;

/// The top folder of our repository.
pub fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("this crate is two folders deep")
}

/// The text of a section of a document, from below its heading to the next one, such as section `3.4`.
///
/// # Panics
/// If the document has no such section, because then nothing can be compared with it.
pub fn section(document: &str, number: &str) -> String {
    let text = std::fs::read_to_string(repository().join(document)).unwrap_or_else(|e| panic!("{document}: {e}"));
    let (_, from) = text.split_once(&format!("\n## {number} ")).unwrap_or_else(|| panic!("{document} has no section {number}"));
    from.split("\n## ").next().expect("a split has a first part").into()
}

/// A table with the words of its cells as they are written, but for the space around them.
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// The places of the columns of this name. A wide table may have several beside each other.
    pub fn columns(&self, name: &str) -> Vec<usize> {
        (0..).zip(&self.head).filter(|(_, head)| *head == name).map(|(place, _)| place).collect()
    }
}

/// All tables of a text whose heading has a column of this name.
///
/// # Panics
/// If there is none, or if one has a row with another number of cells than its heading, because a row that is read wrongly is a name
/// that nobody compares.
pub fn tables(text: &str, column: &str) -> Vec<Table> {
    let mut tables = Vec::new();
    for lines in text.lines().collect::<Vec<_>>().split(|line| !line.starts_with('|')).filter(|lines| !lines.is_empty()) {
        let mut rows = lines.iter().map(|line| cells(line));
        let head = rows.next().expect("it isn't empty");
        // The second line only draws the table.
        let table = Table { rows: rows.skip(1).collect(), head };
        if let Some(row) = table.rows.iter().find(|row| row.len() != table.head.len()) {
            panic!("a row has another number of cells than its table: {row:?}");
        }
        tables.push(table);
    }
    tables.retain(|table| !table.columns(column).is_empty());
    if tables.is_empty() {
        panic!("there is no table with a column {column}");
    }
    tables
}

fn cells(line: &str) -> Vec<String> {
    line.trim().trim_start_matches('|').trim_end_matches('|').split('|').map(|cell| cell.trim().into()).collect()
}

/// The words between backticks, such as `runs-at`.
pub fn code(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}
