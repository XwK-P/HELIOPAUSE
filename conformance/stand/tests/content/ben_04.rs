//! BEN-04: the files hold what the tables of the documents on Articles say.

use conformance_register::report;
use conformance_stand::doc::{Page, Table, code, name};
use conformance_stand::found::Found;
use conformance_stand::measure::{Measure, same};
use conformance_stand::pack::base;
use helio_content::{Content, Family, Sensors};
use helio_units::Dimension;

use crate::family::{self, Control, End, Reading};

const ENGINE: &str = "docs/design/articles/03-liquid-engine.md";
const TANK: &str = "docs/design/articles/04-tank.md";
const SUBSYSTEMS_OF_AN_ENGINE: [&str; 5] = ["chamber", "nozzle", "cooling", "pumps", "valves"];
const SUBSYSTEMS_OF_A_TANK: [&str; 4] = ["shell", "gas", "insulation", "outlet"];

fn of<'a>(content: &'a Content, id: &str) -> &'a Family {
    content.families.get(id).unwrap_or_else(|| panic!("the pack has no family {id}"))
}

fn names(table: &Table) -> Vec<String> {
    table.rows.iter().flat_map(|row| code(&row[0])).collect()
}

/// Rows of the form: Id, Shown as, …, Names, Touches.
fn choices(found: &mut Found, content: &Content, family: &Family, table: &Table, subsystems: &[&str]) {
    let [shown, names, touches] = [table.column("Shown as"), table.column("Names"), table.column("Touches")];
    for row in &table.rows {
        let id = name(&row[0]);
        family::choice(found, family.parameter(&id).map(|p| &p.offers), &id, &code(&row[names]));
        family::touches(found, family, &id, &row[touches], subsystems);
        family::shown_as(found, content, "value", family, &id, &row[shown]);
    }
}

/// Rows of the form: Id, Shown as, Range, Step, Default, Touches.
fn numbers(found: &mut Found, content: &Content, family: &Family, table: &Table, subsystems: &[&str]) {
    let [shown, span, by, default, touches] = ["Shown as", "Range", "Step", "Default", "Touches"].map(|head| table.column(head));
    for row in &table.rows {
        let id = name(&row[0]);
        // The range of a skin hangs on the metal, and has a range for each.
        if !["barrel_skin", "dome_skin"].contains(&id.as_str()) {
            family::number(found, family.parameter(&id).map(|p| &p.offers), &id, [&row[span], &row[by], &row[default]]);
        }
        family::touches(found, family, &id, &row[touches], subsystems);
        family::shown_as(found, content, "value", family, &id, &row[shown]);
    }
}

fn readings(found: &mut Found, content: &Content, family: &Family, table: &Table, critical: &[&str], fitted: &str) {
    let [kind, shown, scale, fewest, fitted] = ["Type", "Shown as", "Full scale", "Fewest, most", fitted].map(|head| table.column(head));
    let power = table.head.iter().position(|head| head == "Power");
    for row in &table.rows {
        let id = name(&row[0]);
        let count = |text: &str| text.trim().parse::<u8>().unwrap_or_else(|_| panic!("{text} is no number of sensors"));
        let (min, max) = row[fewest].split_once(',').expect("two numbers of sensors");
        let should = Reading {
            kind: name(&row[kind]),
            full_scale: row[scale].clone(),
            sensors: Sensors { min: count(min), max: count(max), default: count(&row[fitted]) },
            needs_power: power.is_none_or(|power| row[power] == "yes"),
            critical: critical.contains(&id.as_str()),
        };
        family::reading(found, family.channel(&id), &id, &should);
        family::shown_as(found, content, "channel", family, &id, without_remark(&row[shown]));
    }
}

/// Two cells say something about the channel behind its name.
fn without_remark(cell: &str) -> &str {
    cell.trim_end_matches(", always on the Console").trim_end_matches(", shown in millionths")
}

