//! `helio drive`: requests in, answers out, one JSON object per line (conformance/ground/README.md).

use std::io::{BufRead, Write};

use helio_frames::State;
use helio_sched::What;
use helio_time::{SimDuration, SimTime};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};
use sim_orbit::EventKind;

use crate::probe::Probe;
use crate::scenario::{Scenario, body, frame, known, utc};

// Each has braces, because an unknown key beside a plain name would not be refused.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
enum Request {
    Advance {
        until: i64,
        #[serde(default)]
        look_ahead: i64,
        warp: Option<f64>,
    },
    Hash {},
    Events {},
    Hold {
        // `null` means something, so the key may not be left out.
        #[serde(deserialize_with = "maybe")]
        origin: Option<String>,
    },
    Truth {
        from: String,
    },
    Body {
        name: String,
        from: String,
        at: i64,
    },
    Axes {
        body: String,
        at: i64,
    },
    Ticks {
        utc: String,
    },
}

fn maybe<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(d)
}

/// Answers each line until there are no more.
pub fn drive(path: &str) -> Result<(), String> {
    let mut probe = Probe::new(&Scenario::read(path)?);
    say(&json!({"protocol": "helio.drive.1"}))?;
    for line in std::io::stdin().lock().split(b'\n') {
        let line = line.map_err(|e| format!("The input can't be read: {e}."))?;
        say(&answer(&mut probe, &line).unwrap_or_else(|e| json!({ "error": e })))?;
    }
    Ok(())
}

fn say(answer: &Value) -> Result<(), String> {
    let mut output = std::io::stdout().lock();
    writeln!(output, "{answer}").and_then(|()| output.flush()).map_err(|e| format!("The answer can't be written: {e}."))
}

fn answer(probe: &mut Probe, line: &[u8]) -> Result<Value, String> {
    let request: Map<String, Value> = serde_json::from_slice(line).map_err(|e| format!("This is not a JSON object: {e}."))?;
    let request = serde_json::from_value(Value::Object(request)).map_err(|e| format!("This request is not one of ours: {e}."))?;
    carry_out(probe, request)
}

fn carry_out(probe: &mut Probe, request: Request) -> Result<Value, String> {
    let sky = probe.sky();
    match request {
        Request::Advance { until, look_ahead, warp } => {
            let until = known(sky, SimTime(until))?;
            advance(probe, until, look_ahead, warp)
        }
        Request::Hash {} => Ok(json!({"hash": format!("{:016x}", probe.runner.hash().0)})),
        Request::Events {} => Ok(events(probe)),
        Request::Hold { origin } => {
            let origin = origin.map(|name| body(sky, &name)).transpose()?;
            probe.hold(origin)?;
            Ok(json!({"clock": probe.clock().0}))
        }
        Request::Truth { from } => {
            let (state, origin) = probe.truth(frame(sky, &from)?)?;
            let mut answer = told(state);
            answer["clock"] = json!(probe.clock().0);
            answer["origin"] = json!(sky.body(origin).name);
            Ok(answer)
        }
        Request::Body { name, from, at } => Ok(told(sky.state(body(sky, &name)?, frame(sky, &from)?, known(sky, SimTime(at))?.into()))),
        Request::Axes { body: name, at } => {
            // The axes belong to the planet and not to its system.
            let planet = |full: &str| full == name || full.strip_suffix(" system") == Some(&name);
            let (id, _) = sky.bodies().find(|(_, body)| planet(&body.name)).ok_or(format!("There is no body called {name}."))?;
            let axes = sky.axes(id, known(sky, SimTime(at))?.into());
            Ok(json!({"axes": [axes.prime.to_array(), axes.east.to_array(), axes.pole.to_array()]}))
        }
        Request::Ticks { utc: date } => Ok(json!({"ticks": utc(&date)?.0})),
    }
}

fn advance(probe: &mut Probe, until: SimTime, look_ahead: i64, warp: Option<f64>) -> Result<Value, String> {
    if !until.is_on_grid() {
        return Err("The clock only stops at whole hundredths of a second.".into());
    }
    if until < probe.clock() {
        return Err("The clock is past that time.".into());
    }
    if warp.is_some_and(|warp| !(warp.is_finite() && warp > 0.0)) {
        return Err("The warp factor is not above zero.".into());
    }
    if !(0..=i64::MAX / 4).contains(&look_ahead) {
        return Err("Nobody can look ahead that far.".into());
    }
    let calls = probe.advance(until, warp, SimDuration(look_ahead))?;
    Ok(json!({"clock": probe.clock().0, "calls": calls}))
}

fn events(probe: &Probe) -> Value {
    let told = |event: &helio_sched::Event| {
        let What::Flight(kind, body) = event.what else { return None };
        Some(json!({"at": event.at.0, "kind": name(kind), "body": probe.sky().body(body).name}))
    };
    json!({"events": probe.events.iter().filter_map(told).collect::<Vec<_>>()})
}

fn name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Periapsis => "periapsis",
        EventKind::Apoapsis => "apoapsis",
        EventKind::AscendingNode => "ascending node",
        EventKind::DescendingNode => "descending node",
        EventKind::Enter => "enter",
        EventKind::Leave => "leave",
        EventKind::Closest => "closest",
        EventKind::Impact => "impact",
    }
}

