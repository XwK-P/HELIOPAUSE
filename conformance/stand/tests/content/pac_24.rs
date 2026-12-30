//! PAC-24: a family file whose rows on the Console name a channel that it doesn't have, or one twice, doesn't load.

use conformance_register::report;
use conformance_stand::found::Found;
use conformance_stand::pack::{Copy, base, file, listed};
use helio_content::Problem;
use toml::{Table, Value};

const ENGINE: &str = "families/engine/liquid-engine.family.toml";
const TANK: &str = "families/tank/tank.family.toml";
const STAND: &str = "sites/stand/test-stand.work.toml";

/// The rows of a shipped file, and the file without them.
struct Shipped {
    path: &'static str,
    rest: Table,
    rows: Vec<Vec<String>>,
}

fn shipped(path: &'static str) -> Shipped {
    let mut rest: Table = file(path).parse().unwrap_or_else(|e| panic!("{path}: {e}"));
    let rows = rest.remove("console").and_then(|console| console.get("rows").cloned()).unwrap_or_else(|| panic!("{path} has no rows on the Console"));
    let rows = rows.as_array().expect("rows are a list").iter().map(|row| {
        let names = row.as_array().expect("a row is a list").iter();
        names.map(|name| name.as_str().expect("a row holds names").to_owned()).collect()
    });
    Shipped { path, rows: rows.collect(), rest }
}

impl Shipped {
    /// The file with other rows, each on a line of its own, and the number of the line on which the first of them stands.
    fn with(&self, rows: &[Vec<String>]) -> (String, u32) {
        let rest = toml::to_string(&self.rest).expect("a table can be written");
        let first = rest.lines().count() + 3;
        let row = |row: &Vec<String>| format!("  {},\n", Value::from(row.clone()));
        (format!("{rest}[console]\nrows = [\n{}]\n", rows.iter().map(row).collect::<String>()), first as u32)
    }

    /// The file of the stand isn't a family's, so it is read with its whole pack.
    fn load(&self, text: &str) -> Result<(), Vec<Problem>> {
        if self.path.contains(".family.") {
            return helio_content_load::family(text, self.path, base()).map(|_| ());
        }
        let copy = Copy::new();
        copy.write(self.path, text);
        copy.load().map(|_| ())
    }

    /// Notes it unless the file with these rows is refused, with the line of one of the rows at fault and the name of the channel.
    fn refused(&self, found: &mut Found, rows: &[Vec<String>], at: &[usize], channel: &str) {
        let (text, first) = self.with(rows);
        let of = format!("{} with \"{channel}\" in the rows {at:?}", self.path);
        match self.load(&text) {
            Ok(()) => found.note(format!("{of} loads")),
            Err(problems) => {
                let lines: Vec<u32> = at.iter().map(|row| first + *row as u32).collect();
                let names =
                    |p: &Problem| p.file.ends_with(self.path) && lines.contains(&p.line) && p.field.starts_with("console.rows") && quotes(&p.why, channel);
                found.holds(problems.iter().any(names), || format!("{of}: no problem names the row on line {lines:?} and the channel:\n{}", listed(&problems)));
            }
        }
    }
}

/// Whether a sentence names a channel as a word of its own.
fn quotes(why: &str, channel: &str) -> bool {
    why.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|word| word == channel)
}

#[test]
fn rows_name_channels_of_the_file_once() {
    let mut found = Found::about("rows on the Console");
    let mut unknown = Found::about("rows on the Console");
    // Beside a name that is nowhere: a value of a family, a channel with its address, and a channel of another file.
    let wrong = ["no_such_channel", "throat_diameter", "engine.start"];
    for (path, of_another) in [(ENGINE, "gas_setting"), (TANK, "throttle"), (STAND, "chamber_pc")] {
        let shipped = shipped(path);
        // Without this, a loader that refuses everything would pass.
        let (whole, _) = shipped.with(&shipped.rows);
        if let Err(problems) = shipped.load(&whole) {
            panic!("{path} written anew with its own rows doesn't load:\n{}", listed(&problems));
        }
        for row in 0..shipped.rows.len() {
            for (index, name) in wrong.into_iter().chain([of_another]).enumerate() {
                let mut rows = shipped.rows.clone();
                let at = if index == 0 { 0 } else { rows[row].len() };
                rows[row].insert(at, name.into());
                shipped.refused(&mut unknown, &rows, &[row], name.rsplit('.').next().unwrap_or(name));
            }
            let channel = shipped.rows[row][0].clone();
            for other in 0..shipped.rows.len() {
                let mut rows = shipped.rows.clone();
                rows[other].push(channel.clone());
                shipped.refused(&mut found, &rows, &[row, other], &channel);
            }
        }
    }
    report("PAC-24", "rows with a channel that isn't in the file and that aren't refused by row and name", unknown.count());
    report("PAC-24", "rows with a channel that stands twice and that aren't refused by row and name", found.count());
}
