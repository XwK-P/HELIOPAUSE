//! Reads the tables of oracles/ground.

use crate::program::repository;

/// The rows of a table after its notes and the line that names the columns, which must be these.
pub fn rows(name: &str, columns: &str) -> Vec<Vec<String>> {
    let path = repository().join("oracles/ground").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|line| !line.starts_with('#'));
    if lines.next() != Some(columns) {
        panic!("{name} doesn't have the columns {columns}");
    }
    let rows: Vec<Vec<String>> = lines.map(|line| line.split(',').map(String::from).collect()).collect();
    if rows.is_empty() {
        panic!("{name} is empty");
    }
    rows
}

/// A cell as a number of any kind.
pub fn cell<T: std::str::FromStr>(row: &[String], column: usize) -> T {
    row[column].parse().unwrap_or_else(|_| panic!("{} is not the number a table should hold", row[column]))
}

/// Three cells in a row as a vector.
pub fn vector(row: &[String], first: usize) -> crate::vector::Vector {
    [cell(row, first), cell(row, first + 1), cell(row, first + 2)]
}
