//! `simulation.toml`: a row for every validation case whose table has the full form (conformance/register/README.md).

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

use conformance_register::{Row, State, Venue};

use super::rows::{self, Placed};
use super::{HINT, pairs};
use crate::documents::{Documents, TableRow};
use crate::{files, ids, numbers};

pub const FILE: &str = "conformance/register/simulation.toml";
const HEAD: &str = "\
# A row for every validation case whose table has the full form. Written by `cargo xtask register --write` from
# docs/simulation. Only `state` and `error` are kept from before, and may be edited.
";

#[derive(Default)]
pub struct Generated {
    pub rows: Vec<Row>,
    pub unread: Vec<String>,
}

pub fn read() -> Result<Vec<Placed>, String> {
    if Path::new(FILE).exists() { rows::parse(FILE, &files::read(FILE)?) } else { Ok(Vec::new()) }
}

pub fn generate(documents: &Documents, before: &[Placed]) -> Generated {
    let mut made = Generated::default();
    let mut near = BTreeSet::new();
    for table_row in &documents.rows {
        let name = || format!("{}: {}", table_row.place, table_row.ids.join(", "));
        match &table_row.lacks()[..] {
            [] => match row(table_row) {
                Ok(row) => made.rows.push(row),
                Err(e) => made.unread.push(format!("{}: {e}", name())),
            },
            few @ ([_] | [_, _]) if near.insert((&table_row.place, few.join(" and "))) => {
                made.unread.push(format!("{} and the rest of its table, which lacks only the columns {}", name(), few.join(" and ")));
            }
            _ => {}
        }
    }
    keep_states(&mut made.rows, before);
    made
}

/// Every row starts from the state that it had. A row whose quantity was put into other words is known by the rest of it, and
/// the only row of a check by that.
fn keep_states(rows: &mut [Row], before: &[Placed]) {
    let mut old: Vec<&Row> = before.iter().map(|p| &p.row).collect();
    let made = rows.to_vec();
    let mut new: Vec<&Row> = made.iter().collect();
    let mut pairs = pairs::pair(&mut old, &mut new, |a, b| usize::from((&a.id, &a.quantity) == (&b.id, &b.quantity)));
    pairs.extend(pairs::pair(&mut old, &mut new, pairs::reworded));
    pairs.extend(pairs::pair(&mut old, &mut new, |a, b| usize::from(a.id == b.id)));
    for row in rows {
        let was = pairs.iter().find(|(_, new)| *new == row).map(|(old, _)| old);
        let Some(old) = was else { continue };
        (row.error, row.decimals) = (old.error, old.decimals);
        // What a design script showed, a test in its place has yet to show.
        if old.venue != Venue::DesignScript || row.venue == Venue::DesignScript {
            row.state = old.state;
        }
    }
}

fn row(from: &TableRow) -> Result<Row, String> {
    let cell = |name: &str| from.cell(name).unwrap_or_default().replace("**", "");
    let [id] = &from.ids[..] else { return Err("one row holds one id".into()) };
    let models = |name: &str| -> Result<Vec<String>, String> {
        let cell = cell(name);
        let parts = cell.split(',').map(str::trim).filter(|p| !p.is_empty() && *p != "-");
        parts.map(|p| ids::leading_model(p).filter(|m| *m == p).map(str::to_owned).ok_or(format!("{p} is not a model"))).collect()
    };
    let mut row = Row {
        id: id.clone(),
        quantity: cell("quantity"),
        expected: None,
        within: None,
        within_percent: None,
        within_factor: None,
        at_least: None,
        at_most: None,
        unit: cell("unit"),
        source: cell("source"),
        venue: venue(&cell("venue"))?,
        state: State::Target,
        error: None,
        decimals: 0,
        note: None,
        evidence_for: models("evidence for")?,
        tuned_for: models("tuned")?,
    };
    limit(&mut row, &cell("expected"), &cell("tolerance"))?;
    match row.problems().first() {
        Some(p) => Err(p.clone()),
        None => Ok(row),
    }
}

fn limit(row: &mut Row, expected: &str, tolerance: &str) -> Result<(), String> {
    let number = |text: &str| match numbers::leading(text.trim()) {
        Some((n, "")) => Ok(n),
        _ => Err(format!("\"{text}\" is not a number")),
    };
    let lower = expected.to_lowercase();
    let range = if let Some(least) = lower.strip_prefix("above ") {
        (Some(number(least)?), None)
    } else if let Some(most) = lower.strip_prefix("below ") {
        (None, Some(number(most)?))
    } else if let Some((least, most)) = lower.split_once(" to ") {
        (Some(number(least)?), Some(number(most)?))
    } else {
        (None, None)
    };
    if range != (None, None) {
        (row.at_least, row.at_most) = range;
        return if matches!(tolerance, "" | "0") { Ok(()) } else { Err("a range needs no tolerance".into()) };
    }
    row.expected = Some(number(expected)?);
    if let Some(percent) = tolerance.strip_suffix('%') {
        row.within_percent = Some(number(percent)?);
    } else if let Some(factor) = numbers::factor(tolerance) {
        row.within_factor = Some(number(factor)?);
    } else {
        row.within = Some(number(tolerance)?);
    }
    Ok(())
}

