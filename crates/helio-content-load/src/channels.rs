//! `[channels]` and `[console]` of a family file.

use helio_content::schema::{AXES, POSITIONS, REGIMES, TAKEN};
use helio_content::{Channel, ChannelKind, Instrument, Sensors};
use helio_units::{Dimension, Expression, Step};

use crate::names::{Names, Place};
use crate::parameters::is_name;
use crate::shape::only_if;
use crate::tree::{Fields, Item};

pub fn channels(file: &Fields, names: &Names) -> Vec<Channel> {
    let Some(table) = file.table("channels") else { return Vec::new() };
    table.all().filter_map(|item| channel(item, names)).collect()
}

fn channel(item: &Item, names: &Names) -> Option<Channel> {
    if !is_name(&item.key) || TAKEN.contains(&item.key.as_str()) {
        item.wrong_key(format!("`{}` can't be the name of a channel. It has lower-case letters, digits and \"_\", and isn't {}", item.key, TAKEN.join(", ")));
    }
    let table = item.table()?;
    let is = table.must("type")?;
    let kind = match is.text()?.split_once('.') {
        Some(("measure", id)) => Instrument::ALL.iter().find(|instrument| instrument.id() == id).map(|instrument| measured(&table, *instrument, names)),
        Some(("command", id)) => command(&table, id, &item.key, names),
        _ => None,
    };
    let Some(kind) = kind else {
        is.wrong("nothing is known of channels of this type. It is `measure.` with a kind of instrument, or `command.` with guarded, switch, setting or stick");
        return None;
    };
    let critical = table.yes("critical", false);
    if critical && matches!(&kind, Some(ChannelKind::Measured { sensors: Some(Sensors { min: 0, .. }), .. } | ChannelKind::Measured { needs_power: false, .. })) {
        item.wrong("what is always on the Console has a sensor in every design, and one that needs power");
    }
    let channel = Channel {
        name: item.key.clone(),
        critical,
        regimes: regimes(&table)?,
        only_if: only_if(table.get("if"), names)?,
        position: position(&table),
        kind: kind?,
    };
    table.unknown();
    Some(channel)
}

/// Who speaks for it on the loop.
pub fn position(table: &Fields) -> Option<String> {
    one_of(table, "position", &POSITIONS)
}

fn axis(table: &Fields) -> Option<String> {
    one_of(table, "axis", &AXES)
}

fn one_of(table: &Fields, key: &str, known: &[&str]) -> Option<String> {
    let item = table.get(key)?;
    let name = item.text()?;
    if !known.contains(&name) {
        item.wrong(format!("`{name}` isn't one of {}", known.join(", ")));
    }
    Some(name.into())
}

fn regimes(table: &Fields) -> Option<Vec<String>> {
    let Some(item) = table.get("regimes") else { return Some(vec!["live".into()]) };
    let names = item.texts()?;
    let twice = names.iter().enumerate().any(|(place, name)| names[..place].contains(name));
    if names.is_empty() || twice || names.iter().any(|name| !REGIMES.contains(&name.as_str())) {
        item.wrong(format!("here one or more of {} are wanted, each once", REGIMES.join(", ")));
    }
    Some(names)
}

/// Which kind of quantity an instrument shows. Nothing for a contact.
fn dimension(instrument: Instrument) -> Option<Dimension> {
    let of = Dimension::NAMED.iter().find(|(name, _)| *name == instrument.dimension()).map(|(_, dimension)| *dimension);
    if instrument == Instrument::DoseRate { of.map(|dose| dose.over(Dimension::TIME)) } else { of }
}

