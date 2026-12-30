//! BEN-04 for the test stand and the two Sites of docs/design/articles/05, section 5.3.

use std::collections::{BTreeMap, BTreeSet};

use conformance_register::report;
use conformance_stand::doc::{Page, Table, code};
use conformance_stand::found::Found;
use conformance_stand::measure::{Measure, same};
use conformance_stand::pack::{base, file};
use helio_content::{Chosen, Content, Family, Offered, Sensors, Site};

use crate::family::{self, Control, End, Reading};

const FIRING: &str = "docs/design/articles/05-a-firing.md";
/// Written with a fence of its own, since a unit in a file is `deg` and the game keeps radians.
const DEGREE: f64 = std::f64::consts::PI / 180.0;

fn chapter() -> Page {
    Page::read(FIRING).section("## 5.3 ")
}

fn stand(content: &Content) -> &Family {
    content.works.get("base.test-stand").expect("the pack has the work base.test-stand")
}

/// A cell that belongs to several names has a part for each, or one for all of them.
fn parts(cell: &str, count: usize) -> Vec<String> {
    let parts: Vec<&str> = cell.split(", ").collect();
    let capital = |text: &str| text.chars().take(1).flat_map(char::to_uppercase).chain(text.chars().skip(1)).collect::<String>();
    match parts.len() {
        _ if count == 1 => vec![cell.to_owned()],
        some if some == count => parts.iter().map(|part| capital(part)).collect(),
        _ => vec![cell.to_owned(); count],
    }
}

/// Each id of a table with the cells of its row.
fn split(table: &Table) -> Vec<(String, Vec<String>)> {
    let one = |row: &Vec<String>| {
        let ids = code(&row[0]);
        let cells: Vec<Vec<String>> = row.iter().map(|cell| parts(cell, ids.len())).collect();
        ids.into_iter().enumerate().map(move |(n, id)| (id, cells.iter().map(|parts| parts[n].clone()).collect())).collect::<Vec<_>>()
    };
    table.rows.iter().flat_map(one).collect()
}

fn ids(table: &Table) -> Vec<String> {
    split(table).into_iter().map(|(id, _)| id).collect()
}

#[test]
fn the_stand_offers_what_its_table_says() {
    let (content, page) = (base(), chapter());
    let stand = stand(content);
    let mut found = Found::about("the stand");
    found.same("the schema", &stand.schema.as_str(), &"work.test-stand/1");
    found.same("the id", &stand.id.as_str(), &"base.test-stand");
    found.same("the text of its file", &&*stand.text, &file("sites/stand/test-stand.work.toml").as_str());
    family::attach(&mut found, stand, &[("engine_frame", "thrust"), ("saddle_1", "tank"), ("saddle_2", "tank")]);
    report("BEN-04", "stand: id, schema, file and points to attach to that aren't those of 5.3", found.count());

    let table = page.table("Value");
    let [shown, span, by, first] = ["Shown as", "Range", "Step", "The first stand"].map(|head| table.column(head));
    let mut found = Found::about("the stand's values");
    for (id, cells) in split(&table) {
        family::number(&mut found, stand.parameter(&id).map(|p| &p.offers), &id, [&cells[span], &cells[by], &cells[first]]);
        family::shown_as(&mut found, content, "value", stand, &id, &cells[shown]);
    }
    report("BEN-04", "stand: differences from the values of 5.3", found.count());

    let mut found = Found::about("the stand");
    let are: Vec<String> = stand.parameters.iter().map(|parameter| parameter.name.clone()).collect();
    found.same_names("values", &are, &ids(&table));
    let are: Vec<String> = stand.channels.iter().map(|channel| channel.name.clone()).collect();
    found.same_names("channels", &are, &[ids(&page.table("Control")), ids(&page.table("Reading"))].concat());
    // "Without subsystems and without work."
    found.holds(stand.work.is_empty(), || format!("the stand has work of its own: {:?}", stand.work));
    found.holds(stand.shape.iter().all(|part| part.subsystem.is_none()), || "a part of the stand's shape has a subsystem".into());
    found.holds(stand.parameters.iter().all(|parameter| parameter.touches.is_none()), || "a value of the stand touches a subsystem".into());
    report("BEN-04", "stand: values, channels, work and subsystems that only the file or only the document has", found.count());
}

/// The two loads have a range in the file and no default, because that is the capacity of the tank that stands there.
fn load(span: &str, starts: &str) -> Control {
    if !span.starts_with("0 to 5,000,000 kg in steps of 1 kg") || starts != "that `capacity`, rounded down to a whole step" {
        panic!("5.3 has another range or default for the loads, and this test doesn't read it");
    }
    Control::Setting([End::At(Measure::read("0 kg")), End::At(Measure::read("5000000 kg")), End::Nowhere], Measure::read("1 kg"))
}

