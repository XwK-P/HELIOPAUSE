//! `[parameters]` and `[constants]` of a family file.

use helio_content::schema::{Needs, Schema};
use helio_content::{Chosen, Constant, Content, Offered, Parameter, Range};
use helio_units::{Dimension, Step};

use crate::names::{choices, dimension};
use crate::tree::{Fields, Item, Number};

/// What stands beside the names of a choice in a line with `by`.
const BESIDE: [&str; 3] = ["by", "step", "touches"];

/// Lower-case letters, digits and `_`, beginning with a letter, as the grammar has it for a name.
pub fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The name under which something stands in an expression.
fn checked_name(item: &Item, schema: &Schema) {
    if !is_name(&item.key) {
        item.wrong_key(format!("`{}` can't stand in an expression. A name has lower-case letters, digits and \"_\"", item.key));
    }
    if schema.figure(&item.key).is_some() || item.key == "build_hours" {
        item.wrong_key(format!("`{}` is a figure that the program works out, so nothing else can have this name", item.key));
    }
}

pub fn parameters(file: &Fields, schema: &'static Schema, among: &Content) -> Vec<Parameter> {
    let Some(table) = file.must("parameters").and_then(Item::table) else { return Vec::new() };
    let items: Vec<&Item> = table.all().collect();
    let read: Vec<Parameter> = items.iter().filter_map(|item| parameter(item, schema)).collect();
    if read.len() == items.len() {
        for (item, parameter) in items.iter().zip(&read) {
            needs(item, parameter, schema, among);
            if let Offered::By { choice, lines } = &parameter.offers {
                hangs(item, choice, lines.iter().map(|(name, _)| name.as_str()), &read);
                loops(item, parameter, &read);
            }
        }
        for (name, _) in schema.values.iter().filter(|(name, _)| read.iter().all(|parameter| parameter.name != *name)) {
            table.wrong(format!("`{name}` is missing, and {} needs it", schema.id));
        }
    }
    read
}

fn parameter(item: &Item, schema: &Schema) -> Option<Parameter> {
    checked_name(item, schema);
    let table = item.table()?;
    let touches = if schema.is_work() { None } else { table.get("touches").and_then(|touches| touched(touches, schema)) };
    let offers = match table.get("by") {
        Some(by) => Offered::By { choice: by.text()?.into(), lines: lines(&table)? },
        None => offered(&table)?,
    };
    table.unknown();
    Some(Parameter { name: item.key.clone(), offers, touches })
}

fn touched(item: &Item, schema: &Schema) -> Option<Vec<String>> {
    let names = item.texts()?;
    for name in names.iter().filter(|name| !schema.subsystems.contains(&name.as_str())) {
        item.wrong(format!("{} has no subsystem `{name}`. It has {}", schema.id, schema.subsystems.join(", ")));
    }
    Some(names)
}

/// A line for each name of the choice on which it hangs.
fn lines(table: &Fields) -> Option<Vec<(String, Offered)>> {
    let line = |item: &Item| {
        let table = item.table()?;
        let offers = offered(&table);
        table.unknown();
        Some((item.key.clone(), offers?))
    };
    // All of them are read, so that whoever wrote them sees everything at once.
    let read: Vec<Option<(String, Offered)>> = table.others().map(line).collect();
    let lines: Vec<(String, Offered)> = read.into_iter().collect::<Option<_>>()?;
    let first = lines.first().map(|(_, offers)| dimension(offers));
    if lines.iter().any(|(_, offers)| Some(dimension(offers)) != first) {
        table.wrong("these lines don't offer the same kind of quantity".into());
        return None;
    }
    Some(lines)
}

