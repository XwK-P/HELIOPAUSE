//! Compares a family with the tables that describe it: what it offers, its channels, its work and its shape.

use std::collections::BTreeSet;

use conformance_stand::doc::{Page, Table, code, name};
use conformance_stand::found::Found;
use conformance_stand::measure::{Measure, range, same};
use helio_content::{Channel, ChannelKind, Content, Family, Instrument, Offered, Range, Sensors};
use helio_units::{Address, Dimension, Expression, Step};

/// What a cell under "Touches" or "Subsystem" says.
fn touched(cell: &str) -> Vec<String> {
    cell.split(',').map(|name| name.trim().to_owned()).collect()
}

/// Every name that the player reads stands in the text pack, under the group, the id of the family and the id of the thing.
pub fn shown_as(found: &mut Found, content: &Content, group: &str, family: &Family, id: &str, words: &str) {
    let key = format!("{group}.{}.{id}", family.id);
    found.same(&format!("the text {key}"), &content.texts.words.get(&key).map(String::as_str), &Some(words));
}

pub fn touches(found: &mut Found, family: &Family, id: &str, cell: &str, subsystems: &[&str]) {
    let Some(parameter) = family.parameter(id) else { return };
    let all = || subsystems.iter().map(|name| (*name).to_owned()).collect();
    let is: BTreeSet<String> = parameter.touches.as_ref().map_or_else(all, |names| names.iter().cloned().collect());
    let should: BTreeSet<String> = if cell == "all" { all() } else { touched(cell).into_iter().collect() };
    found.same(&format!("what {id} touches"), &is, &should);
}

/// A row of a table of choices: `Names at the Stand (default first)`.
pub fn choice(found: &mut Found, offers: Option<&Offered>, id: &str, names: &[String]) {
    match offers {
        Some(Offered::OneOf { names: are, default }) => {
            found.same(&format!("the names of {id}"), are, &names.to_vec());
            found.same(&format!("the default of {id}"), default, &names[0]);
        }
        other => found.note(format!("{id} should be a choice and is {other:?}")),
    }
}

/// How finely something can be set, against the cell under "Step".
fn step(found: &mut Found, id: &str, is: &Step, should: Measure) {
    found.same(&format!("the step of {id}"), &Measure::written(&is.size), &Some(should));
    found.same(&format!("the dimension of the step of {id}"), &is.dimension, &should.dimension);
}

/// A number: its range such as `3 to 400 bar`, its step, and its default, which may be `auto`.
pub fn number(found: &mut Found, offers: Option<&Offered>, id: &str, [span, by, default]: [&str; 3]) {
    let Some(Offered::Range(Range { step: is, min, max, default: starts })) = offers else {
        found.note(format!("{id} should be a number and is {offers:?}"));
        return;
    };
    let size = Measure::read(by);
    step(found, id, is, size);
    let count = |measure: Measure| measure.si.over(size.si).unwrap_or_else(|| panic!("{id}: {span} isn't in whole steps of {by}"));
    let [low, high] = range(span);
    found.same(&format!("the low end of {id}, in steps"), min, &count(low));
    found.same(&format!("the high end of {id}, in steps"), max, &count(high));
    let wanted = (default != "`auto`").then(|| count(Measure::read(default)));
    found.same(&format!("the default of {id}, in steps"), starts, &wanted);
}

/// Whether an address is this one name.
fn is_named(address: &Address, name: &str) -> bool {
    matches!(&address.0[..], [segment] if segment.index.is_none() && segment.name == name)
}

/// Whether an expression gives what it should for every one of these values of the thing that it may name, and in the right kind of
/// quantity. The thing that it names is of the same kind.
pub fn gives(expression: &Expression, dimension: Dimension, of: &str, pairs: &[(f64, f64)]) -> bool {
    let right = |(given, wanted): &(f64, f64)| expression.value(&|address| is_named(address, of).then_some(*given)).is_ok_and(|is| same(is, *wanted));
    expression.dimension(&|address| is_named(address, of).then_some(dimension)) == Ok(dimension) && pairs.iter().all(right)
}

/// A constant such as `900 K`, or a share of one figure such as ``1.25 × `chamber_pressure` ``. `1.25 × figure` is of the figure
/// that has the name of the channel.
fn full_scale(cell: &str, channel: &str) -> (String, Vec<(f64, f64)>) {
    match cell.split_once(" × ") {
        Some((factor, of)) => {
            let factor = Measure::read(factor).number();
            let of = code(of).first().cloned().unwrap_or_else(|| channel.to_owned());
            (of, [1.0, 3.0e5, 7.25e6].iter().map(|given| (*given, factor * given)).collect())
        }
        None => (String::new(), vec![(0.0, Measure::read(cell).number())]),
    }
}