#[test]
fn the_stand_has_the_channels_of_its_tables() {
    let (content, page) = (base(), chapter());
    let stand = stand(content);
    let table = page.table("Control");
    let [shown, kind, span, starts, always] = ["Shown as", "Type", "States or range", "Starts at", "Always"].map(|head| table.column(head));
    let mut found = Found::about("the stand's controls");
    for (id, cells) in table_of_controls(&table) {
        let should =
            if id.ends_with("_load") { load(&cells[span], &cells[starts]) } else { family::control_of(&cells[kind], &cells[span], "", &cells[starts]) };
        family::control(&mut found, stand.channel(&id), &id, &should, cells[always] == "yes");
        family::shown_as(&mut found, content, "channel", stand, &id, &cells[shown]);
        family::regimes(&mut found, stand, &id, &["live", "coast", "campaign"]);
    }
    report("BEN-04", "stand: differences from the controls of 5.3", found.count());

    let table = page.table("Reading");
    let [kind, shown, scale, sensors, power] = ["Type", "Shown as", "Full scale", "Sensors", "Power"].map(|head| table.column(head));
    let mut found = Found::about("the stand's readings");
    for (id, cells) in split(&table) {
        let count = cells[sensors].parse().expect("a number of sensors");
        let words = cells[shown].trim_end_matches(", always on the Console");
        let should = Reading {
            kind: code(&cells[kind]).concat(),
            full_scale: cells[scale].clone(),
            sensors: Sensors { min: count, max: count, default: count },
            needs_power: cells[power] == "yes",
            critical: words != cells[shown],
        };
        family::reading(&mut found, stand.channel(&id), &id, &should);
        family::shown_as(&mut found, content, "channel", stand, &id, words);
        let live = ["thrust", "deluge_flow"].contains(&id.as_str());
        family::regimes(&mut found, stand, &id, if live { &["live"] } else { &["live", "coast", "campaign"] });
    }
    report("BEN-04", "stand: differences from the readings of 5.3", found.count());
}

/// The cells of a control say the states in one list for both names of a pair, so that column isn't dealt out.
fn table_of_controls(table: &Table) -> Vec<(String, Vec<String>)> {
    let shared = ["States or range", "Starts at"].map(|head| table.column(head));
    let mut all = split(table);
    for (id, cells) in &mut all {
        let row = table.rows.iter().find(|row| code(&row[0]).contains(id)).expect("each id comes from a row");
        shared.iter().for_each(|column| cells[*column].clone_from(&row[*column]));
    }
    all
}

/// Seconds, kilograms or meters of a text in a TOML block.
fn number(value: &toml::Value) -> f64 {
    match value {
        toml::Value::String(text) => Measure::read(text).number(),
        toml::Value::Integer(whole) => *whole as f64,
        other => panic!("{other} is no number"),
    }
}

fn degrees(value: &toml::Value) -> f64 {
    let text = value.as_str().and_then(|text| text.strip_suffix(" deg")).unwrap_or_else(|| panic!("{value} isn't in degrees"));
    text.parse::<f64>().unwrap_or_else(|_| panic!("{text} is no number")) * DEGREE
}

fn entries<'a>(table: &'a toml::Table, name: &str) -> impl Iterator<Item = (&'a String, &'a toml::Value)> {
    table.get(name).and_then(toml::Value::as_table).into_iter().flat_map(|entries| entries.iter())
}

/// Notes each field of the printed block that the file writes otherwise. A number may stand in another unit of its kind.
fn printed(found: &mut Found, field: &str, is: Option<&toml::Value>, should: &toml::Value) {
    if let Some(table) = should.as_table() {
        table.iter().for_each(|(key, should)| printed(found, &format!("{field}.{key}"), is.and_then(|is| is.get(key)), should));
        return;
    }
    let measure = |value: &toml::Value| value.as_str().and_then(Measure::in_a_file);
    let same = is == Some(should) || (measure(should).is_some() && is.and_then(measure) == measure(should));
    found.holds(same, || format!("{field} is {is:?} in the file and should be {should}"));
}

