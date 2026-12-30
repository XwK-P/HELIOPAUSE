//! Reads the tables of numbers beside these tests, and the one of the first firing in the documents.

use std::path::Path;

/// Lines of numbers and names under one line that names the columns. Lines that begin with # are notes.
pub struct Table {
    columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn read(text: &str) -> Table {
        let mut lines = text.lines().filter(|line| !line.starts_with('#')).map(|line| line.split(',').map(String::from).collect());
        let columns = lines.next().expect("a table names its columns");
        Table { columns, rows: lines.collect() }
    }

    /// `docs/simulation/reference/first-static-firing.csv`, read when the test runs, so a corrected number needs no new test.
    pub fn of_the_first_firing() -> Table {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/simulation/reference/first-static-firing.csv");
        Table::read(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
    }

    pub fn has(&self, column: &str) -> bool {
        self.columns.iter().any(|name| name == column)
    }

    pub fn text<'a>(&self, row: &'a [String], column: &str) -> &'a str {
        let place = self.columns.iter().position(|name| name == column);
        &row[place.unwrap_or_else(|| panic!("no column {column}"))]
    }

    pub fn number(&self, row: &[String], column: &str) -> f64 {
        let text = self.text(row, column);
        text.parse().unwrap_or_else(|_| panic!("{text} in {column} is no number"))
    }
}
