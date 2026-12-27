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

/// How much of a pixel two places may share and still count as apart, because left and width often are 32-bit numbers.
const SLACK: f64 = 0.01;

impl Rect {
    pub fn middle(self) -> [f64; 2] {
        [self.left + self.width / 2.0, self.top + self.height / 2.0]
    }

    /// Whether it lies wholly on a panel of this size.
    pub fn lies_on(self, size: [u32; 2]) -> bool {
        Rect { left: 0.0, top: 0.0, width: f64::from(size[0]), height: f64::from(size[1]) }.contains(self)
    }

    /// Whether the other one lies wholly on it.
    pub fn contains(self, other: Rect) -> bool {
        // not a limit: whether it holds the other one from left to right
        let across = other.left >= self.left - SLACK && other.left + other.width <= self.left + self.width + SLACK;
        // not a limit: the same from top to bottom
        across && other.top >= self.top - SLACK && other.top + other.height <= self.top + self.height + SLACK
    }

    pub fn overlaps(self, other: Rect) -> bool {
        // not a limit: whether two places on the screen share a pixel
        let apart = self.left + self.width <= other.left + SLACK || other.left + other.width <= self.left + SLACK;
        // not a limit: the same from top to bottom
        !(apart || self.top + self.height <= other.top + SLACK || other.top + other.height <= self.top + SLACK)
    }

    /// Whether both are the same place.
    pub fn is(self, other: Rect) -> bool {
        self.contains(other) && other.contains(self)
    }

    /// How far it is from a point, 0 if the point lies on it.
    pub fn away(self, [x, y]: [f64; 2]) -> f64 {
        let past = |low: f64, long: f64, at: f64| (low - at).max(at - low - long).max(0.0); // not a limit: a point on it is no distance away
        past(self.left, self.width, x).hypot(past(self.top, self.height, y))
    }

    /// How far it is from another one, 0 if they touch.
    pub fn apart(self, other: Rect) -> f64 {
        // As far as a rectangle larger by the other one's size is from its corner.
        let wider = Rect { left: self.left - other.width, top: self.top - other.height, width: self.width + other.width, height: self.height + other.height };
        wider.away([other.left, other.top])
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
        let control = |c: &Value| Control { address: text(c, "address").into(), part: text(c, "part").into(), up: c["up"].as_bool(), rect: place(c) };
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
        let moving = self.marks.iter().filter(|m| LIVE.iter().any(|k| m["kind"] == *k));
        let mut places: Vec<String> = moving.map(|m| format!("{} {} {} {}", m["of"], m["kind"], m["line"], m["text"])).collect();
        places.sort();
        places
    }

    pub fn lettering(&self) -> Vec<Lettering> {
        let read = |m: &Value| Lettering {
            of: m["of"].clone(),
            is_figure: m["kind"] == "figure",
            words: text(m, "text").into(),
            rect: place(m),
            capital: number(m, "capital"),
        };
        self.marks.iter().filter(|m| m["kind"] == "text" || m["kind"] == "figure").map(read).collect()
    }

    /// Whether these words are written on a channel's gauge or switch, perhaps broken into several pieces that follow each other
    /// to the right or down.
    pub fn says(&self, address: &str, words: &str) -> bool {
        let pieces: Vec<Lettering> = self.lettering().into_iter().filter(|l| l.of == address && !l.is_figure).collect();
        let follows = |pair: &[Lettering]| {
            let [before, after] = [pair[0].rect, pair[1].rect];
            let down = after.top >= before.top + before.height - SLACK; // not a limit: whether it is in a line below
            down || after.left >= before.left + before.width - SLACK // not a limit: whether it is to the right
        };
        let reads = |run: &[Lettering]| run.iter().map(|l| l.words.as_str()).collect::<Vec<_>>().join(" ").contains(words) && run.windows(2).all(follows);
        (0..pieces.len()).any(|from| (from..pieces.len()).any(|to| reads(&pieces[from..=to])))
    }

    /// Whether the drawing shows the focus where it is, and each guard where and as it is.
    pub fn shows_its_state(&self) -> bool {
        let drawn = |kind: &str| self.marks.iter().filter(|m| m["kind"] == *kind).collect::<Vec<&Value>>();
        let shows_focus = match (&self.focus, &drawn("focus")[..]) {
            (None, []) => true,
            // It is around this control and no other one.
            (Some((address, part)), [mark]) => {
                mark["of"] == **address && self.controls.iter().all(|c| place(mark).contains(c.rect) == ((&c.address, &c.part) == (address, part)))
            }
            _ => false,
        };
        let (guards, marks) = (self.controls.iter().filter(|c| c.part == "guard"), drawn("guard"));
        let is_shown = |g: &Control| marks.iter().filter(|m| m["of"] == *g.address && m["up"].as_bool() == g.up && place(m).is(g.rect)).count() == 1;
        shows_focus && guards.clone().count() == marks.len() && guards.into_iter().all(is_shown)
    }