/// Whether a Site holds what the block in the document says. What the block doesn't have is only allowed where the text says so.
fn site(found: &mut Found, site: &Site, block: &toml::Table) {
    found.same("the id", &site.id.as_str(), &block["id"].as_str().expect("the block has an id"));
    let at = &block["position"];
    found.same("the body", &Some(site.position.body.as_str()), &at["body"].as_str());
    let place = [site.position.latitude, site.position.longitude, site.position.height];
    let should = [degrees(&at["latitude"]), degrees(&at["longitude"]), number(&at["height"])];
    found.holds(place.iter().zip(should).all(|(is, should)| same(*is, should)), || format!("it lies at {place:?} and should lie at {should:?}"));

    let stores: BTreeMap<&str, [f64; 2]> = site.stores.iter().map(|store| (store.name.as_str(), [store.holds, store.refilled])).collect();
    let should = entries(block, "stores").map(|(name, store)| (name.as_str(), [number(&store["holds"]), number(&store["refilled"])])).collect();
    found.same("the stores", &stores, &should);
    let crews: BTreeMap<&str, [f64; 2]> = site.crews.iter().map(|crew| (crew.name.as_str(), [crew.people, crew.each])).collect();
    let should = entries(block, "crews").map(|(name, crew)| (name.as_str(), [number(&crew["people"]), number(&crew["each"])])).collect();
    found.same("the crews", &crews, &should);

    for (name, should) in entries(block, "jobs") {
        let text = |key: &str| should.get(key).and_then(toml::Value::as_str).map(String::from);
        // not a limit: 0 is what a file means that leaves it out
        let time = |key: &str| should.get(key).map_or(0.0, number);
        let wanted = (text("crew"), text("after"), time("hours"), time("shortest"));
        let is = site.jobs.iter().find(|job| job.name == *name).map(|job| (Some(job.crew.clone()), job.after.clone(), job.hours, job.shortest));
        found.same(&format!("the job {name}"), &is, &Some(wanted));
    }
}

fn read(path: &str) -> toml::Table {
    file(path).parse().unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The block of 5.3 for a Site.
fn block(id: &str) -> toml::Table {
    let read = chapter().blocks("toml").into_iter().map(|block| block.parse::<toml::Table>().expect("the blocks of 5.3 are TOML"));
    let mut of = read.into_iter().filter(|block| block.get("id").and_then(toml::Value::as_str) == Some(id));
    of.next().unwrap_or_else(|| panic!("5.3 has no block for {id}"))
}

#[test]
fn the_sites_are_those_of_the_document() {
    let content = base();
    let of = |id: &str| content.sites.get(id).unwrap_or_else(|| panic!("the pack has no Site {id}"));
    let (is, should) = (of("base.stand"), block("base.stand"));
    let mut found = Found::about("the Site of the stand");
    printed(&mut found, "stand.site.toml", Some(&toml::Value::Table(read("sites/stand/stand.site.toml"))), &toml::Value::Table(should.clone()));
    site(&mut found, is, &should);
    let wanted = &should["works"]["stand"];
    match &is.works[..] {
        [work] => {
            found.same("the name of its work", &work.name.as_str(), &"stand");
            found.same("the type of its work", &Some(work.of.as_str()), &wanted["type"].as_str());
            found.same("the places of its work", &Some(i64::from(work.places)), &wanted["places"].as_integer());
            values(&mut found, stand(content), &work.values, wanted["values"].as_table().expect("the work has values"));
        }
        other => found.note(format!("it has {} works and should have one", other.len())),
    }
    report("BEN-04", "Site of the stand: differences from the file printed in 5.3", found.count());

    let mut found = Found::about("the assembly building");
    let (is, should) = (of("base.assembly-building"), block("base.assembly-building"));
    printed(
        &mut found,
        "assembly-building.site.toml",
        Some(&toml::Value::Table(read("sites/stand/assembly-building.site.toml"))),
        &toml::Value::Table(should.clone()),
    );
    site(&mut found, is, &should);
    let jobs: BTreeSet<&str> = is.jobs.iter().map(|job| job.name.as_str()).collect();
    found.same("its jobs", &jobs, &entries(&should, "jobs").map(|(name, _)| name.as_str()).collect());
    report("BEN-04", "assembly building: differences from the file printed in 5.3", found.count());
}

/// The values that a Site gives to its work, as counts of steps.
fn values(found: &mut Found, of: &Family, are: &BTreeMap<String, Chosen>, should: &toml::Table) {
    let names = |list: Vec<&String>| list.into_iter().cloned().collect::<Vec<String>>();
    found.same_names("the values of the work", &names(are.keys().collect()), &names(should.keys().collect()));
    for (name, value) in should {
        let size = match of.parameter(name).map(|parameter| &parameter.offers) {
            Some(Offered::Range(range)) => Measure::written(&range.step.size),
            other => return found.note(format!("{name} should be a number and is {other:?}")),
        };
        let wanted = size.and_then(|size| Measure::read(value.as_str().expect("a value with its unit")).si.over(size.si)).map(Chosen::Steps);
        found.same(&format!("the value {name}, in steps"), &are.get(name).cloned(), &wanted);
    }
}
