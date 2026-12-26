//! The check ids that the documents define: every table row that starts with one, under a header that says so.

use std::collections::{BTreeMap, BTreeSet};

use crate::{files, ids, numbers};

const FOLDER: &str = "docs";
/// Headers of a first column that holds check ids.
const FIRST: [&str; 6] = ["id", "case", "check", "check id", "test", "target"];
/// Columns that say how it went and not what is wanted. They change with every run of a design script. A unit may follow, and
/// `Largest error` is another column.
const OUTCOMES: [&str; 4] = ["computed", "result", "status", "error"];
/// Columns that say where a number comes from or where it is measured. Page numbers in them limit nothing.
const NOTES: [&str; 10] = ["source", "sources", "source of the pass value", "document", "where", "venue", "where it runs", "runs on", "evidence for", "tuned"];
/// A table of checks in docs/simulation with all of these columns has the full form: each row becomes one of the register.
const FULL: [&str; 8] = ["quantity", "expected", "tolerance", "unit", "source", "venue", "evidence for", "tuned"];
const LIMITS: [&str; 8] = ["tolerance", "allowed", "limit", "permitted", "largest error", "maximum error", "max error", "max. error"];
/// In a column such as `Expected (tolerance)` a smaller number may be another expected value.
const EXPECTED: [&str; 3] = ["expected", "reference", "published"];

/// What the documents say about one id.
#[derive(Debug, Default, PartialEq)]
pub struct Defined {
    /// The document that names it first.
    pub place: String,
    /// The cells that say what is wanted, row by row.
    pub words: String,
    /// The same without notes: only numbers in here can limit something.
    pub promised: String,
    /// Its tolerances as written, each once, if the table has a column for them.
    pub limit: String,
    /// The same row by row.
    pub parts: Vec<Part>,
    /// Every cell, also those that say how it went.
    pub all: String,
}

/// What one row of a table promises.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    /// The tolerance, with its unit if the table has a column for units.
    pub limit: String,
    /// What stands in that column.
    pub unit: String,
    pub rest: String,
    /// Whether the tolerance may hold the expected value too.
    pub mixed: bool,
}

impl Defined {
    /// What is promised outside the columns for tolerances.
    pub fn rest(&self) -> String {
        self.parts.iter().map(|p| p.rest.as_str()).collect::<Vec<_>>().join("; ")
    }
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

