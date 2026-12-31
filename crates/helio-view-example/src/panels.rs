//! What stands at the foot of the right column: the gate until the go, and the result after the end.

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_record::{Band, BandHash, CallOutcome, CallQuantity, CallValue, ChannelId, EventId, Phrase, Quantity, RunId, Said, Value};
use helio_view::console::{Answer, Choice, CountPanel, Free, GatePanel, GateRow, GateState, Live, Panel, ResultPanel, RowForm, RowLimit, RowState, WayBack};
use helio_view::{CallLine, CallPanel};

use crate::article::{BAR, ENGINE};
use crate::{Recording, length, moment, page};

pub const COUNT_GATE: EventId = EventId(40);
pub const GO_GATE: EventId = EventId(52);

pub fn quantity(value: f64, quantity: Quantity) -> Said {
    Said::Quantity(value, quantity)
}

/// No prediction stands behind this number. It only has to be the same in both panels of a firing.
fn prediction(recording: Recording) -> BandHash {
    BandHash(1_000 + recording.test().0)
}

/// "Runs at" and "Stops after", the one first that the plan asks.
pub fn calls(recording: Recording, locked: bool) -> Vec<CallPanel> {
    let number = CallValue::Number;
    let seconds = if recording == Recording::LostEngine { 59.0 } else { 30.2 };
    let call = |quantity, plan: f64, half: f64, range: [f64; 2], step: f64| CallPanel {
        quantity,
        shown: false,
        plan: number(plan),
        moved: None,
        band: [number(plan - half), number(plan + half)],
        range: range.map(number),
        step: Some(step),
        locked: None,
    };
    let runs_at = call(CallQuantity::RunsAt, 16.0 * BAR, 0.33 * BAR, [0.0, 20.0 * BAR], 0.1 * BAR);
    let stops_after = call(CallQuantity::StopsAfter, seconds, 0.4, [0.0, recording.planned() + 10.0], 0.1);
    let mut calls = match recording {
        Recording::FirstFiring => vec![runs_at, stops_after],
        Recording::LostEngine => vec![stops_after, runs_at],
    };
    calls[0].shown = true;
    if locked {
        calls.truncate(1);
        calls[0].locked = Some(calls[0].plan);
    }
    calls
}

pub fn count(recording: Recording) -> CountPanel {
    let long = recording == Recording::LostEngine;
    let plan = Phrase::new("plan.run-for").with("value", quantity(70.0, Quantity::TIME)).with("default", quantity(30.0, Quantity::TIME));
    let oxygen = Phrase::new("line.left").with("part", Said::Name("oxygen".into())).with("short", quantity(269.0, Quantity::MASS));
    let alcohol = Phrase::new("line.left").with("part", Said::Name("alcohol".into())).with("short", quantity(206.0, Quantity::MASS));
    let closest = Phrase::new("line.closest").with("line", Said::Name("engine.chug".into())).with("used", quantity(0.83, Quantity::RATIO));
    CountPanel {
        title: Phrase::new("count.title"),
        article: Phrase::new("count.article").with("engine", Said::Count(7)).with("oxygen", Said::Count(1)).with("alcohol", Said::Count(2)),
        text: Phrase::new("text.base.static-fire"),
        plan: vec![if long { plan } else { Phrase::new("plan.all-default").with("number", Said::Count(8)) }],
        limits: if long { vec![oxygen, alcohol] } else { vec![closest] },
        costs: vec![
            Phrase::new("count.hours").with("before", Said::Count(384)).with("after", Said::Count(344)),
            Phrase::new("count.if-it-breaks").with("days", Said::Count(2)).with("exploded", Said::Count(19)),
        ],
        inquiries: Vec::new(),
        calls: calls(recording, false),
        prediction: Some(prediction(recording)),
        refused: None,
    }
}

