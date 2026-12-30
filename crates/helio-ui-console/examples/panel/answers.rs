//! Writes what a panel asked for and everything it draws.

use helio_ui_console::{Color, Control, Kind, Mark, Panel, Part, Rect, Shape, Stroke, Throw};
use serde_json::{Map, Value, json};

pub fn answer(panel: &Panel, command: Option<Throw>) -> Value {
    let commands: Vec<Value> = command.iter().map(|Throw { channel, to }| json!({"address": channel.as_str(), "to": to})).collect();
    json!({
        "commands": commands,
        "focus": panel.focus().map(|control| json!({"address": control.channel.as_str(), "part": part(control.part)})),
        "controls": panel.controls().iter().map(control).collect::<Vec<Value>>(),
        "marks": panel.marks().iter().map(mark).collect::<Vec<Value>>(),
    })
}

fn part(part: Part) -> &'static str {
    match part {
        Part::Guard => "guard",
        Part::Switch => "switch",
    }
}

fn control(control: &Control) -> Value {
    let mut keys = json!({"address": control.channel.as_str(), "part": part(control.part), "rect": rect(control.place)});
    if let Some(up) = control.up {
        keys["up"] = up.into();
    }
    keys
}

fn rect(Rect { left, top, width, height }: Rect) -> Value {
    json!([left, top, width, height])
}

fn mark(mark: &Mark) -> Value {
    let mut keys = Map::new();
    keys.insert("of".into(), mark.of.as_ref().map(|address| address.as_str()).into());
    keys.insert("kind".into(), kind(&mark.kind).into());
    keys.insert("color".into(), color(mark.color).into());
    match &mark.kind {
        Kind::Tick { label: Some(label) } => drop(keys.insert("label".into(), label.as_str().into())),
        Kind::Guard { up } => drop(keys.insert("up".into(), (*up).into())),
        _ => {}
    }
    keys.extend(shape(&mark.shape).into_iter().map(|(key, value)| (key.to_owned(), value)));
    keys.into()
}

fn kind(kind: &Kind) -> &'static str {
    match kind {
        Kind::Ground => "ground",
        Kind::Dial => "dial",
        Kind::Tick { .. } => "tick",
        Kind::Band => "band",
        Kind::BandEdge => "band edge",
        Kind::PlanPointer => "plan pointer",
        Kind::Needle => "needle",
        Kind::PastEnd => "past end",
        Kind::Figure => "figure",
        Kind::Text => "text",
        Kind::Plate => "plate",
        Kind::Cover => "cover",
        Kind::Guard { .. } => "guard",
        Kind::Lever => "lever",
        Kind::Focus => "focus",
    }
}

fn color(color: Color) -> &'static str {
    match color {
        Color::Ground => "ground",
        Color::Ink => "ink",
        Color::Dim => "dim ink",
        Color::Hand => "hand",
        Color::Caution => "caution",
        Color::Warning => "warning",
    }
}

/// The keys of a shape. Those that conformance/ground/README.md doesn't name say how it is drawn.
fn shape(shape: &Shape) -> Vec<(&'static str, Value)> {
    match shape {
        Shape::Line { ends, stroke } => {
            let (width, more) = match *stroke {
                Stroke::Solid { width } => (width, None),
                Stroke::Doubled { width, apart } => (width, Some(("doubled", json!(apart)))),
                Stroke::Hollow { width, base } => (width, Some(("hollow", json!(base)))),
            };
            [("line", json!(ends)), ("width", json!(width))].into_iter().chain(more).collect()
        }
        Shape::Arc { center, radius, from, to, width } => vec![("arc", json!([center[0], center[1], radius, from, to])), ("width", json!(width))],
        Shape::Paths { paths, width } => vec![("paths", json!(paths)), ("width", json!(width))],
        Shape::Framed { place, paths, width } => vec![("rect", rect(*place)), ("paths", json!(paths)), ("width", json!(width))],
        Shape::Area(corners) => vec![("area", json!(corners))],
        Shape::Fill(place) => vec![("rect", rect(*place))],
        Shape::Text(line) => vec![("text", json!(line.words)), ("rect", rect(line.place)), ("capital", json!(line.capital))],
    }
}
