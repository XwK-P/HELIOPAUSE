//! A flight of the probe in `helio drive`.

use std::fmt::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

use crate::kepler::State;
use crate::program::{Program, helio, list, numbers, text, whole};
use crate::vector::Vector;
use crate::{SECOND, Ticks};

/// The Earth alone as a point, from docs/simulation/reference/constants.md. GM in m³/s², radius in m.
pub const EARTH: Body = Body { name: "earth", gm: 3.98600435507e14, radius: 6_378_136.6, sphere: None, at: [0.0; 3] };
/// The Sun alone.
pub const SUN: Body = Body { name: "sun", gm: 1.32712440041279e20, radius: 6.957e8, sphere: None, at: [0.0; 3] };

/// Artemis I in its orbit around the Moon, from the Earth, at the time after it (JPL Horizons, read on 2026-12-26).
pub const ORION: State =
    State { r: [1.003724939475734e8, -3.332745911178341e8, -1.789587298379947e8], v: [992.230_401_828_955_5, -34.839_830_083_311_19, -87.660_311_320_395_5] };
/// 0h TDB on 26 November 2022.
pub const IN_LUNAR_ORBIT: Ticks = 722_692_800 * SECOND;

/// The first and the last time at which the real sky is known: 0h TDB on 1 January 1951 and on 1 January 2150.
pub const FIRST: Ticks = -1_546_344_000 * SECOND;
pub const LAST: Ticks = 4_733_553_600 * SECOND;

/// A body that stays at rest, in a sky made for a test.
#[derive(Clone, Debug)]
pub struct Body {
    pub name: &'static str,
    pub gm: f64,
    pub radius: f64,
    pub sphere: Option<f64>,
    pub at: Vector,
}

#[derive(Clone, Debug)]
pub struct Scenario {
    pub start: Ticks,
    pub mass: f64,
    pub sunlit_area: f64,
    /// The body that the first position and velocity are measured from.
    pub about: String,
    pub first: State,
    pub targets: Vec<String>,
    /// Empty for the real sky.
    pub bodies: Vec<Body>,
}

impl Scenario {
    /// A craft of 1,000 kg that sunlight doesn't push, in the real sky.
    pub fn new(start: Ticks, about: &str, first: State) -> Scenario {
        Scenario { start, mass: 1000.0, sunlit_area: 0.0, about: about.into(), first, targets: Vec::new(), bodies: Vec::new() }
    }

    /// The same among these bodies only.
    pub fn among(self, bodies: Vec<Body>) -> Scenario {
        Scenario { bodies, ..self }
    }

    pub fn text(&self) -> String {
        let State { r, v } = self.first;
        let mut text = format!(
            "start = {}\n\n[craft]\nname = \"probe\"\nmass = {:?}\nsunlit_area = {:?}\nabout = {:?}\nr = {r:?}\nv = {v:?}\n",
            self.start, self.mass, self.sunlit_area, self.about
        );
        if !self.targets.is_empty() {
            writeln!(text, "targets = {:?}", self.targets).expect("text takes text");
        }
        for body in &self.bodies {
            let Body { name, gm, radius, at, sphere } = body;
            write!(text, "\n[[body]]\nname = {name:?}\ngm = {gm:?}\nradius = {radius:?}\nat = {at:?}\n").expect("text takes text");
            if let Some(sphere) = sphere {
                writeln!(text, "sphere = {sphere:?}").expect("text takes text");
            }
        }
        text
    }
}

/// A scenario file that is deleted with this value.
pub struct ScenarioFile(PathBuf);

impl ScenarioFile {
    pub fn new(text: &str) -> ScenarioFile {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("helio-ground-{}-{}.toml", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        ScenarioFile(path)
    }

    pub fn path(&self) -> &str {
        self.0.to_str().expect("the name of the folder for temporary files is text")
    }
}

impl Drop for ScenarioFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub at: Ticks,
    pub kind: String,
    pub body: String,
}

/// What the probe says of itself at one time.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seen {
    pub hash: String,
    /// Where it is, what its numbers are kept about, and every event so far, as text with all digits.
    pub flown: String,
}

/// `helio drive` with one scenario.
pub struct Probe {
    program: Program,
    _file: ScenarioFile,
}

