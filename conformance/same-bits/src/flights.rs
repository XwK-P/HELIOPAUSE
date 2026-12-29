//! The flights of the probe, through the headless program: every day or minute its hash, its place and what the clock did.

use std::path::Path;

use conformance_ground::{DAY, SECOND, Ticks};
use serde_json::json;

use crate::machine::{repository, run};
use crate::maths::fingerprint;
use crate::sheet::Answer;

pub type Job = Box<dyn FnOnce() -> Result<Vec<Answer>, String> + Send>;

const FOLDER: &str = "conformance/same-bits/flights";
const HOUR: Ticks = 3600 * SECOND;
const MINUTE: Ticks = 60 * SECOND;

/// One flight. Its file has its start in written-out numbers, because the system's own sine would already differ.
struct Flight {
    name: &'static str,
    /// Without its ending.
    file: &'static str,
    /// The time at which the file starts.
    start: Ticks,
    /// The body that its place is measured from.
    from: &'static str,
    /// The time between two looks, its name, and how many looks there are.
    each: Ticks,
    unit: &'static str,
    looks: i64,
    way: Way,
}

#[derive(Clone, Copy)]
enum Way {
    /// One call from look to look.
    Plain,
    /// Searching a month ahead for events.
    LookAhead,
    /// With the calls of the driver at this warp factor.
    Warp(u32),
    /// The numbers are kept about the Earth, the Moon and the Sun in turn, a sixth of the flight each, and then freely.
    InTurn,
}

const J2000: Ticks = 0;
const VOYAGER: Ticks = -5_994_864_000_000_000;
const ORION: Ticks = 7_226_928_000_000_000;

#[rustfmt::skip]
const FLIGHTS: [Flight; 17] = [
    Flight { name: "past 120 au", file: "past-120-au", start: VOYAGER, from: "sun", each: 10 * DAY, unit: "day", looks: 1278, way: Way::Plain },
    Flight { name: "past 120 au at the fastest warp", file: "past-120-au", start: VOYAGER, from: "sun", each: 90 * DAY, unit: "day", looks: 142, way: Way::Warp(10_000_000) },
    Flight { name: "a year between the planets", file: "inner-cruise", start: 6_502_896_000_000_000, from: "sun", each: 2 * DAY, unit: "day", looks: 182, way: Way::Plain },
    Flight { name: "round low orbit", file: "low-orbit-round", start: J2000, from: "earth", each: 10 * MINUTE, unit: "minute", looks: 144, way: Way::Plain },
    Flight { name: "oval low orbit", file: "low-orbit-oval", start: J2000, from: "earth", each: 10 * MINUTE, unit: "minute", looks: 144, way: Way::Plain },
    Flight { name: "oval low orbit in 2147", file: "low-orbit-oval-2147", start: 54_000 * DAY, from: "earth", each: 10 * MINUTE, unit: "minute", looks: 144, way: Way::Plain },
    Flight { name: "transfer orbit", file: "transfer", start: J2000, from: "earth", each: HOUR, unit: "hour", looks: 72, way: Way::Plain },
    Flight { name: "transfer orbit, turned", file: "transfer-turned", start: J2000, from: "earth", each: HOUR, unit: "hour", looks: 72, way: Way::Plain },
    Flight { name: "20 turns of Mercury", file: "mercury", start: J2000, from: "sun", each: 10 * DAY, unit: "day", looks: 176, way: Way::Plain },
    Flight { name: "past the moon", file: "past-the-moon", start: -9_791_280_000_000_000, from: "moon", each: HOUR, unit: "hour", looks: 96, way: Way::LookAhead },
    Flight { name: "into the moon", file: "into-the-moon", start: -9_791_280_000_000_000, from: "moon", each: HOUR, unit: "hour", looks: 72, way: Way::LookAhead },
    Flight { name: "past the earth", file: "past-the-earth", start: 31_691_952_000_000_000, from: "earth", each: 4 * HOUR, unit: "hour", looks: 96, way: Way::LookAhead },
    Flight { name: "into the earth", file: "into-the-earth", start: 9_837_936_000_000_000, from: "earth", each: HOUR, unit: "hour", looks: 48, way: Way::LookAhead },
    Flight { name: "past jupiter", file: "past-jupiter", start: -2_528_496_000_000_000, from: "jupiter system", each: DAY, unit: "day", looks: 90, way: Way::LookAhead },
    Flight { name: "around the sun", file: "around-the-sun", start: 3_262_896_000_000_000, from: "venus", each: 2 * DAY, unit: "day", looks: 100, way: Way::LookAhead },
    Flight { name: "around the moon", file: "around-the-moon", start: ORION, from: "moon", each: 6 * HOUR, unit: "hour", looks: 108, way: Way::Plain },
    Flight { name: "around the moon, kept about others", file: "around-the-moon", start: ORION, from: "moon", each: 6 * HOUR, unit: "hour", looks: 108, way: Way::InTurn },
];