fn offered(table: &Fields) -> Option<Offered> {
    let Some(item) = table.get("one_of") else { return range(table).map(Offered::Range) };
    let names = item.texts()?;
    if names.is_empty() {
        item.wrong("a choice has at least one name");
    }
    for (place, name) in names.iter().enumerate() {
        if BESIDE.contains(&name.as_str()) || !is_choice(name) {
            item.wrong(format!("`{name}` can't be the name of a choice. It has lower-case letters, digits and \"-\", and isn't `by`, `step` or `touches`"));
        }
        if names[..place].contains(name) {
            item.wrong(format!("`{name}` stands twice"));
        }
    }
    let default = table.text("default")?.to_owned();
    if !names.contains(&default) {
        table.must("default")?.wrong(format!("`{default}` isn't one of the names"));
    }
    Some(Offered::OneOf { names, default })
}

fn is_choice(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn range(table: &Fields) -> Option<Range> {
    let [step, min, max, default] = ["step", "min", "max", "default"].map(|key| table.must(key));
    let (step, min, max, default) = (step?, min?, max?, default?);
    let size = step.number().filter(|size| {
        let above = !size.negative;
        if !above {
            step.wrong("a step is more than 0");
        }
        above
    })?;
    let size = step.or_wrong(Step::read(&size.written.to_string()).map_err(|wrong| wrong.why))?;
    let (low, high) = (count(min, &size), count(max, &size));
    let sized = default.is_text() && default.text() == Some("auto");
    let starts = if sized { None } else { Some(count(default, &size)) };
    let (low, high) = (low?, high?);
    if low >= high {
        max.wrong("the high end lies above the low end");
    }
    let starts = match starts {
        Some(starts) => Some(starts?),
        None => None,
    };
    if starts.is_some_and(|starts| starts < low || starts > high) {
        default.wrong("the default lies outside the range");
    }
    // A block writes its values in the unit of the low end (docs/tech/06, section 7.2).
    let unit = min.number()?.written.unit;
    Some(Range { step: size.in_unit(unit.as_deref()), min: low, max: high, default: starts })
}

/// A number as a whole number of steps.
pub fn count(item: &Item, step: &Step) -> Option<i64> {
    let Number { negative, written } = item.number()?;
    let (_, is) = item.or_wrong(written.si().map_err(|wrong| wrong.why))?;
    item.is_a(is, step.dimension)?;
    let Some(count) = step.count(&written) else {
        item.wrong(format!("{written} is no whole number of steps of {}", step.size));
        return None;
    };
    Some(if negative { -count } else { count })
}

/// Compares a value with what the schema wants of it.
fn needs(item: &Item, parameter: &Parameter, schema: &Schema, among: &Content) {
    let (is, names) = (dimension(&parameter.offers), choices(&parameter.offers));
    let sized = schema.needs(&parameter.name) == Some(Needs::Wall);
    if !sized && is_auto(&parameter.offers) {
        item.wrong(format!("the simulation can't size `{}`, so its default is a number", parameter.name));
    }
    let refused = |known: &dyn Fn(&str) -> bool| names.iter().flatten().filter(|name| !known(name)).map(|name| format!("`{name}`")).collect::<Vec<_>>();
    let why = match schema.needs(&parameter.name) {
        None => return,
        Some(Needs::Number(wanted)) => (is != Some(wanted)).then(|| format!("{} wants {} here", schema.id, wanted.words())),
        Some(Needs::Wall) => (is != Some(Dimension::LENGTH)).then(|| format!("{} wants a length here", schema.id)),
        Some(Needs::OneOf(known)) if names.is_some() => {
            let refused = refused(&|name| known.contains(&name));
            (!refused.is_empty()).then(|| format!("{} doesn't know {}. It knows {}", schema.id, refused.join(", "), known.join(", ")))
        }
        Some(Needs::Material) if names.is_some() => {
            let refused = refused(&|name| among.materials.contains_key(name));
            (!refused.is_empty()).then(|| format!("the library of materials has no {}", refused.join(", ")))
        }
        Some(Needs::OneOf(_) | Needs::Material) => Some(format!("{} wants a choice here, with `one_of`", schema.id)),
    };
    why.into_iter().for_each(|why| item.wrong(why));
}

fn is_auto(offers: &Offered) -> bool {
    match offers {
        Offered::Range(range) => range.default.is_none(),
        Offered::OneOf { .. } => false,
        Offered::By { lines, .. } => lines.iter().any(|(_, offers)| is_auto(offers)),
    }
}

/// Whether what hangs on a choice has a line for each of its names and no other.
fn hangs<'a>(item: &Item, choice: &str, lines: impl Iterator<Item = &'a str>, parameters: &[Parameter]) {
    let names = parameters.iter().find(|parameter| parameter.name == choice).and_then(|parameter| choices(&parameter.offers));
    let Some(names) = names else { return item.wrong(format!("`by` names a choice of this file, and `{choice}` is none")) };
    let lines: Vec<&str> = lines.collect();
    for name in names.iter().filter(|name| !lines.contains(name)) {
        item.wrong(format!("a line for `{name}` is missing, a name of `{choice}`"));
    }
    for line in lines.iter().filter(|line| !names.contains(line)) {
        item.wrong(format!("`{choice}` has no name `{line}`"));
    }
}

