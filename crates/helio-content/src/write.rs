//! Writes the text of designs. A finished one can be written in one way only (docs/tech/06, section 7.2).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Block, Chosen, Content, Family, Joint, Offered, Point, Values};

/// A table with its heading, and with the signs below each other. Nothing for an empty one.
pub fn table(heading: &str, rows: &[(String, String)]) -> String {
    let width = rows.iter().map(|(key, _)| key.len()).max().unwrap_or(0);
    let rows: String = rows.iter().map(|(key, value)| format!("{key:width$} = {value}\n")).collect();
    if rows.is_empty() || heading.is_empty() { rows } else { format!("\n[{heading}]\n{rows}") }
}

/// In quotes, as TOML wants it.
pub fn quoted(text: &str) -> String {
    let one = |c: char| match c {
        '"' | '\\' => format!("\\{c}"),
        c if c.is_control() => format!("\\u{:04x}", u32::from(c)),
        c => c.into(),
    };
    format!("\"{}\"", text.chars().map(one).collect::<String>())
}

/// A key as it stands in a table: in quotes if it has a dot in it.
pub fn key(name: &str) -> String {
    if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { name.into() } else { quoted(name) }
}

/// A value: a name, or a number in the unit of the low end of its range. One that this family doesn't offer keeps its count.
pub fn value(offers: Option<&Offered>, chosen: &Chosen) -> String {
    match (chosen, offers) {
        (Chosen::Name(name), _) => quoted(name),
        (Chosen::Steps(count), Some(Offered::Range(range))) => {
            let written = range.step.written(*count, None);
            if written.contains(' ') { quoted(&written) } else { written }
        }
        (Chosen::Steps(count), _) => format!("{count}"),
    }
}

pub fn block(block: &Block, family: &Family) -> String {
    let head = [("schema".into(), quoted("block/1")), ("family".into(), quoted(&block.family))];
    let values: Vec<_> = block.values.iter().map(|(name, chosen)| (name.clone(), value(family.offers(name, &block.values), chosen))).collect();
    let sensors: Vec<_> = block.sensors.iter().map(|(channel, count)| (channel.clone(), format!("{count}"))).collect();
    let given: Vec<_> = block.given.iter().map(|(name, value)| (name.clone(), format!("{value}"))).collect();
    [table("", &head), table("values", &values), table("sensors", &sensors), table("given", &given)].concat()
}

fn point(point: &Point) -> String {
    quoted(&format!("{}.{}", point.part, point.attach))
}

/// By the text of `from`.
pub fn joints(joints: &[Joint]) -> String {
    let mut sorted: Vec<&Joint> = joints.iter().collect();
    sorted.sort_by(|a, b| a.from.cmp(&b.from));
    let one = |joint: &Joint| {
        let height = joint.height.map(|height| format!("height = \"{height} m\"\n")).unwrap_or_default();
        format!("\n[[joints]]\nfrom = {}\nto   = {}\n{height}", point(&joint.from), point(&joint.to))
    };
    sorted.into_iter().map(one).collect()
}

pub fn values(values: &Values, content: &Content) -> String {
    let hash = |block: &Block| content.families.get(&block.family).map(|family| format!("{:016x}", block.hash(family).0)).unwrap_or_default();
    let mut parts: Vec<_> = values.parts.iter().map(|(name, block)| (key(name), quoted(&hash(block)))).collect();
    parts.sort();
    let own: Vec<_> = values.own.iter().map(|(name, chosen)| (name.clone(), value(None, chosen))).collect();
    [table("", &[("schema".into(), quoted("vehicle/1"))]), table("parts", &parts), joints(&values.joints), table("values", &own)].concat()
}
