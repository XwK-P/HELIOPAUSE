//! Blocks, drafts and vehicles (docs/tech/06, section 7.2).

use std::collections::BTreeMap;

use helio_content::schema::{Alone, Needs, Schema};
use helio_content::{Block, ChannelKind, Chosen, Content, Draft, DraftPart, Family, Joint, Offered, OpenPart, Point, Solve, Vehicle};
use helio_shape::console::{Changes, Moved, Wording};
use helio_units::{Dimension, Expression};

use crate::family::id;
use crate::parameters::chosen;
use crate::tree::{Fields, Item};

const BLOCK: &str = "block/1";
const VEHICLE: &str = "vehicle/1";

/// How each kind of wording stands in a file.
pub const WORDINGS: [(&str, Wording); 3] = [("plain", Wording::Plain), ("working", Wording::Working), ("raw", Wording::Raw)];

/// Whether a file is finished and has everything, or says only what the player has set.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Finished {
    Yes,
    No,
}

pub fn schema(file: &Fields, wanted: &str) -> Option<()> {
    let item = file.must("schema")?;
    let is = item.text()?;
    if is != wanted {
        item.wrong(format!("here `{wanted}` is wanted, and this is `{is}`"));
        return None;
    }
    Some(())
}

pub fn block(file: &Fields, among: &Content) -> Option<Block> {
    schema(file, BLOCK)?;
    built(file, among)
}

fn family<'c>(file: &Fields, among: &'c Content) -> Option<&'c Family> {
    let item = file.must("family")?;
    let name = item.text()?;
    let family = among.families.get(name);
    if family.is_none() {
        item.wrong(format!("there is no family `{name}`"));
    }
    family.map(|family| &**family)
}

/// The tables of a finished block.
fn built(file: &Fields, among: &Content) -> Option<Block> {
    let family = family(file, among)?;
    let id = file.get("id").map(id);
    let table = file.must("values").and_then(Item::table);
    let mut block = Block { family: family.id.clone(), values: values(&table?, family, Finished::Yes), ..Block::default() };
    let table = file.table("sensors");
    block.sensors = sensors(table.as_ref(), family, Some(&block));
    if family.channels_of(&block).iter().any(|channel| fitted(&channel.kind).is_some()) && table.is_none() {
        file.missing("sensors");
    }
    for given in file.table("given").iter().flat_map(Fields::all) {
        given.wrong_key(format!("a block of `{}` keeps nothing that its vehicle gave it", family.schema));
    }
    block.id = match id {
        Some(id) => Some(id?),
        None => None,
    };
    Some(block)
}

/// A value for everything that the family offers.
pub fn all_values(table: &Fields, family: &Family) -> BTreeMap<String, Chosen> {
    values(table, family, Finished::Yes)
}

/// The values that stand in a table.
fn values(table: &Fields, family: &Family, finished: Finished) -> BTreeMap<String, Chosen> {
    let mut set = BTreeMap::new();
    let mut open: Vec<&str> = family.parameters.iter().map(|parameter| parameter.name.as_str()).collect();
    while !open.is_empty() {
        // One that hangs on a choice can only be read when that choice is.
        let waits = |name: &str| matches!(family.parameter(name).map(|it| &it.offers), Some(Offered::By { choice, .. }) if open.contains(&choice.as_str()));
        let (later, now): (Vec<&str>, Vec<&str>) = open.iter().partition(|name| waits(name));
        for name in now {
            match table.get(name) {
                Some(item) => set.extend(value(item, family, &set, finished).map(|chosen| (name.to_owned(), chosen))),
                None if finished == Finished::Yes => table.missing(name),
                None => {}
            }
        }
        open = later;
    }
    for item in table.others() {
        item.wrong_key(format!("`{}` has no value `{}`", family.id, item.key));
    }
    set
}