/// A question for `helio drive`, and where its answer goes. An answer to nobody only has to come.
type Line = (String, &'static str, String);

impl Flight {
    fn path(&self) -> String {
        format!("{FOLDER}/{}.toml", self.file)
    }

    fn questions(&self) -> Vec<Line> {
        let ask = |moment: &str, what, request: serde_json::Value| (moment.to_string(), what, request.to_string());
        let mut all = Vec::new();
        for look in 0..=self.looks {
            let until = self.start + look * self.each;
            let unit = match self.unit {
                "day" => DAY,
                "hour" => HOUR,
                _ => MINUTE,
            };
            let moment = format!("{} {}", self.unit, look * self.each / unit);
            if let (Way::InTurn, Some(origin)) = (self.way, in_turn(look, self.looks)) {
                all.push(ask(&moment, "hold", json!({"do": "hold", "origin": origin})));
            }
            let advance = match self.way {
                Way::Plain | Way::InTurn => json!({"do": "advance", "until": until}),
                Way::LookAhead => json!({"do": "advance", "until": until, "look_ahead": 30 * DAY}),
                Way::Warp(warp) => json!({"do": "advance", "until": until, "warp": warp}),
            };
            all.push(ask(&moment, "clock", advance));
            all.push(ask(&moment, "hash", json!({"do": "hash"})));
            all.push(ask(&moment, "place", json!({"do": "truth", "from": self.from})));
        }
        all.push(ask("the end", "events", json!({"do": "events"})));
        all
    }

    fn fly(&self, helio: &Path) -> Result<Vec<Answer>, String> {
        let questions = self.questions();
        let file = std::fs::read_to_string(repository().join(self.path())).map_err(|e| format!("{}: {e}", self.path()))?;
        let content = fingerprint(&[file, questions.iter().map(|(_, _, request)| request.as_str()).collect::<Vec<_>>().join("\n")]);
        let mut answers = vec![Answer::new(self.name, "the file", "content", content)];
        answers.extend(driven(helio, self.name, &self.path(), questions)?);
        // The command that anybody can repeat (docs/tech/07, section 4), and what it prints.
        let until = self.start + self.looks * self.each;
        for line in run(helio, &["run", &self.path(), "--until", &until.to_string()], String::new())? {
            answers.push(Answer::new(self.name, "the end", "helio run", line));
        }
        Ok(answers)
    }
}

/// What the numbers are kept about from this look on, if that changes.
fn in_turn(look: i64, looks: i64) -> Option<Option<&'static str>> {
    let origins = [Some("earth"), Some("moon"), Some("sun"), Some("earth"), Some("moon"), None];
    let each = looks / origins.len() as i64;
    let turn = usize::try_from(look / each).ok()?;
    origins.get(turn).copied().filter(|_| look % each == 0)
}

fn driven(helio: &Path, flight: &str, file: &str, questions: Vec<Line>) -> Result<Vec<Answer>, String> {
    let input = questions.iter().map(|(_, _, request)| format!("{request}\n")).collect();
    let mut lines = run(helio, &["drive", file], input)?.into_iter().skip(1);
    let answers: Vec<Answer> = questions.iter().zip(&mut lines).map(|((moment, what, _), line)| Answer::new(flight, moment, what, line)).collect();
    if answers.len() == questions.len() && lines.next().is_none() { Ok(answers) } else { Err(format!("{flight}: helio left a question without an answer")) }
}

const BODIES: [&str; 11] =
    ["sun", "mercury", "venus", "earth", "moon", "mars system", "jupiter system", "saturn system", "uranus system", "neptune system", "pluto system"];

/// Where the planets are and how they are turned, on 40 days from 1951 to 2146, and some dates as numbers.
fn sky(helio: &Path) -> Result<Vec<Answer>, String> {
    let mut questions: Vec<Line> = Vec::new();
    for day in 0..40_i64 {
        let at: Ticks = -15_463_440_000_000_000 + day * 1_569_974_400_000_000 + 12_345_678_901;
        for body in BODIES {
            questions.push((format!("{body} at {at}"), "place", json!({"do": "body", "name": body, "from": "barycenter", "at": at}).to_string()));
            questions.push((format!("{body} at {at}"), "axes", json!({"do": "axes", "body": body, "at": at}).to_string()));
        }
    }
    for utc in [
        "1951-01-01T00:00:00Z",
        "1969-07-20T20:17:40Z",
        "1977-09-05T12:56:00.123Z",
        "1998-12-31T23:59:60Z",
        "2016-12-31T23:59:59.999Z",
        "2147-11-05T06:07:08.9Z",
    ] {
        questions.push((utc.into(), "ticks", json!({"do": "ticks", "utc": utc}).to_string()));
    }
    driven(helio, "the sky", &format!("{FOLDER}/past-120-au.toml"), questions)
}

pub fn jobs(helio: &Path) -> Vec<Job> {
    let own = |f: fn(&Path) -> Result<Vec<Answer>, String>| -> Job {
        let helio = helio.to_path_buf();
        Box::new(move || f(&helio))
    };
    let flights = FLIGHTS.iter().map(|flight| -> Job {
        let helio = helio.to_path_buf();
        Box::new(move || flight.fly(&helio))
    });
    flights.chain([own(sky)]).collect()
}