    /// Lines, lettering, guards and brackets that something drawn later hides. A mark of a kind that README.md doesn't know hides
    /// what is under its `rect`.
    pub fn hidden(&self) -> usize {
        let is_known = |m: &Value| KNOWN.iter().any(|kind| m["kind"] == **kind);
        let area = |m: &Value| if m["line"].is_null() { place(m) } else { around(numbers(&m["line"])) };
        let mut hidden = 0;
        for (n, cover) in self.marks.iter().enumerate().filter(|(_, m)| !is_known(m) && !m["rect"].is_null()) {
            hidden += self.marks[..n].iter().filter(|m| is_known(m) && area(m).overlaps(place(cover))).count();
        }
        hidden
    }
}

/// Every kind of mark that README.md describes.
const KNOWN: [&str; 9] = ["tick", "needle", "plan pointer", "band edge", "lever", "figure", "text", "guard", "focus"];

fn place(of: &Value) -> Rect {
    let [left, top, width, height] = numbers(&of["rect"]);
    Rect { left, top, width, height }
}

/// The smallest rectangle around a line.
pub fn around([x1, y1, x2, y2]: [f64; 4]) -> Rect {
    let [mut across, mut down] = [[x1, x2], [y1, y2]];
    across.sort_by(f64::total_cmp);
    down.sort_by(f64::total_cmp);
    Rect { left: across[0], top: down[0], width: across[1] - across[0], height: down[1] - down[0] }
}

/// A piece of lettering, with its place and the height of its capitals.
#[derive(Clone, Debug)]
pub struct Lettering {
    /// The address of a channel, or null.
    pub of: Value,
    /// Whether it is the value of a reading.
    pub is_figure: bool,
    pub words: String,
    pub rect: Rect,
    pub capital: f64,
}

impl Lettering {
    pub fn holds_a_number(&self) -> bool {
        self.words.contains(|c: char| c.is_ascii_digit())
    }

    /// Whether the place it gives is too small for its letters. No type for reading has words narrower than two
    /// fifths of that for each letter.
    pub fn is_cramped(&self) -> bool {
        let least = self.capital * self.words.chars().count() as f64 * 0.4;
        self.rect.height < self.capital || self.rect.width < least // not a limit: whether letters of this size can lie there at all
    }
}

/// The kinds of marks that show a view. Only a view may move them.
pub const LIVE: [&str; 5] = ["needle", "lever", "plan pointer", "band edge", "figure"];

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

    /// Builds the panel anew in the same program. Every other channel is a switch, as long as there are any.
    pub fn open_again(&mut self, size: [u32; 2], text: f64) -> Shown {
        let gauges = self.gauges.iter().map(|g| json!({"address": g.address, "name": g.name, "unit": g.unit, "scale": g.scale}));
        let switches = self.switches.iter().map(|s| json!({"address": s.address, "name": s.name, "guarded": s.guarded}));
        let mut channels: Vec<(usize, Value)> = gauges.enumerate().chain(switches.enumerate()).collect();
        channels.sort_by_key(|(n, _)| *n);
        let channels: Vec<Value> = channels.into_iter().map(|(_, channel)| channel).collect();
        self.ask(&json!({"do": "open", "size": size, "text": text, "channels": channels}))
    }

    pub fn view(&mut self, view: &View) -> Shown {
        let request = self.request(view);
        self.ask(&request)
    }

    /// The request that shows this view.
    pub fn request(&self, view: &View) -> Value {
        let reading = |(g, r): (&Gauge, &Reading)| json!({"address": g.address, "value": r.value, "plan": r.plan, "band": r.band});
        let readings: Vec<Value> = self.gauges.iter().zip(&view.readings).map(reading).collect();
        let switches: Vec<Value> = self.switches.iter().zip(&view.on).map(|(s, on)| json!({"address": s.address, "on": on})).collect();
        json!({"do": "view", "readings": readings, "switches": switches})
    }

    pub fn click(&mut self, at: [f64; 2]) -> Shown {
        self.ask(&json!({"do": "click", "at": at}))
    }

    /// Ends the panel's input, and says with which exit code the program ends.
    pub fn end(self) -> Option<i32> {
        self.program.end()
    }

    /// The answer to any line, right or wrong.
    pub fn answer(&mut self, line: &str) -> Value {
        self.program.answer(line)
    }

    /// Lifts every guard that is down.
    pub fn lift(&mut self, mut now: Shown) -> Shown {
        for guard in now.controls.clone().iter().filter(|c| c.up == Some(false)) {
            now = self.click(guard.rect.middle());
        }
        now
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
