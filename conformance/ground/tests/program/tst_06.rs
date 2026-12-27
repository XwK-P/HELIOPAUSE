//! TST-06: `helio` ends with the exit code that docs/tech/07 gives each outcome.

use conformance_ground::kepler::{Ellipse, State, at_periapsis};
use conformance_ground::probe::{Body, EARTH, FIRST, LAST, ORION, Scenario, ScenarioFile};
use conformance_ground::program::run;
use conformance_ground::vector::distance;
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::report;
use serde_json::Value;

/// How long each flight takes that gets to its end, in seconds.
const END: i64 = 3 * 3600;
/// A second place to measure from. It hardly pulls.
const BEACON: Body = Body { name: "beacon", gm: 1.0, radius: 1.0, sphere: Some(1.0e3), at: [6.0e7, 8.0e7, 0.0] };

/// An orbit of the Earth from 400 km up to 4,000 km. After `END` the craft is not as high as at the start.
fn first() -> State {
    at_periapsis(EARTH.radius + 400e3, EARTH.radius + 4000e3, 0.9, 0.0, 0.0, EARTH.gm)
}

fn orbit() -> String {
    Scenario::new(0, "earth", first()).among(vec![EARTH, BEACON]).text()
}

/// Somewhere in the real sky.
fn among_the_planets(start: Ticks) -> String {
    Scenario::new(start, "earth", ORION).text()
}

/// Whether the craft ends within a distance of a body.
struct Check {
    from: Body,
    below: f64,
    state: &'static str,
}

impl Check {
    fn text(&self) -> String {
        let Check { from: Body { name, .. }, below, state } = self;
        format!("\n[[check]]\nid = \"near-{name}\"\nquantity = \"distance\"\nfrom = \"{name}\"\nbelow = {below:?}\nstate = \"{state}\"\n")
    }

    /// Whether this is its result.
    fn is_told(&self, result: &Value) -> bool {
        let Some(value) = result["value"].as_f64() else { return false };
        let there = distance(Ellipse::through(first(), EARTH.gm).after(END as f64).r, self.from.at);
        let is_right = (value - there).abs() < 100.0; // not a limit: whether it is this distance and no other
        let status = if value < self.below { "pass" } else { "fail" }; // not a limit: what the program must say
        is_right && result["check"] == format!("near-{}", self.from.name) && result["status"] == status
    }
}

/// The exit code of `helio run`. Its output must be lines of JSON whatever happens.
///
/// A flight that gets to its end must also have written the result of each of its checks, in their order.
fn code(scenario: &str, checks: &[Check], options: &[&str]) -> Option<i32> {
    let file = ScenarioFile::new(&checks.iter().fold(scenario.to_string(), |text, check| text + &check.text()));
    let (code, text) = run(&[&["run", file.path()], options].concat());
    let results: Option<Vec<Value>> = text.lines().map(|line| serde_json::from_str(line).ok()).collect();
    let told = |results: Vec<Value>| results.len() == checks.len() && results.iter().zip(checks).all(|(result, check)| check.is_told(result));
    if results.is_some_and(|results| ![Some(0), Some(1)].contains(&code) || told(results)) {
        return code;
    }
    println!("these aren't the results of {} checks in JSON: {text}", checks.len());
    None
}

/// The exit code of `helio drive` when nobody asks it anything.
fn drive(scenario: &str) -> Option<i32> {
    run(&["drive", ScenarioFile::new(scenario).path()]).0
}

#[test]
fn ends_with_the_documented_code() {
    let orbit = orbit();
    let end = (END * SECOND).to_string();
    let long = (30_000 * DAY).to_string();
    let until = ["--until", end.as_str()];
    let near = || Check { from: EARTH, below: 1.2e7, state: "passing" };
    let off = |state| Check { from: EARTH, below: 1.0, state };
    let far = || Check { from: BEACON, below: 1.2e8, state: "passing" };
    let but = |what: &str, instead: &str| code(&format!("{orbit}{}", near().text().replace(what, instead)), &[], &until);
    let with = |options: &[&str]| code(&orbit, &[near()], &[&until, options].concat());
    let outcomes = [
        ("no check", 0, code(&orbit, &[], &until)),
        ("a check that holds", 0, with(&[])),
        ("a target that fails", 0, code(&orbit, &[off("target")], &until)),
        ("a check that fails", 1, code(&orbit, &[off("passing")], &until)),
        ("three checks, and the second fails", 1, code(&orbit, &[far(), off("passing"), near()], &until)),
        ("a check of an unknown quantity", 2, but("\"distance\"", "\"color\"")),
        ("a check from an unknown body", 2, but("\"earth\"", "\"vulcan\"")),
        ("a check with an unknown state", 2, but("\"passing\"", "\"pasing\"")),
        ("a check with an unknown key", 2, but("\nbelow", "\ncolor = 1.0\nbelow")),
        ("a check without a limit", 2, but("\nbelow", "\n# below")),
        ("not TOML", 2, code("start = = 0", &[], &until)),
        ("an unknown key", 2, code(&format!("color = \"red\"\n{orbit}"), &[], &until)),
        ("an unknown body", 2, code(&orbit.replace("about = \"earth\"", "about = \"vulcan\""), &[], &until)),
        ("a mass that is not a number", 2, code(&orbit.replace("mass = 1000.0", "mass = nan"), &[], &until)),
        ("no velocity", 2, code(&orbit.replace("\nv = ", "\n# v = "), &[], &until)),
        ("an unknown option", 2, with(&["--warp-drive"])),
        ("an end before the start", 2, code(&orbit, &[], &["--until", "-100000"])),
        ("no such file", 2, run(&["run", "no-such-file.toml", "--until", &end]).0),
        ("a crash", 3, with(&["--crash-at", "36000000000"])),
        ("too much work", 4, with(&["--work", "100"])),
        ("a crash that never comes", 0, with(&["--crash-at", &long])),
        ("less work than allowed", 0, with(&["--work", "10000000"])),
        ("less time than allowed", 0, with(&["--seconds", "100"])),
        ("a start before the planets are known", 2, code(&among_the_planets(FIRST - GRID), &[], &["--until", &FIRST.to_string()])),
        ("an end after they are known", 2, code(&among_the_planets(LAST - DAY), &[], &["--until", &(LAST + GRID).to_string()])),
        ("the last day they are known", 0, code(&among_the_planets(LAST - DAY), &[], &["--until", &LAST.to_string()])),
        ("driving until the input ends", 0, drive(&orbit)),
        ("driving with an unknown key", 2, drive(&format!("color = \"red\"\n{orbit}"))),
        ("too much time", 5, code(&orbit, &[near()], &["--until", &long, "--seconds", "1"])),
    ];
    let wrong = outcomes.iter().filter(|(what, wanted, got)| {
        let wrong = *got != Some(*wanted);
        if wrong {
            println!("{what}: {got:?} instead of {wanted}");
        }
        wrong
    });
    report("TST-06", "outcomes that end with another exit code than documented", wrong.count() as f64);
}
