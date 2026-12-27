//! TST-06: `helio drive` answers a wrong request with an error, changes nothing and goes on.

use conformance_ground::probe::{FIRST, IN_LUNAR_ORBIT, LAST, ORION, Probe, Scenario};
use conformance_ground::{DAY, GRID, Ticks};
use conformance_register::report;
use serde_json::{Value, json};

/// Lines that can't be carried out when the clock is at `now` in the real sky.
fn wrong(now: Ticks) -> Vec<String> {
    let body = |name: &str, from: &str, at: Ticks| json!({"do": "body", "name": name, "from": from, "at": at});
    let requests = [
        json!([]),
        json!({}),
        json!({"until": now + DAY}),
        json!({"do": "dance"}),
        json!({"do": "hash", "color": "red"}),
        json!({"do": "advance"}),
        json!({"do": "advance", "until": "soon"}),
        json!({"do": "advance", "until": now + DAY, "speed": 5}),
        // Between two grid times, before the clock, and after the planets are known.
        json!({"do": "advance", "until": now + DAY + 1}),
        json!({"do": "advance", "until": now - GRID}),
        json!({"do": "advance", "until": LAST + GRID}),
        json!({"do": "hold"}),
        json!({"do": "hold", "origin": "vulcan"}),
        json!({"do": "truth"}),
        json!({"do": "truth", "from": "vulcan"}),
        body("vulcan", "sun", now),
        body("moon", "vulcan", now),
        body("moon", "earth", FIRST - GRID),
        body("moon", "earth", LAST + GRID),
        json!({"do": "axes", "body": "vulcan", "at": now}),
        // A day, a leap second and a form that don't exist.
        json!({"do": "ticks", "utc": "1999-02-30T00:00:00Z"}),
        json!({"do": "ticks", "utc": "1999-12-31T23:59:60Z"}),
        json!({"do": "ticks", "utc": "tomorrow"}),
    ];
    let lines = requests.iter().map(Value::to_string);
    lines.chain(["advance".into(), "{\"do\":\"hash\"".into()]).collect()
}

#[test]
fn refuses_wrong_requests() {
    let mut probe = Probe::fly(&Scenario::new(IN_LUNAR_ORBIT, "earth", ORION));
    let now = IN_LUNAR_ORBIT + DAY;
    probe.hold(Some("moon"));
    probe.advance(now);
    let mut before = probe.seen();
    let mut accepted = 0;
    for line in wrong(now) {
        let refused = probe.answer(&line)["error"].is_string();
        let after = probe.seen();
        if !refused || after != before {
            println!("{line} was carried out");
            accepted += 1;
        }
        before = after;
    }
    // It must still fly.
    probe.advance(now + DAY);
    report("TST-06", "wrong requests to helio drive that get no error or change something", f64::from(accepted));
}
