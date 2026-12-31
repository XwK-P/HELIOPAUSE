//! Writes a draft as a text, for the campaign file and for whoever wants to share it (docs/tech/06, section 7.2).

use std::collections::BTreeMap;

use helio_content::write::{joints, key, quoted, table, value};
use helio_content::{Block, Chosen, Content, Draft, DraftPart, Family, OpenPart, Solve};
use helio_shape::console::{Changes, Moved};
use helio_units::{Dimension, Expression};

use crate::designs::WORDINGS;

type Rows = Vec<(String, String)>;

/// The tables of one part, each with its name.
struct Part {
    head: Rows,
    tables: Vec<(&'static str, Rows)>,
}

pub fn draft(draft: &Draft, among: &Content) -> String {
    let alone = match &draft.parts[..] {
        [(name, part)] if name.is_empty() && draft.joints.is_empty() && draft.solve.is_empty() => self::part(part, among),
        _ => None,
    };
    let body = match alone {
        Some(Part { head, tables }) => {
            let head = [vec![("schema".into(), quoted("block/1"))], head].concat();
            table("", &head) + &tables.iter().map(|(name, rows)| table(name, rows)).collect::<String>()
        }
        None => assembly(draft, among),
    };
    body + &console(&draft.console)
}

fn assembly(draft: &Draft, among: &Content) -> String {
    let parts: Rows = draft.parts.iter().map(|(name, part)| (key(name), held(part, among))).collect();
    // An empty table has no heading, and an assembly without a part has one all the same.
    let parts = if parts.is_empty() { "\n[parts]\n".into() } else { table("parts", &parts) };
    let own: Rows = draft.values.iter().map(|(name, chosen)| (name.clone(), value(None, chosen))).collect();
    [table("", &[("schema".into(), quoted("vehicle/1"))]), parts, joints(&draft.joints), table("values", &own), table("solve", &solves(&draft.solve))].concat()
}

/// A part of an assembly in one line, so that they stay in their order.
fn held(part: &DraftPart, among: &Content) -> String {
    if let DraftPart::Built(block) = part
        && let Some(id) = &block.id
        && among.blocks.get(id).is_some_and(|known| **known == *block)
    {
        return quoted(id);
    }
    let Some(Part { head, tables }) = self::part(part, among) else {
        let DraftPart::Draft(number) = part else { return "{}".into() };
        return format!("{{ draft = {number} }}");
    };
    let inline = |rows: &Rows| format!("{{ {} }}", rows.iter().map(|(key, value)| format!("{key} = {value}")).collect::<Vec<_>>().join(", "));
    let tables = tables.iter().filter(|(_, rows)| !rows.is_empty()).map(|(name, rows)| ((*name).to_owned(), inline(rows)));
    inline(&head.into_iter().chain(tables).collect())
}

/// Nothing for one that only names another draft.
fn part(part: &DraftPart, among: &Content) -> Option<Part> {
    Some(match part {
        DraftPart::Draft(_) => return None,
        DraftPart::Open(OpenPart { family, values, sensors, solve }) => Part {
            head: vec![("family".into(), quoted(family))],
            tables: vec![("values", chosen(values, among.families.get(family).map(|family| &**family))), ("sensors", counts(sensors)), ("solve", solves(solve))],
        },
        DraftPart::Built(Block { family, values, sensors, id, given: _ }) => {
            let id = id.iter().map(|id| ("id".into(), quoted(id)));
            Part {
                head: [("family".into(), quoted(family)), ("built".into(), "true".into())].into_iter().chain(id).collect(),
                tables: vec![("values", chosen(values, among.families.get(family).map(|family| &**family))), ("sensors", counts(sensors))],
            }
        }
    })
}

fn chosen(values: &BTreeMap<String, Chosen>, family: Option<&Family>) -> Rows {
    let filled = family.map(|family| family.filled(values)).unwrap_or_default();
    values.iter().map(|(name, chosen)| (name.clone(), value(family.and_then(|family| family.offers(name, &filled)), chosen))).collect()
}

fn counts(sensors: &BTreeMap<String, u8>) -> Rows {
    sensors.iter().map(|(channel, count)| (channel.clone(), count.to_string())).collect()
}

fn solves(solve: &BTreeMap<String, Solve>) -> Rows {
    let one = |solve: &Solve| match solve {
        Solve::Auto => quoted("auto"),
        Solve::Holds { figure, value } => quoted(&format!("{figure} = {}", measured(figure, *value))),
    };
    solve.iter().map(|(name, solve)| (key(name), one(solve))).collect()
}

/// A result in the unit in which people type it, if reading that gives the same number to the last digit. Otherwise in SI units.
fn measured(figure: &str, value: f64) -> String {
    let name = figure.rsplit('.').next().unwrap_or(figure);
    let [usual, si] = match dimension(name) {
        Some(Dimension::FORCE) => ["kN", "N"],
        Some(Dimension::MASS) => ["kg"; 2],
        Some(Dimension::TIME) => ["s"; 2],
        _ => ["m"; 2],
    };
    let written = |number: f64, unit: &str| format!("{number} {unit}");
    let read = |text: &str| match Expression::read(text) {
        Ok(Expression::Measure(written)) => written.si().ok().map(|(size, _)| size),
        _ => None,
    };
    let (thousands, one) = (written(value / 1000.0, usual), written(value, si));
    if usual != si && read(&thousands) == Some(value) { thousands } else { one }
}

fn dimension(figure: &str) -> Option<Dimension> {
    let solved = helio_content::schema::Schema::ALL.into_iter().flat_map(|schema| schema.solved);
    solved.into_iter().find(|(_, result, ..)| *result == figure).map(|(_, _, dimension, _)| *dimension)
}

fn console(changes: &Changes) -> String {
    let list = |names: &Vec<String>| format!("[{}]", names.iter().map(|name| quoted(name)).collect::<Vec<_>>().join(", "));
    let strips: Rows = changes.strips.iter().map(|strips| ("strips".into(), list(strips))).collect();
    let banks = changes.folded.iter().map(|(id, folded)| listed("bank", &[("id".into(), quoted(id)), ("folded".into(), folded.to_string())]));
    let instruments = changes.instruments.iter().map(|moved| listed("instrument", &instrument(moved)));
    [table("console", &strips)].into_iter().chain(banks).chain(instruments).collect()
}

fn listed(name: &str, rows: &[(String, String)]) -> String {
    format!("\n[[console.{name}]]\n{}", table("", rows))
}

fn instrument(Moved { channel, bank, row, place, away, wording }: &Moved) -> Rows {
    let word = wording.as_ref().and_then(|wording| WORDINGS.iter().find(|(_, known)| known == wording)).map(|(name, _)| quoted(name));
    let fields = [
        ("channel", Some(quoted(channel))),
        ("bank", bank.as_deref().map(quoted)),
        ("row", row.map(|row| row.to_string())),
        ("place", place.map(|place| place.to_string())),
        ("away", away.map(|away| away.to_string())),
        ("wording", word),
    ];
    fields.into_iter().filter_map(|(key, value)| Some((key.into(), value?))).collect()
}