impl Probe {
    pub fn fly(scenario: &Scenario) -> Probe {
        let file = ScenarioFile::new(&scenario.text());
        Probe { program: Program::start(helio(), &["drive", file.path()], "helio.drive.1"), _file: file }
    }

    /// The time at which a flight starts whose scenario says it as a date.
    pub fn starts_on(utc: &str) -> Ticks {
        let first = State { r: [1.5e11, 0.0, 0.0], v: [0.0, 3.0e4, 0.0] };
        let file = ScenarioFile::new(&Scenario::new(0, "sun", first).text().replacen("start = 0", &format!("start = {utc:?}"), 1));
        let mut probe = Probe { program: Program::start(helio(), &["drive", file.path()], "helio.drive.1"), _file: file };
        whole(&probe.program.ask(&json!({"do": "truth", "from": "sun"})), "clock")
    }

    /// Moves the clock in one call, without looking ahead.
    pub fn advance(&mut self, until: Ticks) {
        self.clock(&json!({"do": "advance", "until": until}), until);
    }

    pub fn advance_looking_ahead(&mut self, until: Ticks, look_ahead: Ticks) {
        self.clock(&json!({"do": "advance", "until": until, "look_ahead": look_ahead}), until);
    }

    /// Moves the clock as the game does at this warp factor, and tells in how many calls.
    pub fn advance_at_warp(&mut self, until: Ticks, warp: u32) -> Ticks {
        self.clock(&json!({"do": "advance", "until": until, "warp": warp}), until)
    }

    /// How many calls it took.
    fn clock(&mut self, request: &Value, until: Ticks) -> Ticks {
        let answer = self.program.ask(request);
        let clock = whole(&answer, "clock");
        if clock != until {
            panic!("{request} left the clock at {clock}");
        }
        whole(&answer, "calls")
    }

    /// Keeps the craft's numbers about this body, or lets the spheres of influence choose again.
    pub fn hold(&mut self, origin: Option<&str>) {
        self.program.ask(&json!({"do": "hold", "origin": origin}));
    }

    /// Where the craft really is, from this body.
    pub fn truth(&mut self, from: &str) -> State {
        state(&self.program.ask(&json!({"do": "truth", "from": from})))
    }

    /// The body that the craft's numbers are kept about.
    pub fn origin(&mut self) -> String {
        text(&self.program.ask(&json!({"do": "truth", "from": "barycenter"})), "origin").into()
    }

    /// Whether the craft still exists.
    pub fn is_gone(&mut self) -> bool {
        self.program.try_ask(&json!({"do": "truth", "from": "barycenter"})).get("error").is_some()
    }

    /// The answer to any line, right or wrong.
    pub fn answer(&mut self, line: &str) -> Value {
        self.program.answer(line)
    }

    /// What it says of itself now.
    pub fn seen(&mut self) -> Seen {
        Seen { hash: self.hash(), flown: format!("{:?} {} {:?}", self.truth("barycenter"), self.origin(), self.events()) }
    }

    pub fn body(&mut self, name: &str, from: &str, at: Ticks) -> State {
        state(&self.program.ask(&json!({"do": "body", "name": name, "from": from, "at": at})))
    }

    pub fn axes(&mut self, body: &str, at: Ticks) -> [Vector; 3] {
        let answer = self.program.ask(&json!({"do": "axes", "body": body, "at": at}));
        [0, 1, 2].map(|i| numbers(&answer["axes"][i]))
    }

    pub fn ticks(&mut self, utc: &str) -> Ticks {
        whole(&self.program.ask(&json!({"do": "ticks", "utc": utc})), "ticks")
    }

    pub fn hash(&mut self) -> String {
        text(&self.program.ask(&json!({"do": "hash"})), "hash").into()
    }

    pub fn events(&mut self) -> Vec<Event> {
        let answer = self.program.ask(&json!({"do": "events"}));
        let event = |e: &Value| Event { at: whole(e, "at"), kind: text(e, "kind").into(), body: text(e, "body").into() };
        list(&answer, "events").iter().map(event).collect()
    }
}

fn state(answer: &Value) -> State {
    State { r: numbers(&answer["r"]), v: numbers(&answer["v"]) }
}