/// The kind of quantity that a kind of instrument measures.
fn measured(instrument: Instrument) -> Dimension {
    let name = instrument.dimension();
    Dimension::NAMED.iter().find(|(id, _)| *id == name).unwrap_or_else(|| panic!("{} measures {name:?}, and that is no kind of quantity", instrument.id())).1
}

/// Every pressure is shown in bar but that of the air (docs/tech/06, section 7.1).
fn shown_in(id: &str, instrument: Instrument) -> &'static str {
    if id == "outside_pressure" { "kPa" } else { instrument.shown_in() }
}

/// A row of a table of readings.
pub struct Reading {
    pub kind: String,
    pub full_scale: String,
    pub sensors: Sensors,
    pub needs_power: bool,
    pub critical: bool,
}

pub fn reading(found: &mut Found, channel: Option<&Channel>, id: &str, row: &Reading) {
    let Some(channel) = channel else { return found.note(format!("the reading {id} is missing")) };
    let ChannelKind::Measured { instrument, full_scale: scale, sensors, needs_power, shown_in: unit } = &channel.kind else {
        return found.note(format!("{id} should be a reading and is {:?}", channel.kind));
    };
    found.same(&format!("the type of {id}"), &format!("measure.{}", instrument.id()), &row.kind);
    found.same(&format!("the sensors of {id}"), sensors, &Some(row.sensors));
    found.same(&format!("whether {id} needs power"), needs_power, &row.needs_power);
    let (of, pairs) = full_scale(&row.full_scale, id);
    let right = scale.as_ref().is_some_and(|scale| gives(scale, measured(*instrument), &of, &pairs));
    let named = if of.is_empty() { String::new() } else { format!(", where the figure is named {of}") };
    found.holds(right, || {
        format!("the full scale of {id} is {scale:?} and should be {}{named}, a quantity of the kind {}", row.full_scale, instrument.dimension())
    });
    let unit = unit.as_deref().unwrap_or(instrument.shown_in());
    found.same(&format!("the unit in which {id} is shown"), &unit, &shown_in(id, *instrument));
    always(found, channel, id, row.critical);
}

/// What every channel has: whether it is always on the Console, and that no design goes without it.
fn always(found: &mut Found, channel: &Channel, id: &str, critical: bool) {
    found.same(&format!("whether {id} is always on the Console"), &channel.critical, &critical);
    found.holds(channel.only_if.is_none(), || format!("{id} is only there if {:?}, and no table says so", channel.only_if));
}

