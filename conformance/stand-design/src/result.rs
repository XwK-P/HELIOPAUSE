//! Reading a design: its figures, its lines, its hours, and how far they are from what is printed.

use helio_content::{Block, Chosen};
use helio_design::Design;
use helio_record::{Quantity, Value};
use helio_view::bench::{MarginLine, PartDesign};

use crate::article::{Worked, family};

/// The temperature from which a rise is counted, K (docs/design/articles/06, section 6.1).
pub const COLD: f64 = 293.0;

/// How far a number is from the printed one, in percent of that. Where 0 is printed only 0 will do.
pub fn off(measured: f64, printed: f64) -> f64 {
    let exact = measured == 0.0 && printed == 0.0; // not a limit: a share of zero doesn't exist
    if exact { measured } else { 100.0 * (measured / printed - 1.0).abs() }
}

pub fn part<'d>(design: &'d Design, name: &str) -> Option<&'d PartDesign> {
    design.parts.iter().find(|part| part.part == name)
}

/// A figure in SI units, and not a number if the part doesn't have it.
pub fn figure(design: &Design, name: &str, id: &str) -> f64 {
    part(design, name).and_then(|part| part.figures.iter().find(|figure| figure.id == id)).map_or(f64::NAN, |figure| figure.value.center)
}

/// The hours of a table of work, all entries together, and not a number if the part has none. They count in hours, as their name says,
/// and not in seconds.
pub fn hours(design: &Design, name: &str, table: &str) -> f64 {
    let entries: Vec<f64> = part(design, name).iter().flat_map(|part| &part.hours).filter(|entry| entry.table == table).map(|entry| entry.hours).collect();
    if entries.is_empty() { f64::NAN } else { entries.iter().sum() }
}

/// Every line of the sheet, those of the whole and those of its parts.
pub fn lines(design: &Design) -> impl Iterator<Item = &MarginLine> {
    design.parts.iter().flat_map(|part| &part.lines)
}

/// The name of a line as the documents write it, such as `engine.throat-wall` or `nitrogen`.
pub fn name(line: &MarginLine) -> String {
    line.id.line.of(line.id.part.as_deref().unwrap_or(""))
}

/// A line by that name.
pub fn line<'d>(design: &'d Design, wanted: &str) -> Option<&'d MarginLine> {
    lines(design).find(|line| name(line) == wanted)
}

/// Whether a quantity is a temperature, which is judged by its rise.
pub fn is_temperature(quantity: Quantity) -> bool {
    quantity.unit() == helio_record::Unit::Kelvin
}

/// A value of a block in SI units, and not a number if it is a name or missing.
pub fn value(block: &Block, name: &str) -> f64 {
    match family(&block.family).value(name, &block.values) {
        Some(Value::Number(number)) => number,
        _ => f64::NAN,
    }
}

/// The value of a part in whole steps.
pub fn steps(worked: &Worked, part: &str, name: &str) -> Option<i64> {
    match worked.values.part(part)?.values.get(name)? {
        Chosen::Steps(steps) => Some(*steps),
        Chosen::Name(_) => None,
    }
}