const VENUES: [(Venue, &str); 6] = [
    (Venue::DesignScript, "design script"),
    (Venue::ComponentTest, "component test"),
    (Venue::HeadlessMission, "headless mission"),
    (Venue::SoftwareGraphics, "software graphics"),
    (Venue::GraphicsCard, "graphics card"),
    (Venue::SeveralMachines, "several machines"),
];

fn venue(cell: &str) -> Result<Venue, String> {
    VENUES.iter().find(|(_, name)| *name == cell.to_lowercase()).map(|(v, _)| *v).ok_or(format!("\"{cell}\" is not a venue"))
}

pub fn text(rows: &[Row]) -> String {
    let mut out = String::from(HEAD);
    for row in rows {
        let quoted = |s: &str| toml::Value::from(s).to_string();
        let _ = writeln!(out, "\n[[check]]\nid = {}\nquantity = {}", quoted(&row.id), quoted(&row.quantity));
        let numbers = [
            ("expected", row.expected),
            ("within", row.within),
            ("within_percent", row.within_percent),
            ("within_factor", row.within_factor),
            ("at_least", row.at_least),
            ("at_most", row.at_most),
        ];
        for (key, value) in numbers.into_iter().filter_map(|(k, v)| Some((k, v?))) {
            let _ = writeln!(out, "{key} = {}", toml::Value::from(value));
        }
        let venue = VENUES.iter().find(|(v, _)| *v == row.venue).map_or("", |(_, name)| name);
        let _ = writeln!(out, "unit = {}\nsource = {}\nvenue = \"{venue}\"", quoted(&row.unit), quoted(&row.source));
        for (key, models) in [("evidence_for", &row.evidence_for), ("tuned_for", &row.tuned_for)] {
            if !models.is_empty() {
                let _ = writeln!(out, "{key} = {}", toml::Value::from(models.clone()));
            }
        }
        let _ = writeln!(out, "state = \"{}\"", row.state.word());
        if let Some(error) = row.error {
            let _ = writeln!(out, "error = {error:.*}", row.decimals);
        }
    }
    out
}

/// Names the rows of full tables that can't be read. They are no error, because a document may be ahead of us.
pub fn tell(generated: &Generated) {
    for row in &generated.unread {
        println!("note  not a row yet: {row}");
    }
}

/// Where the tables and the generated rows say different things.
pub fn compare(documents: &Documents, there: &[Placed]) -> Vec<String> {
    let wanted = generate(documents, there).rows;
    let mut found = Vec::new();
    for row in &wanted {
        if !there.iter().any(|p| p.row == *row) {
            found.push(format!("{FILE}: the row of {}, \"{}\", is missing or differs from its table. {HINT}", row.id, row.quantity));
        }
    }
    let gone = there.iter().filter(|p| !wanted.iter().any(|w| (&w.id, &w.quantity) == (&p.row.id, &p.row.quantity)));
    found.extend(gone.map(|p| format!("{}: no table has this row any more. {HINT}", p.name())));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
| Case | Quantity | Computed | Expected | Tolerance | Unit | Source | Venue | Evidence for | Tuned |
|---|---|---|---|---|---|---|---|---|---|
| ABC-V1 | Speed | 3 | 4,679 | 2% | m/s | [1] | Component test | ABC-M1, ABC-M2 | |
| ABC-V2 | Slope | | −1.5 | 6.5 × 10⁻⁵ | | [1] | Headless mission | | ABC-M1 |
| ABC-V3 | Load | | Below 6.5 | | kN | [1] | Design script | | |
| ABC-V4 | Slide | | 2.5 to 7.6 | | cm | [1] | Component test | | |
| ABC-V5 | Life | | 100 | factor 3 | cycles | [1] | Component test | | |
| ABC-V6 | Pose | | Same pose | 1 | mm | [1] | Component test | | |";

    #[test]
    fn turns_a_full_table_into_rows_that_read_back() {
        let mut documents = Documents::default();
        documents.add("docs/simulation/a.md", TABLE);
        let made = generate(&documents, &[]);
        assert_eq!(made.unread.len(), 1);
        let back = conformance_register::rows(&text(&made.rows)).unwrap();
        assert_eq!(back, made.rows);
        let limits: Vec<String> = back.iter().map(|r| r.limit().unwrap().to_string()).collect();
        assert_eq!(limits, ["4679 within 2%", "-1.5 within 0.000065", "at most 6.5", "2.5 to 7.6", "100 within a factor of 3"]);
        assert_eq!((back[0].evidence_for.len(), back[1].tuned_for.len()), (2, 1));

        let mut placed: Vec<Placed> = back.into_iter().map(|row| Placed { file: FILE.into(), row }).collect();
        placed[0].row.state = State::Passing;
        assert!(compare(&documents, &placed).is_empty());
        placed[1].row.within = Some(1.0);
        assert_eq!(compare(&documents, &placed).len(), 1);
        assert_eq!(generate(&documents, &placed).rows[0].state, State::Passing);
        placed[0].row.quantity = "Sped".into();
        assert_eq!(generate(&documents, &placed).rows[0].state, State::Passing);
        placed[0].row.venue = Venue::DesignScript;
        assert_eq!(generate(&documents, &placed).rows[0].state, State::Target);
        (placed[0].row.state, placed[0].row.error) = (State::Miss, Some(6.9));
        let tested = generate(&documents, &placed).rows.remove(0);
        assert_eq!((tested.state, tested.error), (State::Target, Some(6.9)));
    }
}
