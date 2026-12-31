//! Family files, and the types of fixed works, which are written like them (docs/tech/06, section 7.1).

use std::collections::BTreeMap;

use helio_content::schema::{Schema, WORK};
use helio_content::{Block, ChannelKind, Content, Family, Status, WorkTable};
use helio_math::digest::Digest;
use helio_record::DefinitionHash;
use helio_units::Dimension;

use crate::names::{Names, Place};
use crate::tree::{Fields, Item};
use crate::{channels, parameters, shape};

/// Which of the two a file is, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Family,
    Work,
}

/// Of a text to the letter.
fn hash(text: &str) -> DefinitionHash {
    let mut d = Digest::default();
    d.text(text);
    DefinitionHash(d.finish())
}

pub fn family(file: &Fields, among: &Content, kind: Kind) -> Option<Family> {
    let schema = schema(file.must("schema")?, kind)?;
    let id = id(file.must("id")?);
    let parameters = parameters::parameters(file, schema, among);
    let constants = parameters::constants(file, schema, &parameters);
    let built = built(file);
    let names = Names { schema, parameters: &parameters, constants: &constants, built: &built };
    let shape = shape::shape(file, &names, among);
    let family = Family {
        schema: schema.id.into(),
        id: id?,
        status: status(file, kind)?,
        position: channels::position(file),
        attach: shape::attach(file, &names, &shape, among),
        detail: shape::detail(file),
        channels: channels::channels(file, &names),
        rows: channels::rows(file),
        work: if schema.is_work() { Vec::new() } else { work(file, &names) },
        shape,
        loads: Vec::new(),
        technologies: Vec::new(),
        text: file.whole().into(),
        hash: hash(file.whole()),
        constants: constants.into_iter().map(|(constant, _)| constant).collect(),
        parameters,
    };
    starts(file, &family);
    Some(family)
}

fn schema(item: &Item, kind: Kind) -> Option<&'static Schema> {
    let asked = item.text()?;
    let schema = Schema::of(asked).filter(|schema| schema.is_work() == (kind == Kind::Work));
    if schema.is_none() {
        let known: Vec<&str> = Schema::ALL.into_iter().filter(|schema| schema.is_work() == (kind == Kind::Work)).map(|schema| schema.id).collect();
        item.wrong(format!("a file with this name can't have the schema `{asked}`. There are {}", known.join(", ")));
    }
    schema
}

/// Lower-case letters, digits and `-`, beginning with a letter.
pub fn is_id(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase()) && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `base.liquid-engine`: the id of its pack and a name.
pub fn id(item: &Item) -> Option<String> {
    let id = item.text()?;
    if !id.split_once('.').is_some_and(|(pack, name)| is_id(pack) && is_id(name)) {
        item.wrong(format!("`{id}` is no id. It has the id of its pack, a dot and a name, in lower-case letters, digits and \"-\", such as `base.tank`"));
        return None;
    }
    Some(id.into())
}

/// A fixed work can do without.
fn status(file: &Fields, kind: Kind) -> Option<Status> {
    let item = if kind == Kind::Work { file.get("status") } else { Some(file.must("status")?) };
    let Some(item) = item else { return Some(Status::default()) };
    let known = [("flown", Status::Flown), ("ground-tested", Status::GroundTested), ("studied", Status::Studied), ("speculative", Status::Speculative)];
    let asked = item.text()?;
    let status = known.iter().find(|(name, _)| *name == asked);
    if status.is_none() {
        item.wrong(format!("`{asked}` isn't one of {}", known.map(|(name, _)| name).join(", ")));
    }
    status.map(|(_, status)| *status)
}

/// The names of the entries of `[work.build]`.
fn built(file: &Fields) -> Vec<String> {
    let work = file.get("work").filter(|work| work.is_table()).and_then(Item::table);
    let build = work.as_ref().and_then(|work| work.get("build")).filter(|build| build.is_table()).and_then(Item::table);
    build.iter().flat_map(|build| build.all().map(|item| item.key.clone()).collect::<Vec<_>>()).collect()
}

fn work(file: &Fields, names: &Names) -> Vec<WorkTable> {
    let Some(table) = file.table("work") else { return Vec::new() };
    table.all().filter_map(|item| hours(item, names)).collect()
}

fn hours(item: &Item, names: &Names) -> Option<WorkTable> {
    let name = item.key.as_str();
    if !WORK.contains(&name) {
        item.wrong_key(format!("no work is called `{name}`. There are {}", WORK.join(", ")));
        return None;
    }
    let entry = |item: &Item| {
        // Hours of building belong to a subsystem, or to putting the whole together.
        if name == "build" && item.key != "assembly" && !names.schema.subsystems.contains(&item.key.as_str()) {
            item.wrong_key(format!("`{}` is no subsystem of {}. Beside those there is `assembly`", item.key, names.schema.id));
        }
        let of_a_unit = format!("build_{}", item.key);
        if name == "build" && (names.parameters.iter().any(|parameter| parameter.name == of_a_unit) || names.constants.iter().any(|(it, _)| it.name == of_a_unit)) {
            item.wrong_key(format!("`{of_a_unit}` means these hours, so no value and no constant can have this name"));
        }
        let expression = item.expression()?;
        names.check(item, &expression, Dimension::TIME, Place::Work(name))?;
        Some((item.key.clone(), expression))
    };
    let entries: Vec<_> = item.table()?.all().map(entry).collect();
    Some(WorkTable { name: name.into(), entries: entries.into_iter().collect::<Option<_>>()? })
}

/// Whether each setting starts between its ends in a design at the defaults.
fn starts(file: &Fields, family: &Family) {
    let block = Block { values: family.filled(&BTreeMap::new()), ..Block::default() };
    let Some(table) = file.table("channels") else { return };
    for item in table.all() {
        let Some(ChannelKind::Setting { .. }) = family.channel(&item.key).map(|channel| &channel.kind) else { continue };
        // A number that the simulation sizes isn't known here.
        let (ends, starts) = (family.scale(&block, &item.key), family.starts(&block, &item.key));
        if ends.is_some_and(|[low, high]| low >= high) {
            item.wrong("in a design at the defaults the high end doesn't lie above the low end");
        } else if ends.zip(starts).is_some_and(|([low, high], starts)| starts < low || starts > high) {
            item.wrong("in a design at the defaults this doesn't start between its ends");
        }
    }
}