/// Values and channels that are in no table, and tables of work that the document doesn't have. Two more tables of work go into the files
/// later, with the jobs that they are for (docs/design/articles/07, 7.1).
fn extras(found: &mut Found, family: &Family, values: &[String], channels: &[String], work: &[&str]) {
    let are: Vec<String> = family.parameters.iter().map(|parameter| parameter.name.clone()).collect();
    found.same_names("values", &are, values);
    let are: Vec<String> = family.channels.iter().map(|channel| channel.name.clone()).collect();
    found.same_names("channels", &are, channels);
    let later = |name: &str| ["teardown", "overhaul"].contains(&name);
    let are: Vec<String> = family.work.iter().map(|table| table.name.clone()).filter(|name| !later(name)).collect();
    found.same_names("tables of work", &are, &work.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>());
}

fn detail(found: &mut Found, family: &Family, plate_width: Option<&str>) {
    found.holds(same(family.detail.fastener, Measure::read("12 mm").number()), || format!("a fastener is {} m wide", family.detail.fastener));
    found.holds(same(family.detail.pitch, 5.0), || format!("the pitch is {}", family.detail.pitch));
    if let Some(width) = plate_width {
        found.holds(same(family.detail.plate_width, Measure::read(width).number()), || format!("a plate is {} m wide", family.detail.plate_width));
    }
}

#[test]
fn the_engine_offers_what_its_tables_say() {
    let (content, page) = (base(), Page::read(ENGINE));
    let engine = of(content, "base.liquid-engine");
    let mut found = Found::about("the engine");
    family::head(&mut found, content, engine, &page, ["base.liquid-engine", "family.engine/1", "families/engine/liquid-engine.family.toml"]);
    report("BEN-04", "engine: id, schema, status and file that aren't those of the document", found.count());

    let (some, more) = (page.section("## 3.2 ").table("Id"), page.section("## 3.3 ").table("Id"));
    let mut found = Found::about("the engine, 3.2");
    choices(&mut found, content, engine, &some, &SUBSYSTEMS_OF_AN_ENGINE);
    report("BEN-04", "engine: differences from the choices of 3.2", found.count());

    let mut found = Found::about("the engine, 3.3");
    numbers(&mut found, content, engine, &more, &SUBSYSTEMS_OF_AN_ENGINE);
    report("BEN-04", "engine: differences from the numbers of 3.3", found.count());

    let (controls, readings) = (page.section("## 3.8 ").table("Channel"), page.section("## 3.9 ").table("Channel"));
    let mut found = Found::about("the engine");
    let work = ["build", "mount", "firing", "turnaround"];
    extras(&mut found, engine, &[names(&some), names(&more)].concat(), &[names(&controls), names(&readings)].concat(), &work);
    report("BEN-04", "engine: values, channels and tables of work that only the file or only the document has", found.count());
}

#[test]
fn the_engine_has_the_channels_of_its_tables() {
    let (content, page) = (base(), Page::read(ENGINE));
    let engine = of(content, "base.liquid-engine");
    let table = page.section("## 3.8 ").table("Channel");
    let [shown, kind, span, by, default, always] = ["Shown as", "Type", "Range", "Step", "Default", "Always"].map(|head| table.column(head));
    let mut found = Found::about("the engine, 3.8");
    for row in &table.rows {
        let id = name(&row[0]);
        family::control(&mut found, engine.channel(&id), &id, &family::control_of(&row[kind], &row[span], &row[by], &row[default]), row[always] == "yes");
        family::shown_as(&mut found, content, "channel", engine, &id, &row[shown]);
        family::regimes(&mut found, engine, &id, &["live"]);
    }
    report("BEN-04", "engine: differences from the controls of 3.8", found.count());

    let table = page.section("## 3.9 ").table("Channel");
    let mut found = Found::about("the engine, 3.9");
    readings(&mut found, content, engine, &table, &["chamber_pc"], "Fitted");
    for row in &table.rows {
        // "All channels work in `live` only, except the temperatures and `peroxide_level`."
        let (id, kind) = (name(&row[0]), &row[table.column("Type")]);
        let everywhere = kind == "`measure.temperature`" || id == "peroxide_level";
        family::regimes(&mut found, engine, &id, if everywhere { &["live", "coast", "campaign"] } else { &["live"] });
    }
    report("BEN-04", "engine: differences from the readings of 3.9", found.count());
}