fn value(item: &Item, family: &Family, set: &BTreeMap<String, Chosen>, finished: Finished) -> Option<Chosen> {
    let filled = family.filled(set);
    let Some(offers) = family.offers(&item.key, &filled) else {
        item.wrong("this hangs on a choice that is wrong itself");
        return None;
    };
    let chosen = chosen(item, offers)?;
    // A draft may go past the end of a range. Then the Bench says so (docs/design/articles/03, section 3.7).
    if let (Finished::Yes, Offered::Range(range), Chosen::Steps(count)) = (finished, offers, &chosen)
        && !(range.min..=range.max).contains(count)
    {
        item.wrong(format!("this lies outside {} to {}", range.step.written(range.min, None), range.step.written(range.max, None)));
        return None;
    }
    Some(chosen)
}

fn fitted(kind: &ChannelKind) -> Option<helio_content::Sensors> {
    match kind {
        ChannelKind::Measured { sensors, .. } => sensors.filter(|sensors| sensors.max > 0),
        _ => None,
    }
}

/// How many sensors each channel has. A finished block says it for all channels that it has.
fn sensors(table: Option<&Fields>, family: &Family, block: Option<&Block>) -> BTreeMap<String, u8> {
    let channels = block.map_or_else(|| family.channels.iter().collect(), |block| family.channels_of(block));
    let mut counts = BTreeMap::new();
    let Some(table) = table else { return counts };
    for channel in channels {
        let Some(sensors) = fitted(&channel.kind) else { continue };
        let Some(item) = table.get(&channel.name) else {
            if block.is_some() {
                table.missing(&channel.name);
            }
            continue;
        };
        let Some(count) = item.whole::<u8>() else { continue };
        if !(sensors.min..=sensors.max).contains(&count) {
            item.wrong(format!("{} to {} can be fitted", sensors.min, sensors.max));
        }
        counts.insert(channel.name.clone(), count);
    }
    for item in table.others() {
        item.wrong_key(format!("this design has no channel `{}` to which sensors can be fitted", item.key));
    }
    counts
}

/// What the player is drawing: one part alone, or an assembly.
pub fn draft(file: &Fields, among: &Content) -> Option<Draft> {
    let item = file.must("schema")?;
    let is = item.text()?;
    let mut draft = Draft::default();
    match is {
        BLOCK => draft.parts.push((String::new(), part(file, among)?)),
        VEHICLE => {
            let table = file.must("parts").and_then(Item::table)?;
            draft.parts = table.all().filter_map(|item| Some((item.key.clone(), held(item, among)?))).collect();
            let parts: Vec<(&str, Option<&Family>)> = draft.parts.iter().map(|(name, part)| (name.as_str(), of(part, among))).collect();
            draft.joints = joints(file, &parts);
            draft.solve = solves(file.table("solve").as_ref(), &|key| {
                let (part, value) = key.split_once('.')?;
                let family = parts.iter().find(|(name, _)| *name == part)?.1?;
                Some((Some(part.to_owned()), schema_of(family)?, value.to_owned()))
            });
            no_values(file);
        }
        _ => item.wrong(format!("a draft has the schema `{BLOCK}` or `{VEHICLE}`")),
    }
    draft.console = file.table("console").map(|table| console(&table)).unwrap_or_default();
    Some(draft)
}

fn schema_of(family: &Family) -> Option<&'static Schema> {
    Schema::of(&family.schema)
}

/// The kind of part. Nothing for one that names another draft.
fn of<'c>(part: &DraftPart, among: &'c Content) -> Option<&'c Family> {
    let family = match part {
        DraftPart::Built(block) => &block.family,
        DraftPart::Open(open) => &open.family,
        DraftPart::Draft(_) => return None,
    };
    among.families.get(family).map(|family| &**family)
}

