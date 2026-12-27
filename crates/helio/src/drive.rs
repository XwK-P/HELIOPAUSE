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
            let (state, origin) = probe.truth(frame(sky, &from)?).ok_or("The craft is gone.")?;
            let mut answer = told(state);
            answer["clock"] = json!(probe.clock().0);
            answer["origin"] = json!(sky.body(origin).name);
            Ok(answer)
        }
        Request::Body { name, from, at } => Ok(told(sky.state(body(sky, &name)?, frame(sky, &from)?, known(sky, SimTime(at))?.into()))),
        Request::Axes { body: name, at } => {
            // The axes belong to the planet and not to its system.
            let planet = |full: &str| full.strip_suffix(" system").unwrap_or(full) == name;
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