#[test]
fn the_engine_is_built_and_drawn_as_its_tables_say() {
    let page = Page::read(ENGINE);
    let engine = of(base(), "base.liquid-engine");
    let mut found = Found::about("the engine, 3.10");
    family::work(&mut found, engine, &page.section("## 3.10 ").toml("work"));
    report("BEN-04", "engine: differences from the names of the entries of work in 3.10", found.count());

    let mut found = Found::about("the engine, 3.11");
    family::shape(&mut found, engine, &page.section("## 3.11 ").table("Part of `[shape]`"));
    family::attach(&mut found, engine, &[("oxygen_inlet", "propellant-line"), ("fuel_inlet", "propellant-line"), ("mount", "thrust")]);
    detail(&mut found, engine, None);
    report("BEN-04", "engine: differences from the parts, points and details of 3.11", found.count());
}

/// The skins of 4.3: ``"`al-2219` 1.6 to 20.0 mm, `steel-304l` 0.4 to 20.0 mm"`` for the barrel, and "the same" for the domes.
fn skins(found: &mut Found, tank: &Family, table: &Table) {
    let [span, by, default] = ["Range", "Step", "Default"].map(|head| table.column(head));
    let row = |id: &str| table.rows.iter().find(|row| name(&row[0]) == id).unwrap_or_else(|| panic!("4.3 has no {id}"));
    let ranges = &row("barrel_skin")[span];
    if row("dome_skin")[span] != "the same" {
        panic!("4.3 has another range for the domes, and this test doesn't read it");
    }
    let metals: Vec<(String, &str)> = ranges.split(", ").map(|part| (name(part), part.rsplit("` ").next().expect("a range stands behind the metal"))).collect();
    for id in ["barrel_skin", "dome_skin"] {
        by_name(found, tank, id, "material", &metals, |found, offers, what, range| {
            family::number(found, offers, what, [range, &row(id)[by], &row(id)[default]]);
        });
    }
}

/// What a parameter offers for each name of a choice.
fn by_name<T>(
    found: &mut Found,
    family: &Family,
    id: &str,
    on: &str,
    lines: &[(String, T)],
    check: impl Fn(&mut Found, Option<&helio_content::Offered>, &str, &T),
) {
    let offers = family.parameter(id).map(|parameter| &parameter.offers);
    let Some(helio_content::Offered::By { choice, lines: are }) = offers else {
        return found.note(format!("{id} should hang on {on} and is {offers:?}"));
    };
    found.same(&format!("the choice on which {id} hangs"), &choice.as_str(), &on);
    found.same(&format!("the number of lines of {id}"), &are.len(), &lines.len());
    for (line, should) in lines {
        let is = are.iter().find(|(name, _)| name == line).map(|(_, offered)| offered);
        check(found, is, &format!("{id} of {line}"), should);
    }
}

#[test]
fn the_tank_offers_what_its_tables_say() {
    let (content, page) = (base(), Page::read(TANK));
    let tank = of(content, "base.tank");
    let mut found = Found::about("the tank");
    family::head(&mut found, content, tank, &page, ["base.tank", "family.tank/1", "families/tank/tank.family.toml"]);
    report("BEN-04", "tank: id, schema, status and file that aren't those of the document", found.count());

    let chapter = page.section("## 4.2 ");
    let some = chapter.table("Id");
    let mut found = Found::about("the tank, 4.2");
    choices(&mut found, content, tank, &some, &SUBSYSTEMS_OF_A_TANK);
    let lines: Vec<(String, Vec<String>)> = chapter.table("`contents`").rows.iter().map(|row| (name(&row[0]), code(&row[1]))).collect();
    by_name(&mut found, tank, "insulation", "contents", &lines, |found, offers, what, names| family::choice(found, offers, what, names));
    family::touches(&mut found, tank, "insulation", "insulation", &SUBSYSTEMS_OF_A_TANK);
    family::shown_as(&mut found, content, "value", tank, "insulation", "Insulation");
    report("BEN-04", "tank: differences from the choices of 4.2", found.count());

    let more = page.section("## 4.3 ").table("Id");
    let mut found = Found::about("the tank, 4.3");
    numbers(&mut found, content, tank, &more, &SUBSYSTEMS_OF_A_TANK);
    skins(&mut found, tank, &more);
    report("BEN-04", "tank: differences from the numbers of 4.3", found.count());

    let (controls, readings) = (page.section("## 4.7 ").table("Channel"), page.section("## 4.8 ").table("Channel"));
    let mut found = Found::about("the tank");
    let values = [names(&some), vec!["insulation".into()], names(&more)].concat();
    extras(&mut found, tank, &values, &[names(&controls), names(&readings)].concat(), &["build", "mount", "firing", "turnaround"]);
    report("BEN-04", "tank: values, channels and tables of work that only the file or only the document has", found.count());
}

