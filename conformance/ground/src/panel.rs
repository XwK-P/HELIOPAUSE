//! A console panel without a window: what it shows after each request.

use serde_json::{Value, json};

use crate::program::{Program, list, number, numbers, panel, text};

/// Channels of an engine on its stand. The scales and what is shown of them are chosen by the test.
#[derive(Clone, Debug)]
pub struct Gauge {
    pub address: String,
    pub name: &'static str,
    /// Of the values in a view. A person reads another one, see `shown`.
    pub unit: &'static str,
    pub scale: [f64; 2],
}

#[derive(Clone, Debug)]
pub struct Switch {
    pub address: String,
    pub name: &'static str,
    pub guarded: bool,
}

/// A value of a gauge as a person reads it, and the unit that is written beside it, from README.md.
pub fn shown(unit: &str, value: f64) -> (f64, &'static str) {
    match unit {
        "Pa" => (value / 1e5, "bar"),
        "N" => (value / 1e3, "kN"),
        "K" => (value - 273.15, "°C"),
        "rad/s" => (value * 30.0 / std::f64::consts::PI, "rpm"),
        "" => (value * 100.0, "%"),
        "kg/s" => (value, "kg/s"),
        _ => panic!("README.md has no unit {unit}"),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub value: Option<f64>,
    pub plan: f64,
    pub band: [f64; 2],
}

/// Everything a view holds: a reading for each gauge and the position of each switch, in the order of the channels.
#[derive(Clone, Debug)]
pub struct View {
    pub readings: Vec<Reading>,
    pub on: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn middle(self) -> [f64; 2] {
        [self.left + self.width / 2.0, self.top + self.height / 2.0]
    }

    /// Whether it lies wholly on a panel of this size.
    pub fn lies_on(self, size: [u32; 2]) -> bool {
        // not a limit: whether it is on the panel at all
        self.left >= 0.0 && self.top >= 0.0 && self.left + self.width <= f64::from(size[0]) && self.top + self.height <= f64::from(size[1])
    }

    pub fn overlaps(self, other: Rect) -> bool {
        // not a limit: whether two places on the screen share a pixel
        let apart = self.left + self.width <= other.left || other.left + other.width <= self.left;
        // not a limit: the same from top to bottom
        !(apart || self.top + self.height <= other.top || other.top + other.height <= self.top)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Control {
    pub address: String,
    pub part: String,
    /// Whether a guard is lifted.
    pub up: Option<bool>,
    pub rect: Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Command {
    pub address: String,
    pub to: bool,
}

/// An answer of the panel.
#[derive(Clone, Debug)]
pub struct Shown {
    pub commands: Vec<Command>,
    /// Address and part of the control that has the focus.
    pub focus: Option<(String, String)>,
    pub controls: Vec<Control>,
    pub marks: Vec<Value>,
}

impl Shown {
    fn read(answer: &Value) -> Shown {
        let rect = |of: &Value| {
            let [left, top, width, height] = numbers(&of["rect"]);
            Rect { left, top, width, height }
        };
        let control = |c: &Value| Control { address: text(c, "address").into(), part: text(c, "part").into(), up: c["up"].as_bool(), rect: rect(c) };
        let command = |c: &Value| Command { address: text(c, "address").into(), to: c["to"].as_bool().expect("a command says where to") };
        let focus = answer.get("focus").expect("the answer says where the focus is");
        Shown {
            commands: list(answer, "commands").iter().map(command).collect(),
            focus: (!focus.is_null()).then(|| (text(focus, "address").into(), text(focus, "part").into())),
            controls: list(answer, "controls").iter().map(control).collect(),
            marks: list(answer, "marks").to_vec(),
        }
    }

    /// The control of a switch, or its guard.
    pub fn control(&self, address: &str, part: &str) -> &Control {
        self.controls.iter().find(|c| c.address == address && c.part == part).unwrap_or_else(|| panic!("no {part} of {address}"))
    }

    /// Whether a click on this switch throws it.
    pub fn is_free(&self, switch: &Switch) -> bool {
        !switch.guarded || self.control(&switch.address, "guard").up.expect("a guard says whether it is up")
    }

    /// The lines of one kind that belong to a channel.
    pub fn lines(&self, address: &str, kind: &str) -> Vec<[f64; 4]> {
        self.marks.iter().filter(|m| m["of"] == address && m["kind"] == kind).map(|m| numbers(&m["line"])).collect()
    }

    /// Where everything stands that may move only with a view.
    pub fn moving(&self) -> Vec<String> {
        let moving = self.marks.iter().filter(|m| ["needle", "lever", "plan pointer", "band edge"].iter().any(|k| m["kind"] == *k));
        let mut places: Vec<String> = moving.map(|m| format!("{} {} {}", m["of"], m["kind"], m["line"])).collect();
        places.sort();
        places
    }

    pub fn lettering(&self) -> Vec<Lettering> {
        let read = |m: &Value| {
            let [left, top, width, height] = numbers(&m["rect"]);
            Lettering { of: m["of"].clone(), words: text(m, "text").into(), rect: Rect { left, top, width, height }, capital: number(m, "capital") }
        };
        self.marks.iter().filter(|m| m["kind"] == "text").map(read).collect()
    }

    /// Whether these words are written on a channel's gauge or switch, perhaps broken into several pieces.
    pub fn says(&self, address: &str, words: &str) -> bool {
        let pieces: Vec<String> = self.lettering().into_iter().filter(|l| l.of == address).map(|l| l.words).collect();
        pieces.join(" ").contains(words)
    }
}

/// A piece of lettering, with its place and the height of its capitals.
#[derive(Clone, Debug)]
pub struct Lettering {
    /// The address of a channel, or null.
    pub of: Value,
    pub words: String,
    pub rect: Rect,
    pub capital: f64,
}

/// The panel's program with its channels.
pub struct Panel {
    program: Program,
    pub gauges: Vec<Gauge>,
    pub switches: Vec<Switch>,
}

impl Panel {
    /// Starts the program and opens a panel. The channels come in the order in which the Procedure uses them.
    pub fn open(size: [u32; 2], text: f64, gauges: Vec<Gauge>, switches: Vec<Switch>) -> (Panel, Shown) {
        let mut panel = Panel { program: Program::start(panel(), &[], "helio.panel.1"), gauges, switches };
        let first = panel.open_again(size, text);
        (panel, first)
    }

    /// The address and the name of every gauge and switch.
    pub fn channels(&self) -> impl Iterator<Item = (&str, &str)> {
        let gauges = self.gauges.iter().map(|g| (g.address.as_str(), g.name));
        gauges.chain(self.switches.iter().map(|s| (s.address.as_str(), s.name)))
    }

    /// Builds the panel anew in the same program.
    pub fn open_again(&mut self, size: [u32; 2], text: f64) -> Shown {
        let gauges = self.gauges.iter().map(|g| json!({"address": g.address, "name": g.name, "unit": g.unit, "scale": g.scale}));
        let switches = self.switches.iter().map(|s| json!({"address": s.address, "name": s.name, "guarded": s.guarded}));
        let channels: Vec<Value> = gauges.chain(switches).collect();
        self.ask(&json!({"do": "open", "size": size, "text": text, "channels": channels}))
    }

    pub fn view(&mut self, view: &View) -> Shown {
        let reading = |(g, r): (&Gauge, &Reading)| json!({"address": g.address, "value": r.value, "plan": r.plan, "band": r.band});
        let readings: Vec<Value> = self.gauges.iter().zip(&view.readings).map(reading).collect();
        let switches: Vec<Value> = self.switches.iter().zip(&view.on).map(|(s, on)| json!({"address": s.address, "on": on})).collect();
        self.ask(&json!({"do": "view", "readings": readings, "switches": switches}))
    }

    pub fn click(&mut self, at: [f64; 2]) -> Shown {
        self.ask(&json!({"do": "click", "at": at}))
    }

    /// Moves the focus to the next control.
    pub fn step(&mut self) -> Shown {
        self.ask(&json!({"do": "next"}))
    }

    /// The input that accepts.
    pub fn accept(&mut self) -> Shown {
        self.ask(&json!({"do": "accept"}))
    }

    fn ask(&mut self, request: &Value) -> Shown {
        Shown::read(&self.program.ask(request))
    }
}
