//! TST-06: `helio` ends with the exit code that docs/tech/07 gives each outcome.

use conformance_ground::kepler::at_periapsis;
use conformance_ground::probe::{EARTH, FIRST, LAST, ORION, Scenario, ScenarioFile};
use conformance_ground::program::run;
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::report;
use serde_json::Value;

/// Two orbits of the Earth, high enough that no check can depend on where they end.
fn orbit() -> String {
    let first = at_periapsis(EARTH.radius + 400e3, EARTH.radius + 500e3, 0.9, 0.0, 0.0, EARTH.gm);
    Scenario::new(0, "earth", first).among(vec![EARTH]).text()
}

/// Somewhere in the real sky.
fn among_the_planets(start: Ticks) -> String {
    Scenario::new(start, "earth", ORION).text()
}

fn check(below: f64, state: &str) -> String {
    format!("\n[[check]]\nid = \"near-earth\"\nquantity = \"distance\"\nfrom = \"earth\"\nbelow = {below:?}\nstate = \"{state}\"\n")
}

/// The exit code of `helio run`. Its output must be lines of JSON whatever happens.
///
/// A flight that gets to its end must also have written the result of each of its checks, in their order.
fn code(scenario: &str, options: &[&str]) -> Option<i32> {
    let file = ScenarioFile::new(scenario);
    let (code, text) = run(&[&["run", file.path()], options].concat());
    let results: Option<Vec<Value>> = text.lines().map(|line| serde_json::from_str(line).ok()).collect();
    let limits: Vec<f64> = scenario.lines().filter_map(|line| line.strip_prefix("below = ")).map(|limit| limit.parse().expect("a number")).collect();
    let told = |results: Vec<Value>| results.len() == limits.len() && results.iter().zip(&limits).all(|(result, limit)| tells(result, *limit));
    if results.is_some_and(|results| ![Some(0), Some(1)].contains(&code) || told(results)) {
        return code;
    }
    println!("these aren't the results of {} checks in JSON: {text}", limits.len());
    None
}

/// Whether this is the result of `check` on `orbit`, which stays between 400 and 500 km above the ground.
fn tells(result: &Value, limit: f64) -> bool {
    let Some(value) = result["value"].as_f64() else { return false };
    let is_there = EARTH.radius + 390e3 < value && value < EARTH.radius + 510e3; // not a limit: whether it is the distance at all
    let status = if value < limit { "pass" } else { "fail" }; // not a limit: what the program must say
    is_there && result["check"] == "near-earth" && result["status"] == status
}

/// The exit code of `helio drive` when nobody asks it anything.
fn drive(scenario: &str) -> Option<i32> {
    run(&["drive", ScenarioFile::new(scenario).path()]).0
}

#[test]
fn ends_with_the_documented_code() {
    let orbit = orbit();
    let hours = (3 * 3600 * SECOND).to_string();
    let long = (30_000 * DAY).to_string();
    let until = ["--until", hours.as_str()];
    let near = check(1.0e7, "passing");
    let outcomes = [
        ("no check", 0, code(&orbit, &until)),
        ("a check that holds", 0, code(&format!("{orbit}{near}"), &until)),
        ("a target that fails", 0, code(&format!("{orbit}{}", check(1.0, "target")), &until)),
        ("a check that fails", 1, code(&format!("{orbit}{}", check(1.0, "passing")), &until)),
        ("one that holds and one that fails", 1, code(&format!("{orbit}{near}{}", check(1.0, "passing")), &until)),
        ("not TOML", 2, code("start = = 0", &until)),
        ("an unknown key", 2, code(&format!("colour = \"red\"\n{orbit}"), &until)),
        ("an unknown body", 2, code(&orbit.replace("about = \"earth\"", "about = \"vulcan\""), &until)),
        ("a mass that is not a number", 2, code(&orbit.replace("mass = 1000.0", "mass = nan"), &until)),
        ("no velocity", 2, code(&orbit.replace("\nv = ", "\n# v = "), &until)),
        ("an unknown option", 2, code(&orbit, &["--until", &hours, "--warp-drive"])),
        ("an end before the start", 2, code(&orbit, &["--until", "-100000"])),
        ("no such file", 2, run(&["run", "no-such-file.toml", "--until", &hours]).0),
        ("a crash", 3, code(&format!("{orbit}{near}"), &["--until", &hours, "--crash-at", "36000000000"])),
        ("too much work", 4, code(&format!("{orbit}{near}"), &["--until", &hours, "--work", "100"])),
        ("a crash that never comes", 0, code(&format!("{orbit}{near}"), &["--until", &hours, "--crash-at", &long])),
        ("less work than allowed", 0, code(&format!("{orbit}{near}"), &["--until", &hours, "--work", "10000000"])),
        ("less time than allowed", 0, code(&format!("{orbit}{near}"), &["--until", &hours, "--seconds", "100"])),
        ("a start before the planets are known", 2, code(&among_the_planets(FIRST - GRID), &["--until", &FIRST.to_string()])),
        ("an end after they are known", 2, code(&among_the_planets(LAST - DAY), &["--until", &(LAST + GRID).to_string()])),
        ("the last day they are known", 0, code(&among_the_planets(LAST - DAY), &["--until", &LAST.to_string()])),
        ("driving until the input ends", 0, drive(&orbit)),
        ("driving with an unknown key", 2, drive(&format!("colour = \"red\"\n{orbit}"))),
        ("too much time", 5, code(&format!("{orbit}{near}"), &["--until", &long, "--seconds", "1"])),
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