/// Its range, step and default as 4.7 writes them.
const REGULATOR: [&str; 3] = ["1.05 bar to the relief pressure", "0.05 bar", "relief pressure less 0.5 bar, and at least 1.05 bar"];

/// The tank's regulator goes up to the relief pressure and starts half a bar under it, and at 1.05 bar at least.
fn regulator() -> Control {
    let bar = |low: f64, high: f64| (low * 1e5, high * 1e5);
    let up_to = End::Of("relief_pressure", Dimension::PRESSURE, vec![bar(1.5, 1.5), bar(2.9, 2.9), bar(30.0, 30.0)]);
    let starts = End::Of("relief_pressure", Dimension::PRESSURE, vec![bar(1.5, 1.05), bar(1.6, 1.10), bar(2.7, 2.2), bar(2.9, 2.4), bar(30.0, 29.5)]);
    Control::Setting([End::At(Measure::read("1.05 bar")), up_to, starts], Measure::read("0.05 bar"))
}

#[test]
fn the_tank_has_the_channels_of_its_tables() {
    let (content, page) = (base(), Page::read(TANK));
    let tank = of(content, "base.tank");
    let everywhere = ["live", "coast", "campaign"];
    let table = page.section("## 4.7 ").table("Channel");
    let [shown, kind, span, by, default, always] = ["Shown as", "Type", "Range", "Step", "Default", "Always"].map(|head| table.column(head));
    let mut found = Found::about("the tank, 4.7");
    for row in &table.rows {
        let id = name(&row[0]);
        let should = if id == "gas_setting" { regulator() } else { family::control_of(&row[kind], &row[span], &row[by], &row[default]) };
        if id == "gas_setting" && [&row[span], &row[by], &row[default]] != REGULATOR {
            panic!("4.7 has another range or default for the regulator, and this test doesn't read it");
        }
        family::control(&mut found, tank.channel(&id), &id, &should, row[always] == "yes");
        family::shown_as(&mut found, content, "channel", tank, &id, &row[shown]);
        family::regimes(&mut found, tank, &id, &everywhere);
    }
    report("BEN-04", "tank: differences from the controls of 4.7", found.count());

    let table = page.section("## 4.8 ").table("Channel");
    let mut found = Found::about("the tank, 4.8");
    readings(&mut found, content, tank, &table, &["gas_pressure", "level"], "Fitted");
    names(&table).iter().for_each(|id| family::regimes(&mut found, tank, id, &everywhere));
    report("BEN-04", "tank: differences from the readings of 4.8", found.count());
}

#[test]
fn the_tank_is_built_and_drawn_as_its_tables_say() {
    let page = Page::read(TANK);
    let tank = of(base(), "base.tank");
    let mut found = Found::about("the tank, 4.9");
    family::work(&mut found, tank, &page.section("## 4.9 ").toml("work"));
    report("BEN-04", "tank: differences from the names of the entries of work in 4.9", found.count());

    let mut found = Found::about("the tank, 4.10");
    family::shape(&mut found, tank, &page.section("## 4.10 ").table("Part of `[shape]`"));
    family::attach(&mut found, tank, &[("outlet", "propellant-line"), ("saddle", "tank")]);
    detail(&mut found, tank, Some("1.2 m"));
    report("BEN-04", "tank: differences from the parts, points and details of 4.10", found.count());
}