fn measured(table: &Fields, instrument: Instrument, names: &Names) -> Option<ChannelKind> {
    let (full_scale, sensors) = match dimension(instrument) {
        Some(dimension) => {
            let scale = table.must("full_scale").and_then(|item| end(item, dimension, names, Place::Scale));
            (Some(scale?), Some(sensors(table.must("sensors")?)?))
        }
        None => (None, None),
    };
    let shown_in = table.get("shown_in").and_then(|item| {
        let unit = item.text()?;
        if (instrument, unit) != (Instrument::Pressure, "kPa") {
            item.wrong("only a pressure can be shown in another unit, and only in kPa");
        }
        Some(unit.into())
    });
    Some(ChannelKind::Measured { instrument, full_scale, sensors, needs_power: table.yes("needs_power", true), shown_in })
}

fn end(item: &Item, dimension: Dimension, names: &Names, place: Place) -> Option<Expression> {
    let expression = item.expression()?;
    names.check(item, &expression, dimension, place)?;
    Some(expression)
}

fn sensors(item: &Item) -> Option<Sensors> {
    let table = item.table()?;
    let [min, max, default] = ["min", "max", "default"].map(|key| table.must(key).and_then(Item::whole));
    let sensors = Sensors { min: min?, max: max?, default: default? };
    table.unknown();
    if sensors.min > sensors.default || sensors.default > sensors.max {
        item.wrong("the default lies between the fewest and the most");
    }
    Some(sensors)
}

/// Nothing if no command is called so, and nothing in it if something is wrong with this one.
fn command(table: &Fields, id: &str, name: &str, names: &Names) -> Option<Option<ChannelKind>> {
    Some(match id {
        "guarded" => Some(ChannelKind::Guarded { axis: axis(table) }),
        "stick" => Some(ChannelKind::Stick { axis: axis(table) }),
        "switch" => switch(table),
        "setting" => setting(table, name, names),
        _ => return None,
    })
}

fn switch(table: &Fields) -> Option<ChannelKind> {
    let (item, starts) = (table.must("states")?, table.must("default")?);
    let (states, default) = (item.texts()?, starts.text()?.to_owned());
    if states.len() < 2 || states.iter().enumerate().any(|(place, state)| states[..place].contains(state)) {
        item.wrong("a switch has two states or more, and each once");
    }
    if !states.contains(&default) {
        starts.wrong(format!("`{default}` isn't one of its states"));
    }
    Some(ChannelKind::Switch { states, default, axis: axis(table) })
}

fn setting(table: &Fields, name: &str, names: &Names) -> Option<ChannelKind> {
    let [min, max, step] = ["min", "max", "step"].map(|key| table.must(key));
    let size = step.and_then(|item| item.or_wrong(Step::read(&item.number()?.written.to_string()).map_err(|wrong| wrong.why)))?;
    let read = |item: &Item| end(item, size.dimension, names, Place::Setting);
    let (min, max) = (min.and_then(read), max.and_then(read));
    // What stands there decides where some begin, and then the file can't say it (docs/tech/06, section 7.2).
    let default = if names.schema.set_by_article.contains(&name) { None } else { Some(read(table.must("default")?)?) };
    Some(ChannelKind::Setting { min: min?, max: max?, step: size, default, axis: axis(table) })
}

/// The rows of the bank on the Console. Each name is a channel of this file and stands once.
pub fn rows(file: &Fields) -> Vec<Vec<String>> {
    let Some(table) = file.table("console") else { return Vec::new() };
    let channels = file.table("channels");
    let known: Vec<&str> = channels.iter().flat_map(Fields::all).map(|item| item.key.as_str()).collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for row in table.must("rows").and_then(Item::list).unwrap_or_default() {
        let mut names = Vec::new();
        for item in row.list().unwrap_or_default() {
            let Some(name) = item.text() else { continue };
            if !known.contains(&name) {
                item.wrong(format!("this file has no channel `{name}`"));
            }
            if rows.iter().flatten().chain(&names).any(|other| other == name) {
                item.wrong(format!("`{name}` stands in a row already"));
            }
            names.push(name.into());
        }
        rows.push(names);
    }
    table.unknown();
    rows
}