fn told(state: State) -> Value {
    json!({"r": state.r.to_array(), "v": state.v.to_array()})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::tests::GOOD;

    /// A probe that starts at time zero.
    fn probe() -> Probe {
        Probe::new(&Scenario::from_text(&GOOD.replace("\"1977-09-05T12:56:00Z\"", "0")).expect("it can be used"))
    }

    fn ask(probe: &mut Probe, request: &str) -> Result<Value, String> {
        answer(probe, request.as_bytes())
    }

    #[test]
    fn a_warp_factor_is_sixty_calls_a_second() {
        // At 0.5 times real time each goes 1/120 s further, which is less than a grid time. At 0.600003 it is a little more.
        for (warp, calls) in [("0.5", 100), ("0.6", 100), ("0.600003", 50), ("1", 50), ("60", 1), ("1e9", 1)] {
            let answer = ask(&mut probe(), &format!("{{\"do\":\"advance\",\"until\":10000000,\"warp\":{warp}}}"));
            assert_eq!(answer, Ok(json!({"clock": 10_000_000, "calls": calls})), "at {warp}");
        }
    }

    /// It hits the rock after 2,000 s. The clock stops a minute before, and going on from there is no call of its own.
    #[test]
    fn a_stop_for_danger_is_no_call_of_its_own() {
        for (warp, calls) in [("", 1), (",\"warp\":60", 3000)] {
            let text = GOOD.replace("\"1977-09-05T12:56:00Z\"", "0").replace("v = [0, 0, 0]", "v = [-1000, 0, 0]");
            let mut probe = Probe::new(&Scenario::from_text(&text).expect("it can be used"));
            let answer = ask(&mut probe, &format!("{{\"do\":\"advance\",\"until\":30000000000{warp}}}"));
            assert_eq!(answer, Ok(json!({"clock": 30_000_000_000_i64, "calls": calls})), "with {warp}");
            assert!(probe.events.iter().any(|event| matches!(event.what, What::Flight(EventKind::Impact, _))));
        }
    }

    #[test]
    fn looks_as_far_ahead_as_asked() {
        let work = |look_ahead: &str| {
            let mut probe = probe();
            ask(&mut probe, &format!("{{\"do\":\"advance\",\"until\":100000{look_ahead}}}")).expect("it can");
            probe.runner.evaluations()
        };
        assert_eq!(work(""), work(",\"look_ahead\":0"));
        assert!(work(",\"look_ahead\":864000000000000") > work(""));
    }

    #[test]
    fn averages_are_allowed_above_a_warp_factor_of_100_000() {
        let mut probe = probe();
        for (until, warp, allowed) in [(1, ",\"warp\":100000", false), (2, ",\"warp\":100001", true), (3, "", false)] {
            ask(&mut probe, &format!("{{\"do\":\"advance\",\"until\":{until}0000000{warp}}}")).expect("it can");
            assert_eq!(probe.runner.world().allow_campaign, allowed, "with {warp}");
        }
    }

    #[test]
    fn a_craft_that_is_gone_has_no_place_and_takes_no_command() {
        let mut scenario = Scenario::from_text(GOOD).expect("it can be used");
        scenario.world.crafts.0.clear();
        let mut probe = Probe::new(&scenario);
        for request in ["{\"do\":\"truth\",\"from\":\"rock\"}", "{\"do\":\"hold\",\"origin\":\"rock\"}"] {
            assert_eq!(ask(&mut probe, request), Err("The craft is gone.".into()));
        }
    }

    /// The page knows no such event.
    #[test]
    fn a_refused_command_is_not_among_the_events() {
        let mut probe = probe();
        probe.hold(Some(helio_frames::BodyId(9))).expect("only the sky knows");
        ask(&mut probe, "{\"do\":\"advance\",\"until\":10000000}").expect("it can");
        assert_eq!(probe.events.iter().map(|event| event.what).collect::<Vec<_>>(), [What::Refused(helio_sched::Refusal::NoSuchThing)]);
        assert_eq!(ask(&mut probe, "{\"do\":\"events\"}"), Ok(json!({"events": []})));
    }

    #[test]
    fn a_planet_has_axes_and_a_body_may_be_called_a_system() {
        let text = GOOD.replace("\"rock\"", "\"rock system\"");
        let mut probe = Probe::new(&Scenario::from_text(&text).expect("it can be used"));
        for (name, is_known) in [("rock", true), ("rock system", true), ("star", true), ("star system", false)] {
            let answer = ask(&mut probe, &format!("{{\"do\":\"axes\",\"body\":\"{name}\",\"at\":0}}"));
            assert_eq!(answer.is_ok(), is_known, "{name}");
        }
    }

    #[test]
    fn refuses_what_makes_no_sense_and_goes_on() {
        let mut probe = probe();
        for more in ["\"until\":1", "\"until\":-100000", "\"until\":100000,\"warp\":0", "\"until\":100000,\"warp\":-1", "\"until\":100000,\"look_ahead\":-1"] {
            assert!(ask(&mut probe, &format!("{{\"do\":\"advance\",{more}}}")).is_err(), "{more}");
        }
        assert_eq!(ask(&mut probe, "{\"do\":\"advance\",\"until\":0}"), Ok(json!({"clock": 0, "calls": 0})));
    }
}