/// Where a setting ends or starts: a number, or something worked out from the relief pressure as the pairs say.
pub enum End {
    At(Measure),
    Of(&'static str, Dimension, Vec<(f64, f64)>),
    Nowhere,
}

fn end(found: &mut Found, what: &str, is: Option<&Expression>, should: &End) {
    let right = match (is, should) {
        (Some(is), End::At(measure)) => gives(is, measure.dimension, "", &[(0.0, measure.number())]),
        (Some(is), End::Of(name, dimension, pairs)) => gives(is, *dimension, name, pairs),
        (None, End::Nowhere) => true,
        _ => false,
    };
    found.holds(right, || format!("{what} is {is:?}, and the table says otherwise"));
}

pub enum Control {
    Guarded,
    Switch(Vec<String>, String),
    Setting([End; 3], Measure),
}

pub fn control(found: &mut Found, channel: Option<&Channel>, id: &str, should: &Control, critical: bool) {
    let Some(channel) = channel else { return found.note(format!("the control {id} is missing")) };
    match (&channel.kind, should) {
        (ChannelKind::Guarded { .. }, Control::Guarded) => {}
        (ChannelKind::Switch { states, default, .. }, Control::Switch(names, starts)) => {
            found.same(&format!("the states of {id}"), states, names);
            found.same(&format!("where {id} starts"), default, starts);
        }
        (ChannelKind::Setting { min, max, step: by, default, .. }, Control::Setting([low, high, starts], size)) => {
            step(found, id, by, *size);
            end(found, &format!("the low end of {id}"), Some(min), low);
            end(found, &format!("the high end of {id}"), Some(max), high);
            end(found, &format!("the default of {id}"), default.as_ref(), starts);
        }
        (other, _) => found.note(format!("{id} is {other:?}, and the table says otherwise")),
    }
    always(found, channel, id, critical);
}

/// A row of a table of controls, as far as its cells say it in the same way everywhere.
pub fn control_of(kind: &str, span: &str, by: &str, default: &str) -> Control {
    match kind {
        "`command.guarded`" => Control::Guarded,
        "`command.switch`" => Control::Switch(code(span), name(default)),
        "`command.setting`" => {
            let [low, high] = range(span);
            Control::Setting([End::At(low), End::At(high), End::At(Measure::read(default))], Measure::read(by))
        }
        other => panic!("the table has a control of the type {other}, which this test doesn't know"),
    }
}

pub fn regimes(found: &mut Found, family: &Family, id: &str, should: &[&str]) {
    let Some(channel) = family.channel(id) else { return };
    let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<String>>();
    let is = channel.regimes.iter().cloned().collect::<BTreeSet<String>>();
    found.same(&format!("where {id} works"), &is, &set(should));
}

/// The names of the entries of work, table by table, against a block of TOML in the document.
pub fn work(found: &mut Found, family: &Family, block: &toml::Table) {
    let tables = block["work"].as_table().expect("the document has [work.…]");
    for (name, entries) in tables {
        let should: Vec<String> = entries.as_table().expect("entries of work are a table").keys().cloned().collect();
        let is: Vec<String> =
            family.work.iter().filter(|table| table.name == *name).flat_map(|table| table.entries.iter().map(|(entry, _)| entry.clone())).collect();
        found.same_names(&format!("[work.{name}]"), &is, &should);
    }
}

/// The metal, or the choice that names one. In a file a choice has a "=" before it (docs/tech/06, section 2), and the game may keep it.
pub fn named(material: &str) -> &str {
    material.trim_start_matches('=').trim()
}

/// The parts of the shape, their subsystems and what they are made of. A file may have more parts than the table.
pub fn shape(found: &mut Found, family: &Family, table: &Table) {
    let [subsystem, metal] = [table.column("Subsystem"), table.column("Metal")];
    for row in &table.rows {
        let id = name(&row[0]);
        let Some(part) = family.shape.iter().find(|part| part.name == id) else {
            found.note(format!("the shape has no part {id}"));
            continue;
        };
        found.same(&format!("the subsystem of {id}"), &part.subsystem.as_deref(), &Some(row[subsystem].as_str()));
        let metals: BTreeSet<&str> = part.pieces.iter().map(|piece| named(&piece.material)).collect();
        found.same(&format!("what {id} is made of"), &metals, &BTreeSet::from([name(&row[metal]).as_str()]));
    }
}

pub fn attach(found: &mut Found, family: &Family, points: &[(&str, &str)]) {
    let sorted = |mut list: Vec<(String, String)>| {
        list.sort();
        list
    };
    let is = family.attach.iter().map(|point| (point.id.clone(), point.kind.clone())).collect();
    let should = points.iter().map(|(id, kind)| ((*id).to_owned(), (*kind).to_owned())).collect();
    found.same("the points to attach to", &sorted(is), &sorted(should));
    for point in &family.attach {
        found.holds(point.only_if.is_none(), || format!("{} is only there if {:?}, and no table says so", point.id, point.only_if));
    }
}

/// The family, its schema, its status and its file, as the head of its document says them.
pub fn head(found: &mut Found, content: &Content, family: &Family, page: &Page, [id, schema, file]: [&str; 3]) {
    let text = page.text();
    let said = text.lines().find(|line| line.starts_with("Family `")).expect("the document has a line that begins with Family");
    let status = said.split("Status: `").nth(1).and_then(|rest| rest.split('`').next()).expect("the document says the status");
    found.same("the start of the document", &code(said)[..3].to_vec(), &vec![id.to_owned(), schema.to_owned(), format!("packs/base/{file}")]);
    found.same("the id", &family.id.as_str(), &id);
    found.same("the schema", &family.schema.as_str(), &schema);
    found.same("the status", &format!("{:?}", family.status).to_lowercase(), &status.to_owned());
    is_the_file(found, content, family, file);
}

/// That what the game holds is what stands in the file with this name.
fn is_the_file(found: &mut Found, content: &Content, family: &Family, file: &str) {
    found.same(&format!("the text of {file}"), &&*family.text, &conformance_stand::pack::file(file).as_str());
    match helio_content_load::family(&family.text, file, content) {
        Ok(read) => found.holds(read == *family, || format!("{file} read by itself gives another family")),
        Err(problems) => found.note(conformance_stand::pack::listed(&problems)),
    }
}
