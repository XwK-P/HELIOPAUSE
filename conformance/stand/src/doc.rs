//! Reads the tables and the blocks of code in the documents. A document that no longer has what a test looks for stops the test,
//! because then somebody has to look at both.

use std::path::{Path, PathBuf};

/// The root of the repository.
pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).expect("this crate lies two folders down").to_owned()
}

/// A document or a part of one.
#[derive(Clone, Debug)]
pub struct Page {
    path: String,
    lines: Vec<String>,
}

impl Page {
    pub fn read(path: &str) -> Page {
        let text = std::fs::read_to_string(repository().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        Page { path: path.into(), lines: text.lines().map(String::from).collect() }
    }

    /// From the heading that begins with these words, such as `## 3.2 `, to the next one of its level or above.
    pub fn section(&self, heading: &str) -> Page {
        let depth = |line: &str| line.chars().take_while(|c| *c == '#').count();
        let begins = self.lines.iter().position(|line| line.starts_with(heading)).unwrap_or_else(|| panic!("{} has no section \"{heading}\"", self.path));
        let level = depth(heading);
        let mut code = false;
        let ends = self.lines[begins + 1..].iter().position(|line| {
            code ^= line.starts_with("```");
            !code && (1..=level).contains(&depth(line)) // not a limit: how deep a heading stands
        });
        let ends = ends.map_or(self.lines.len(), |after| begins + 1 + after);
        Page { path: format!("{}, {}", self.path, heading.trim()), lines: self.lines[begins..ends].to_vec() }
    }

    /// The first table whose first column has this head.
    pub fn table(&self, first: &str) -> Table {
        self.tables().into_iter().find(|table| table.head[0] == first).unwrap_or_else(|| panic!("{} has no table that begins with \"{first}\"", self.path))
    }

    pub fn tables(&self) -> Vec<Table> {
        let mut all: Vec<Table> = Vec::new();
        let mut open = false;
        for line in &self.lines {
            if !line.starts_with('|') {
                open = false;
            } else if !open {
                all.push(Table { path: self.path.clone(), head: cells(line), rows: Vec::new() });
                open = true;
            } else if !line.starts_with("|---") {
                let row = cells(line);
                let table = all.last_mut().expect("a table has begun");
                if row.len() != table.head.len() {
                    panic!("{}: a row has other columns than its table: {line}", self.path);
                }
                table.rows.push(row);
            }
        }
        all
    }

    /// The blocks of code in this language, in their order.
    pub fn blocks(&self, language: &str) -> Vec<String> {
        let mut all = Vec::new();
        let mut open: Option<(bool, Vec<&str>)> = None;
        for line in &self.lines {
            match (line.strip_prefix("```"), &mut open) {
                (Some(named), None) => open = Some((named == language, Vec::new())),
                (Some(_), Some((wanted, inside))) => {
                    if *wanted {
                        all.push(inside.join("\n") + "\n");
                    }
                    open = None;
                }
                (None, Some((_, inside))) => inside.push(line),
                (None, None) => {}
            }
        }
        all
    }

    /// The first TOML block that has this table or key at its top.
    pub fn toml(&self, has: &str) -> toml::Table {
        let read = self.blocks("toml").into_iter().map(|block| block.parse::<toml::Table>().unwrap_or_else(|e| panic!("{}: {e}", self.path)));
        read.into_iter().find(|table| table.contains_key(has)).unwrap_or_else(|| panic!("{} has no TOML block with \"{has}\"", self.path))
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }
}

/// A table of a document. Its cells are as they are written, without the spaces around them.
#[derive(Clone, Debug)]
pub struct Table {
    path: String,
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// The number of the column whose head begins with these words.
    pub fn column(&self, head: &str) -> usize {
        self.head.iter().position(|cell| cell.starts_with(head)).unwrap_or_else(|| panic!("{}: no column \"{head}\" in {:?}", self.path, self.head))
    }

    /// The cells of one column.
    pub fn cells(&self, head: &str) -> Vec<&str> {
        let column = self.column(head);
        self.rows.iter().map(|row| row[column].as_str()).collect()
    }
}

fn cells(line: &str) -> Vec<String> {
    let inside = line.trim().strip_prefix('|').and_then(|rest| rest.strip_suffix('|')).unwrap_or_else(|| panic!("a row without its ends: {line}"));
    inside.replace("\\|", "\u{1}").split('|').map(|cell| cell.trim().replace('\u{1}', "|")).collect()
}

/// What stands between backticks, in order.
pub fn code(cell: &str) -> Vec<String> {
    cell.split('`').skip(1).step_by(2).map(String::from).collect()
}

/// The only thing between backticks.
pub fn name(cell: &str) -> String {
    match &code(cell)[..] {
        [one] => one.clone(),
        other => panic!("one name was expected in \"{cell}\", and not {}", other.len()),
    }
}