/// The id of a block, or a table with a whole one or with the number of another draft.
fn held(item: &Item, among: &Content) -> Option<DraftPart> {
    if item.is_text() {
        let block = item.text().and_then(|id| among.blocks.get(id));
        if block.is_none() {
            item.wrong("there is no such block");
        }
        return Some(DraftPart::Built((**block?).clone()));
    }
    let table = item.table()?;
    let part = match table.get("draft") {
        Some(number) => number.whole().map(DraftPart::Draft),
        None => part(&table, among),
    };
    table.unknown();
    part
}

/// `built = true` marks a block that never changes, and then nothing may be missing.
fn part(file: &Fields, among: &Content) -> Option<DraftPart> {
    if file.yes("built", false) {
        return built(file, among).map(DraftPart::Built);
    }
    let family = family(file, among)?;
    let schema = schema_of(family)?;
    Some(DraftPart::Open(OpenPart {
        family: family.id.clone(),
        values: file.table("values").map(|table| values(&table, family, Finished::No)).unwrap_or_default(),
        sensors: sensors(file.table("sensors").as_ref(), family, None),
        solve: solves(file.table("solve").as_ref(), &|key| Some((None, schema, key.to_owned()))),
    }))
}

/// What is solved for: the part if several are there, the schema of its family and the value.
type Solved = (Option<String>, &'static Schema, String);

fn solves(table: Option<&Fields>, of: &dyn Fn(&str) -> Option<Solved>) -> BTreeMap<String, Solve> {
    let one = |item: &Item| {
        let Some((part, schema, value)) = of(&item.key) else {
            item.wrong_key(format!("nothing here is called `{}`", item.key));
            return None;
        };
        let text = item.text()?;
        if text == "auto" {
            if part.is_some() || schema.needs(&value) != Some(Needs::Wall) {
                item.wrong(format!("the simulation can't size `{}`", item.key));
            }
            return Some((item.key.clone(), Solve::Auto));
        }
        Some((item.key.clone(), item.or_wrong(holds(text, part.as_deref(), schema, &value))?))
    };
    table.iter().flat_map(|table| table.all().filter_map(one).collect::<Vec<_>>()).collect()
}

/// `thrust = 230 kN`.
fn holds(text: &str, part: Option<&str>, schema: &Schema, value: &str) -> Result<Solve, String> {
    let example = "this is \"auto\", or a result and what it should be, such as \"thrust = 230 kN\"";
    let (figure, result) = text.split_once('=').map(|(figure, result)| (figure.trim(), result.trim())).ok_or(example)?;
    let (alone, name) = match part {
        Some(part) => (Alone::No, figure.strip_prefix(part).and_then(|rest| rest.strip_prefix('.')).unwrap_or(figure)),
        None => (Alone::Yes, figure),
    };
    let wanted = schema.solves(value, name, alone).ok_or_else(|| format!("`{value}` can't be solved for `{figure}`"))?;
    let Ok(Expression::Measure(written)) = Expression::read(result) else { return Err(example.into()) };
    let (size, is) = written.si().map_err(|wrong| wrong.why)?;
    if is != wanted {
        return Err(format!("`{figure}` is {}, and this is {}", wanted.words(), is.words()));
    }
    Ok(Solve::Holds { figure: figure.into(), value: size })
}

/// `vehicle/1` has no values of its own before the first vehicle that flies.
fn no_values(file: &Fields) {
    for item in file.table("values").iter().flat_map(Fields::all) {
        item.wrong_key(format!("{VEHICLE} has no value `{}`", item.key));
    }
}

/// The attachment points that are joined. Each is used once, and both are of one kind. A part has no family here if only the campaign knows it.
fn joints(file: &Fields, parts: &[(&str, Option<&Family>)]) -> Vec<Joint> {
    let mut used: Vec<Point> = Vec::new();
    let mut joints = Vec::new();
    for item in file.get("joints").and_then(Item::list).unwrap_or_default() {
        let Some(table) = item.table() else { continue };
        let ends = ["from", "to"].map(|key| table.must(key).and_then(|item| point(item, parts, &mut used)));
        let height = table.get("height").and_then(|item| item.si(Dimension::LENGTH));
        table.unknown();
        let [Some((from, one)), Some((to, other))] = ends else { continue };
        if let (Some(one), Some(other)) = (one, other)
            && one != other
        {
            item.wrong(format!("a point of the kind `{one}` doesn't go with one of the kind `{other}`"));
        }
        joints.push(Joint { from, to, height });
    }
    joints
}

/// `oxygen.outlet`, and the kind of that point if the family of its part is known.
fn point<'c>(item: &Item, parts: &[(&str, Option<&'c Family>)], used: &mut Vec<Point>) -> Option<(Point, Option<&'c str>)> {
    let Some((name, attach)) = item.text()?.split_once('.') else {
        item.wrong("a point is a part and the name of one of its points, such as \"oxygen.outlet\"");
        return None;
    };
    let Some((_, family)) = parts.iter().find(|(part, _)| *part == name) else {
        item.wrong(format!("there is no part `{name}`"));
        return None;
    };
    let point = Point { part: name.into(), attach: attach.into() };
    if used.contains(&point) {
        item.wrong("this point is joined already");
    }
    used.push(point.clone());
    let Some(family) = family else { return Some((point, None)) };
    let kind = family.attach.iter().find(|point| point.id == attach).map(|point| point.kind.as_str());
    if kind.is_none() {
        item.wrong(format!("`{name}` has no point `{attach}`"));
    }
    Some((point, kind))
}