/// Refuses a value that hangs on itself over any number of others.
fn loops(item: &Item, parameter: &Parameter, all: &[Parameter]) {
    let mut at = Some(parameter);
    for _ in 0..=all.len() {
        let Some(Parameter { offers: Offered::By { choice, .. }, .. }) = at else { return };
        at = all.iter().find(|parameter| parameter.name == *choice);
    }
    item.wrong(format!("`{}` hangs on itself", parameter.name));
}

/// Each with its kind of quantity.
pub fn constants(file: &Fields, schema: &Schema, parameters: &[Parameter]) -> Vec<(Constant, Dimension)> {
    let Some(table) = file.table("constants") else { return Vec::new() };
    let read = |item: &Item| {
        checked_name(item, schema);
        if parameters.iter().any(|parameter| parameter.name == item.key) {
            item.wrong_key(format!("`{}` is a value of the design already", item.key));
        }
        let table = item.table()?;
        let by = table.text("by")?.to_owned();
        let read: Vec<Option<(String, f64, Dimension)>> = table.others().map(line).collect();
        let lines: Vec<(String, f64, Dimension)> = read.into_iter().collect::<Option<_>>()?;
        hangs(item, &by, lines.iter().map(|(name, ..)| name.as_str()), parameters);
        let dimension = lines.first().map_or(Dimension::NUMBER, |(_, _, dimension)| *dimension);
        if lines.iter().any(|(_, _, is)| *is != dimension) {
            item.wrong("these lines aren't the same kind of quantity");
        }
        Some((Constant { name: item.key.clone(), by, lines: lines.into_iter().map(|(name, value, _)| (name, value)).collect() }, dimension))
    };
    table.all().filter_map(read).collect()
}

fn line(item: &Item) -> Option<(String, f64, Dimension)> {
    let Number { negative, written } = item.number()?;
    let (size, dimension) = item.or_wrong(written.si().map_err(|wrong| wrong.why))?;
    Some((item.key.clone(), if negative { -size } else { size }, dimension))
}

/// A value of a design, as a block, a draft or a Site writes it: a number that is a whole number of steps, or a name.
pub fn chosen(item: &Item, offers: &Offered) -> Option<Chosen> {
    match offers {
        Offered::Range(range) => count(item, &range.step).map(Chosen::Steps),
        Offered::OneOf { names, .. } => {
            let name = item.text()?;
            if !names.iter().any(|known| known == name) {
                item.wrong(format!("`{name}` isn't one of {}", names.join(", ")));
                return None;
            }
            Some(Chosen::Name(name.into()))
        }
        Offered::By { choice, .. } => {
            item.wrong(format!("nobody knows what this can be before `{choice}` is chosen"));
            None
        }
    }
}
