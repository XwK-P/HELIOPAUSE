//! What a campaign begins with (docs/design/record/06-heritage.md, section 6.7).

use helio_content::{BeforeUnit, Campaign, Content, Fired};
use helio_record::{TestResult, Value};
use helio_time::{SimTime, from_utc};

use crate::designs::schema;
use crate::tree::{Fields, Item};

/// The best quality level at which a unit can be built. They count from 1, which is A.
const LEVELS: [&str; 4] = ["A", "B", "C", "D"];

/// How a firing before the campaign can have ended. No other result leaves nothing but its figures behind.
const RESULTS: [(&str, TestResult); 1] = [("reached-its-end", TestResult::ReachedItsEnd)];

pub fn campaign(file: &Fields, among: &Content) -> Option<Campaign> {
    schema(file, "campaign/1")?;
    let begins = file.must("begins").and_then(time);
    let blocks = named(file.must("blocks"), "block", &|id| among.blocks.contains_key(id));
    let sites = named(file.must("sites"), "Site", &|id| among.sites.contains_key(id));
    let article = file.get("article").and_then(|item| {
        let id = item.text()?;
        if !among.vehicles.contains_key(id) {
            item.wrong(format!("there is no vehicle `{id}`"));
        }
        Some(id.into())
    });
    let mut units: Vec<BeforeUnit> = Vec::new();
    for item in file.get("unit").and_then(Item::list).unwrap_or_default() {
        for unit in unit(&item, &blocks, begins).into_iter().flatten() {
            if units.iter().any(|other| (&other.block, other.serial) == (&unit.block, unit.serial)) {
                item.wrong(format!("number {} of `{}` is there already", unit.serial, unit.block));
            }
            units.push(unit);
        }
    }
    // That of each firing that doesn't say something else.
    let shared = plan(file.table("plan").as_ref());
    let mut before: Vec<Fired> = Vec::new();
    for item in file.get("firing").and_then(Item::list).unwrap_or_default() {
        let Some(fired) = fired(&item, &units, &shared, begins) else { continue };
        if before.last().is_some_and(|last| last.at >= fired.at) {
            item.wrong("the firings stand in the order in which they were, because that gives them their numbers");
        }
        before.push(fired);
    }
    Some(Campaign { begins: begins?, blocks, units, before, sites, article })
}

/// `1951-01-01T00:22:00Z`, in UTC.
fn time(item: &Item) -> Option<SimTime> {
    let time = from_utc(item.text()?);
    if time.is_none() {
        item.wrong("a time looks like \"1951-01-01T00:22:00Z\", in UTC, and this one never was");
    }
    time
}

fn named(item: Option<&Item>, kind: &str, known: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for item in item.and_then(Item::list).unwrap_or_default() {
        let Some(id) = item.text() else { continue };
        if !known(id) {
            item.wrong(format!("there is no {kind} `{id}`"));
        }
        if ids.iter().any(|other| other == id) {
            item.wrong(format!("`{id}` stands here twice"));
        }
        ids.push(id.into());
    }
    ids
}

/// The units of one block that were finished on one day, by their numbers.
fn unit(item: &Item, blocks: &[String], begins: Option<SimTime>) -> Option<Vec<BeforeUnit>> {
    let table = item.table()?;
    let block = table.must("block")?;
    if !block.text().is_some_and(|id| blocks.iter().any(|known| known == id)) {
        block.wrong("this isn't one of the blocks with which the campaign begins");
    }
    let level = table.must("level")?;
    let place = level.text().and_then(|asked| LEVELS.iter().position(|known| *known == asked));
    if place.is_none() {
        level.wrong(format!("a quality level is one of {}", LEVELS.join(", ")));
    }
    let built = table.must("built")?;
    let when = time(built)?;
    if begins.is_some_and(|begins| when >= begins) {
        built.wrong("the campaign has begun by then");
    }
    let serials: Vec<Option<u32>> = table.must("serials")?.list()?.iter().map(Item::whole).collect();
    let unit = BeforeUnit { block: block.text()?.into(), serial: 0, level: u8::try_from(place? + 1).ok()?, built: when };
    table.unknown();
    Some(serials.into_iter().flatten().map(|serial| BeforeUnit { serial, ..unit.clone() }).collect())
}

/// The values of the `given` lines of the Procedure. Only that knows their kinds.
fn plan(table: Option<&Fields>) -> Vec<(String, Value)> {
    table.iter().flat_map(|table| table.all().filter_map(|item| Some((item.key.clone(), item.number_or_name()?))).collect::<Vec<_>>()).collect()
}

fn fired(item: &Item, units: &[BeforeUnit], shared: &[(String, Value)], begins: Option<SimTime>) -> Option<Fired> {
    let table = item.table()?;
    let when = table.must("at")?;
    let at = time(when)?;
    if begins.is_some_and(|begins| at >= begins) {
        when.wrong("the campaign has begun by then");
    }
    let used = table.must("units").and_then(Item::table)?;
    let one = |item: &Item| {
        let serial: u32 = item.whole()?;
        if !units.iter().any(|unit| unit.block == item.key && unit.serial == serial && unit.built < at) {
            item.wrong(format!("there is no number {serial} of `{}` on that day", item.key));
        }
        Some((item.key.clone(), serial))
    };
    let units = used.all().filter_map(one).collect();
    let own = plan(table.table("plan").as_ref());
    let others = shared.iter().filter(|(name, _)| own.iter().all(|(other, _)| other != name)).cloned().collect::<Vec<_>>();
    let result = table.must("result")?;
    let known = RESULTS.iter().find(|(name, _)| Some(*name) == result.text());
    if known.is_none() {
        result.wrong(format!("a firing before the campaign has the result {}", RESULTS.map(|(name, _)| name).join(", ")));
    }
    table.unknown();
    Some(Fired { at, units, plan: [others, own].concat(), result: known?.1 })
}