/// An assembly that comes with a pack.
pub fn vehicle(file: &Fields, among: &Content) -> Option<Vehicle> {
    schema(file, VEHICLE)?;
    let id = id(file.must("id")?);
    let table = file.must("parts").and_then(Item::table)?;
    let part = |item: &Item| {
        let id = item.text()?;
        if !among.blocks.contains_key(id) && !among.vehicles.contains_key(id) {
            item.wrong(format!("there is no block or vehicle `{id}`"));
        }
        Some((item.key.clone(), id.to_owned()))
    };
    let parts: Vec<(String, String)> = table.all().filter_map(part).collect();
    let family = |id: &str| among.families.get(&among.blocks.get(id)?.family).map(|family| &**family);
    let of: Vec<(&str, Option<&Family>)> = parts.iter().map(|(name, id)| (name.as_str(), family(id))).collect();
    let joints = joints(file, &of);
    no_values(file);
    let console = file.table("console").map(|table| console(&table)).unwrap_or_default();
    Some(Vehicle { id: id?, joints, values: BTreeMap::new(), console, parts })
}

/// What the player has changed on the Console (docs/design/procedures/05, section 5.8).
fn console(table: &Fields) -> Changes {
    let list = |key: &str| table.get(key).and_then(Item::list).unwrap_or_default();
    let changes = Changes {
        strips: table.get("strips").and_then(Item::texts),
        folded: list("bank").iter().filter_map(bank).collect(),
        instruments: list("instrument").iter().filter_map(instrument).collect(),
    };
    table.unknown();
    changes
}

fn bank(item: &Item) -> Option<(String, bool)> {
    let table = item.table()?;
    let folded = (table.text("id")?.to_owned(), table.must("folded")?.yes()?);
    table.unknown();
    Some(folded)
}

fn instrument(item: &Item) -> Option<Moved> {
    let table = item.table()?;
    let wording = table.get("wording").and_then(|item| {
        let asked = item.text()?;
        let known = WORDINGS.iter().find(|(name, _)| *name == asked);
        if known.is_none() {
            item.wrong(format!("`{asked}` isn't one of {}", WORDINGS.map(|(name, _)| name).join(", ")));
        }
        known.map(|(_, wording)| *wording)
    });
    let moved = Moved {
        channel: table.text("channel")?.into(),
        bank: table.maybe_text("bank"),
        row: table.get("row").and_then(Item::whole),
        place: table.get("place").and_then(Item::whole),
        away: table.get("away").and_then(Item::yes),
        wording,
    };
    table.unknown();
    Some(moved)
}