    /// Which columns its table needs for the full form. All of them, if it isn't among the simulation documents.
    pub fn lacks(&self) -> Vec<&'static str> {
        FULL.into_iter().filter(|c| !self.place.starts_with("docs/simulation/") || self.cell(c).is_none()).collect()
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
        for table in tables(text) {
            let firsts: Vec<(usize, String)> = table.rows.iter().map(|(line, row)| (*line, plain(&row[0]))).collect();
            if FIRST.contains(&table.header[0].as_str()) {
                self.add_checks(path, table, &firsts);
            } else {
                let strays = firsts
                    .iter()
                    .filter_map(|(line, first)| Some((format!("{path}: line {line}"), ids::leading(first).filter(|id| ids::ours(id))?.to_owned())));
                self.strays.extend(strays);
            }
        }
    }

    /// A table whose first column holds the ids of checks, or ordinary names.
    fn add_checks(&mut self, path: &str, table: Table, firsts: &[(usize, String)]) {
        let has_ids = firsts.iter().any(|(_, first)| ids::leading(first).is_some());
        let mut last = Vec::new();
        let named = firsts.iter().position(|(_, first)| !first.is_empty()).unwrap_or_default();
        let orphans = firsts[..named].iter().filter(|_| has_ids);
        self.problems
            .extend(orphans.map(|(line, _)| format!("{path}: line {line}: this row has no id, and no check stands above it that it could go on with")));
        for ((line, first), (_, row)) in firsts.iter().zip(table.rows) {
            match ids::listed(first) {
                Some(Ok(ids)) => last = ids,
                Some(Err(cell)) => {
                    last.clear();
                    self.problems.push(format!(
                        "{path}: line {line}: these ids can't be read: {cell}. Write each in full. If it is a name and no check, word it differently or give the column another header"
                    ));
                }
                // An empty first cell goes on with the check above it.
                None if first.is_empty() => {}
                None => {
                    last.clear();
                    if has_ids && !ids::is_of_another_kind(first) {
                        self.problems.push(format!("{path}: line {line}: {first} is no check id, and the others in this table are. Write the id in full, or give the row a table of its own"));
                    }
                }
            }
            if !last.is_empty() {
                let cells = table.header.iter().cloned().zip(row).collect();
                self.rows.push(TableRow { place: path.to_owned(), ids: last.clone(), cells });
            }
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
                    twice.insert(format!(
                        "{}: {id} is defined in {home} already. Keep the table in one of them. If one only lists checks, give its first column another header, such as \"What must pass\"",
                        row.place
                    ));
                }
            }
        }
        self.problems.iter().cloned().chain(lost).chain(twice).collect()
    }

    pub fn defined(&self) -> BTreeMap<String, Defined> {
        let mut found: BTreeMap<String, Defined> = BTreeMap::new();
        for row in &self.rows {
            let kept = |keep: &dyn Fn(&str) -> bool| {
                row.cells.iter().skip(1).filter(|(name, _)| keep(name)).map(|(name, cell)| (name, only_limit(name, cell))).collect::<Vec<_>>()
            };
            let pick = |keep: &dyn Fn(&str) -> bool, between: &str| kept(keep).into_iter().map(|(_, cell)| cell).collect::<Vec<_>>().join(between);
            let mut limit = said(&pick(&|name| is_limit(name), " "));
            // The unit in a header such as `Published, kg` belongs to every number below it.
            let measured = kept(&|name| !outcome(name)).into_iter().map(|(name, cell)| match name.rsplit_once(", ") {
                Some((_, unit)) if cell.contains(|c: char| c.is_ascii_digit()) => format!("{cell} {unit}"),
                _ => cell,
            });
            let words = measured.collect::<Vec<_>>().join(" | ");
            let mixed = row.cells.iter().any(|(name, _)| is_limit(name) && EXPECTED.iter().any(|e| name.contains(e)));
            // `1` in a table with a column of units is the `1 m` of a table without one.
            if let (Some((_, "")), Some(unit)) = (numbers::leading(&limit), row.cell("unit").filter(|u| !u.is_empty())) {
                limit = format!("{limit} {unit}");
            }
            for id in &row.ids {
                let entry = found.entry(id.clone()).or_default();
                if entry.place.is_empty() {
                    entry.place.clone_from(&row.place);
                }
                join(&mut entry.words, &words);
                join(&mut entry.promised, &pick(&|name| !outcome(name) && !NOTES.contains(&name), " | "));
                let rest = said(&pick(&|name| !outcome(name) && !is_limit(name) && !NOTES.contains(&name), " | "));
                entry.parts.push(Part { limit: limit.clone(), unit: row.cell("unit").map(said).unwrap_or_default(), rest, mixed });
                join(&mut entry.all, &row.cells.iter().skip(1).map(|(_, cell)| cell.as_str()).collect::<Vec<_>>().join(" | "));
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

fn outcome(column: &str) -> bool {
    let name = column.split([',', '(', '%']).next().unwrap_or_default().trim();
    OUTCOMES.contains(&name) && !is_limit(column) && !column.contains("expected")
}

/// In a column such as `Error (limit)` only what stands in the last brackets, and after them, is a promise. Without them there
/// is none. All of `Allowed error` is one.
fn only_limit(column: &str, cell: &str) -> String {
    let outside = column.split_once('(').map(|(before, rest)| format!("{before}{}", rest.rsplit_once(')').map_or("", |(_, after)| after)));
    if !outside.is_some_and(|outside| is_limit(column) && !is_limit(&outside) && outside.contains("error")) {
        return cell.to_owned();
    }
    let cell = said(cell);
    let (mut depth, mut last) = (0, None);
    for (i, c) in cell.char_indices() {
        match c {
            '(' => {
                last = if depth == 0 { Some((i + 1, cell.len())) } else { last };
                depth += 1;
            }
            ')' if depth > 0 => {
                depth -= 1;
                last = last.map(|(open, end)| (open, if depth == 0 { i } else { end }));
            }
            _ => {}
        }
    }
    last.map_or(String::new(), |(open, end)| format!("{}{}", &cell[open..end], cell[end..].trim_start_matches(')')))
}

fn join(text: &mut String, more: &str) {
    if !text.is_empty() {
        text.push_str("; ");
    }
    text.push_str(more);
}

pub struct Table {
    /// In small letters.
    pub header: Vec<String>,
    /// Each with the number of its line.
    pub rows: Vec<(usize, Vec<String>)>,
}

/// Every table that a reader sees. One in a block of code is an example, and one in a comment is hidden.
pub fn tables(text: &str) -> Vec<Table> {
    let mut found: Vec<Table> = Vec::new();
    let (mut above, mut inside) = ("", false);
    let mut block: Option<Block> = None;
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        let open = block.or_else(|| Block::opened_by(line));
        if let Some(open) = open {
            block = Some(open).filter(|open| !open.ends_with(line, block.is_none()));
            inside = false;
        } else if !line.starts_with('|') {
            inside = false;
        } else if is_rule(line) {
            found.push(Table { header: cells(above).iter().map(|c| plain(c).to_lowercase()).collect(), rows: Vec::new() });
            inside = true;
        } else if let Some(table) = found.last_mut().filter(|_| inside) {
            table.rows.push((number + 1, cells(line)));
        }
        above = line;
    }
    found
}

/// Lines that are no Markdown.
#[derive(Clone, Copy)]
enum Block {
    /// Of code, with the sign that opened it and how often it stood there.
    Code(char, usize),
    Comment,
}

impl Block {
    fn opened_by(line: &str) -> Option<Block> {
        if line.starts_with("<!--") {
            return Some(Block::Comment);
        }
        let sign = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let rest = line.trim_start_matches(sign);
        let length = line.len() - rest.len();
        // "```helio run``` starts it" is a sentence.
        (length >= 3 && !(sign == '`' && rest.contains(sign))).then_some(Block::Code(sign, length))
    }

    /// Whether a line is the last of the block. Its first line can be that only for a comment.
    fn ends_with(self, line: &str, first: bool) -> bool {
        match self {
            Block::Code(sign, length) => !first && line.len() >= length && line.chars().all(|c| c == sign),
            Block::Comment => line.contains("-->"),
        }
    }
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

/// Whether a cell or a value only holds the place of one, as "", "...", "TODO: ask", "n/a" and "unknown" do. "Unknown
/// photographer, 1969" says something. "To be in line with Landsat 8" may too, but no list tells it from "To be looked up".
/// So nothing begins like that.
pub fn says_nothing(text: &str) -> bool {
    let text = text.to_lowercase().replace('.', "");
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    match words[..] {
        [] | ["n", "a"] | ["na" | "placeholder" | "missing"] => true,
        ["todo" | "tbd" | "tbc" | "tba" | "wip" | "fixme" | "xxx" | "pending" | "later", ..] => true,
        ["to", "do" | "be", ..] | ["not", "known", ..] | ["no", "idea", ..] | ["fill", "in", ..] | ["unknown" | "unclear", "yet", ..] => true,
        [first @ ("unknown" | "unclear"), ..] => !text.trim_start().trim_start_matches(first).trim_start().starts_with(char::is_alphanumeric),
        _ => false,
    }
}

/// What to do about such a cell or value, if there is something in it.
pub fn start_again(text: &str) -> String {
    if text.trim().is_empty() { String::new() } else { format!(": \"{}\" begins like something still to be written. Start with other words", text.trim()) }
}

/// What a text says, without its Markdown, where its links lead and numbers of sources such as `[17]`.
pub fn said(text: &str) -> String {
    let mut plainer = text.to_owned();
    while let Some(start) = plainer.find("](") {
        let end = plainer[start..].find(')').map_or(plainer.len(), |end| start + end + 1);
        let open = plainer[..start].rfind('[').unwrap_or(start);
        // `[08](08-platforms.md)` names a document, and `[0](08-platforms.md#a)` a number of our own.
        let (words, address) = (plainer[open..start].trim_start_matches('[').to_owned(), &plainer[start + 1..end]);
        let names = words.split(", ").all(|word| address.split(|c: char| !c.is_alphanumeric()).any(|part| part == word));
        plainer.replace_range(open..end, &if names { format!("[{words}]") } else { words });
    }
    let mut kept = String::new();
    for part in plainer.split_inclusive(']') {
        let source = |inside: &str| inside.chars().all(|c| c.is_ascii_digit() || ", ]–-†".contains(c));
        kept.push_str(part.rfind('[').filter(|open| source(&part[open + 1..])).map_or(part, |open| part[..open].trim_end()));
    }
    plain(&kept)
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
| ABC-F1 | Not a check | | |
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
    fn only_a_table_that_a_reader_sees_counts() {
        let table = "| ID |\n|---|\n| ABC-V1 |";
        for (before, after, seen) in [
            ("", "", true),
            ("```helio run``` starts it.\n", "", true),
            ("```\ncode\n```\n", "", true),
            ("```\ncode\n````  \n", "", true),
            ("<!-- counts -->\n", "\n<!-- end -->", true),
            ("```toml\n", "\n```", false),
            ("````\n```\n", "\n```\n````", false),
            ("```\n~~~\n", "\n```", false),
            ("```\n```toml\n", "\n```", false),
            ("~~~ a`b\n", "\n~~~", false),
            ("<!--\n", "\n-->", false),
            ("<!-- Old:\n\n", "", false),
        ] {
            assert_eq!(tables(&format!("{before}{table}{after}")).len(), usize::from(seen), "{before}{table}{after}");
        }
    }

    #[test]
    fn a_column_says_how_it_went_only_by_its_whole_name() {
        for (column, went, limits) in [
            ("Error", true, false),
            ("Computed, kg", true, false),
            ("Error, %", true, false),
            ("Error %", true, false),
            ("Result (May)", true, false),
            ("Largest error", false, true),
            ("Permitted error, m", false, true),
            ("Max. error", false, true),
            ("Error (limit)", false, true),
            ("Error allowed", false, true),
            ("Computed or expected", false, false),
            ("Result must be", false, false),
            ("Status wanted", false, false),
        ] {
            let column = column.to_lowercase();
            assert_eq!((outcome(&column), is_limit(&column)), (went, limits), "{column}");
        }
    }

    #[test]
    fn a_limit_is_kept_apart_from_what_shares_its_cell() {
        let mut documents = Documents::default();
        documents.add("docs/a.md", "| ID | Mass, kg | Reference and tolerance |\n|---|---|---|\n| ABC-V1 | 7 | 4 m/s [22], **2%** |");
        documents.add("docs/b.md", "| ID | Error (limit) | Tolerance | Document |\n|---|---|---|---|\n| ABC-V2 | +4% | | 07 |");
        documents.add("docs/c.md", "~~~\n| ID |\n|---|\n| ABC-V1 |\n~~~\n| ID |\n|---|\n| ABC-V3 |");
        let found = documents.defined();
        let part = |id: &str| (found[id].parts[0].limit.as_str(), found[id].parts[0].rest.as_str(), found[id].parts[0].mixed);
        assert_eq!((part("ABC-V1"), part("ABC-V2")), (("4 m/s, 2%", "7", true), ("", "", false)));
        assert_eq!((found["ABC-V1"].words.as_str(), found.len()), ("7 kg | 4 m/s [22], **2%**", 3));
        assert!(documents.problems().is_empty());
        for (cell, limit) in [
            ("**+4.2% (5%)**", "5%"),
            ("+4.2% (5%) [1]", "5%"),
            ("+4.2% (5%), [Rate](a.md#b)", "5%, Rate"),
            ("+4.2% (as of today) (5% (3 σ)) after 2 days", "5% (3 σ) after 2 days"),
            ("+4.2% (5%", "5%"),
            ("+4.2%", ""),
        ] {
            assert_eq!(only_limit("error (limit)", cell), limit, "{cell}");
        }
        for column in ["allowed error", "error allowed", "error limit", "tolerance on the error", "limit (error)", "largest error (kg)", "tolerance"] {
            assert_eq!(only_limit(column, "1% (5%)"), "1% (5%)", "{column}");
        }
        assert_eq!(said("[Loaded](a.md) `x` [17, 3] and **5** [6]"), "Loaded x and 5");
        assert_eq!(said("[0](08-platforms.md#a) after [2 minutes](a.md) ([08](08-platforms.md)) [3](#source-3)"), "0 after 2 minutes ()");
    }

    #[test]
    fn an_id_is_found_or_missed_aloud() {
        let mut documents = Documents::default();
        documents.add("docs/a.md", "| **ID** | Check |\n|---|---|\n| <a id=\"x\"></a>ABC-01 | One |\n| [ABC-02](#y) | Two |");
        documents.add("docs/c.md", "| Case | What |\n|---|---|\n| Saturn | A name |\n| V4 | Another |\n\n| Case |\n|---|\n| |\n| ABC-03 |\n| V4 |\n| ABC-Q4 |");
        documents.add("docs/b.md", "| Rule | Check |\n|---|---|\n| ABC-01 | Known |\n| XYZ-01 | Lost |\n| Plain | |");
        assert_eq!(documents.defined().keys().collect::<Vec<_>>(), ["ABC-01", "ABC-02", "ABC-03"]);
        let problems = documents.problems();
        let [orphan, name, stray] = &problems[..] else { panic!("{problems:?}") };
        assert!(orphan.starts_with("docs/c.md: line 8: this row has no id"));
        assert!(name.starts_with("docs/c.md: line 10: V4 is no check id") && stray.starts_with("docs/b.md: line 4: no table defines XYZ-01"));
    }

    #[test]
    fn a_place_held_open_is_not_a_value() {
        for nothing in [
            "",
            " ",
            "...",
            "?",
            "TODO",
            "TODO: ask the seller",
            "todo - look up",
            "tbd.",
            "Unknown",
            "unknown, from the web",
            "N/A",
            "-",
            "n.a.",
            "T.B.D.",
            "To be found",
            "unknown - ask",
            "not known",
            "Placeholder",
            "To do: ask the seller",
            "not known yet",
            "To do later",
            "To be supplied by the seller",
            "To be completed",
            "To be measured",
            "To be approved by the technical director",
            "To be looked up",
            "To be in line with Landsat 8",
            "To-do",
            "To do before the merge",
            "Not known at this time",
            "TBA",
            "WIP",
            "Later",
            "Fill in after the review",
            "Pending the answer of the seller",
            "Unclear",
            "Unclear yet",
        ] {
            assert!(says_nothing(nothing), "{nothing}");
            assert!(nothing.trim().is_empty() || start_again(nothing).ends_with("Start with other words"));
        }
        for value in [
            "none",
            "MIT",
            "Todorov 1999",
            "https://example.org/unknown",
            "NASA",
            "Unknown photographer, 1969",
            "Torben",
            "我们",
            "In line with Landsat 8",
            "The noise, not known before",
            "Depends on what is still to be measured",
        ] {
            assert!(!says_nothing(value), "{value}");
        }
    }
}
