//! Writes a TOML file anew with a change, and its tables and keys in an order that the test chooses.

use std::fmt::Write;

use toml::{Table, Value};

/// The table as a file, with the names in each table from Z to A. A reader that puts them from A to Z on its way shows by that.
pub fn from_z(table: &Table) -> String {
    let mut text = String::new();
    below(&mut text, &mut Vec::new(), table);
    text
}

fn below(text: &mut String, path: &mut Vec<String>, table: &Table) {
    let mut names: Vec<&String> = table.keys().collect();
    names.sort();
    names.reverse();
    let is_table = |name: &&&String| table[**name].is_table();
    for name in names.iter().filter(|name| !is_table(name)) {
        writeln!(text, "{name:?} = {}", table[*name]).expect("a text takes what is written");
    }
    for name in names.iter().filter(is_table) {
        path.push(format!("{name:?}"));
        writeln!(text, "[{}]", path.join(".")).expect("a text takes what is written");
        below(text, path, table[*name].as_table().expect("it is one of the tables"));
        path.pop();
    }
}

/// Puts a value at a place such as `channels.start.if`. The tables on the way are made if they aren't there.
pub fn put(table: &mut Table, path: &str, value: impl Into<Value>) {
    match path.split_once('.') {
        None => drop(table.insert(path.into(), value.into())),
        Some((first, rest)) => {
            let next = table.entry(first).or_insert_with(|| Value::Table(Table::new()));
            put(next.as_table_mut().unwrap_or_else(|| panic!("{first} isn't a table")), rest, value);
        }
    }
}

/// The names in a table of a file. None if the file doesn't have the table.
pub fn names(table: &Table, path: &str) -> Vec<String> {
    let mut at = Some(table);
    for name in path.split('.') {
        at = at.and_then(|table| table.get(name)).and_then(Value::as_table);
    }
    at.into_iter().flat_map(|table| table.keys().cloned()).collect()
}