fn gate(recording: Recording, t: f64) -> GatePanel {
    let times = recording.times();
    let level = helio_math::clamp((t + 209.0) / 156.0, 0.0, 1.0) * 0.97;
    let row = |channel: &str, limit: RowLimit, live: f64, planned: f64, goes: bool| GateRow {
        state: if goes { RowState::Go } else { RowState::NoGo },
        form: RowForm::Limit {
            channel: ChannelId::new(channel),
            limit,
            live: Live::Value(Value::from(live)),
            planned: Some(planned),
            band: Some(Band { low: planned * 0.99, high: planned * 1.01 }),
        },
    };
    let full = t >= times.gate_opens;
    let rows = vec![
        row("oxygen.level", RowLimit::Within(0.97, 0.01), level, 0.97, full),
        row("alcohol.level", RowLimit::Within(0.97, 0.01), level, 0.97, full),
        row("stand.nitrogen_pressure", RowLimit::Over(150.0 * BAR), 200.0 * BAR, 200.0 * BAR, true),
    ];
    let answered = t >= times.go;
    let state = match t {
        _ if answered => GateState::Answered,
        _ if full => GateState::Go,
        _ => GateState::Shut,
    };
    let next = match state {
        GateState::Shut => Phrase::new("gate.opens-in").with("time", Said::Time(length(times.gate_opens - t))),
        GateState::Answered => Phrase::new("gate.go-given"),
        _ => Phrase::new("gate.waits"),
    };
    let short = Phrase::new("line.left").with("part", Said::Name("oxygen".into())).with("short", quantity(269.0, Quantity::MASS));
    let wear = Phrase::new("gate.wear").with("engine", Said::Count(7)).with("from", quantity(0.0, Quantity::WEAR)).with("to", quantity(0.22, Quantity::WEAR));
    GatePanel {
        run: RunId(recording.test().0),
        line: 68,
        title: "Go for firing".into(),
        state,
        rows,
        next,
        way_out: Phrase::new("gate.no-go").with("note", Said::Text("Draining both tanks.".into())),
        time_left: (state == GateState::Go).then(|| length(7_200.0 - (t - times.gate_opens))),
        spends: if recording == Recording::LostEngine { vec![short, wear] } else { vec![wear] },
        calls: calls(recording, answered),
        prediction: Some(prediction(recording)),
        guarded: true,
        answer: answered.then(|| (Answer::Go, moment(recording.zero(), times.go))),
    }
}

fn back(gate: EventId, key: &str, recording: Recording, seconds: f64) -> WayBack {
    let at = moment(recording.zero(), seconds);
    let does = Choice { words: vec![Phrase::new("choice.go-back").with("gate", Said::Name(key.into())).with("date", Said::Date(at))] };
    WayBack { gate, title: Phrase::new(&alloc::format!("choice.to-the-{key}")), at, does }
}

pub fn call_line(recording: Recording) -> CallLine {
    let call = calls(recording, true).remove(0);
    let (measured, key) = match recording {
        Recording::FirstFiring => (15.8 * BAR, "call.runs-at"),
        Recording::LostEngine => (59.1, "call.stops-after"),
    };
    let (plan, kind) = match call.plan {
        CallValue::Number(plan) if recording == Recording::FirstFiring => (plan, Quantity::PRESSURE),
        CallValue::Number(plan) => (plan, Quantity::TIME),
        _ => (0.0, Quantity::TIME),
    };
    let sentence =
        Phrase::new(key).with("called", quantity(plan, kind)).with("measured", quantity(measured, kind)).with("gap", quantity(measured - plan, kind));
    CallLine {
        quantity: call.quantity,
        called: call.plan,
        moved: false,
        plan: call.plan,
        band: call.band,
        outcome: Some(CallOutcome::Measured(CallValue::Number(measured))),
        sentence,
    }
}

pub fn result(recording: Recording) -> ResultPanel {
    let lost = recording == Recording::LostEngine;
    let free = lost.then(|| Free {
        event: page::PUMPS_BURST,
        unit: ENGINE,
        part: page::part("pumps"),
        sentence: Phrase::new("result.free")
            .with("engine", Said::Count(7))
            .with("part", Said::Name("pumps".into()))
            .with("after", quantity(59.1, Quantity::TIME)),
    });
    let what_is_lost = Phrase::new("result.lost-engine").with("engine", Said::Count(7)).with("days", Said::Count(4));
    let spares = Phrase::new("result.on-hand").with("engines", Said::Text("8, 9, 10".into()));
    let keep = Phrase::new(if lost { "choice.keep-loss" } else { "choice.keep" });
    ResultPanel {
        test: recording.test(),
        call: Some(call_line(recording)),
        free,
        passed: Vec::new(),
        lost: if lost { vec![what_is_lost, spares] } else { Vec::new() },
        keep: Choice { words: vec![keep] },
        back: vec![back(GO_GATE, "gate", recording, recording.times().go), back(COUNT_GATE, "plan", recording, -229_000.0)],
        kept_at: (!lost).then(|| moment(recording.zero(), recording.times().test_ends + 60.0)),
    }
}

pub fn panel(recording: Recording, t: f64) -> Panel {
    if t < recording.times().test_ends { Panel::Gate(Arc::new(gate(recording, t))) } else { Panel::Result(Arc::new(result(recording))) }
}
