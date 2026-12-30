//! The page of the test that lost engine number 7, with its Why trace (docs/design/record/04, section 4.11, the second way).

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_record::trace::{Candidate, Cause, End, FreePart, Gap, Missing, Moments, NotThere, Origin, Seen, Trace, TraceEvent, Witness};
use helio_record::{
    Band, ChannelId, Component, Counter, EventId, InquiryId, InquiryRow, LinkKind, Name, NameKind, Names, ObjectId, Phrase, Quantity, RunId, RunRow, Said,
    StartedBy, TestKind, TestMarks, TestResult, TestRow, TextUsed, UnitUsed, Used, What, Work,
};
use helio_view::bench::Narrowed;
use helio_view::console::LineId;
use helio_view::pages::{InquiryPage, Mark, MarkKind, Offer, OrderLine, Page, Taught, TestPage};

use crate::article::{ALCOHOL, ASSEMBLY, ENGINE, NEXT_ENGINE, OXYGEN, RPM, STAND};
use crate::panels::{COUNT_GATE, GO_GATE, call_line, quantity};
use crate::{Recording, firing, moment};

const LOST: Recording = Recording::LostEngine;

const THE_PLAN: EventId = EventId(41);
const RAN_DRY: EventId = EventId(60);
const RACED: EventId = EventId(61);
pub const PUMPS_BURST: EventId = EventId(62);
const FIRST_SEEN: EventId = EventId(63);

/// Which readings there were.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sensors {
    /// All that are supplied. The trace goes back to the plan.
    AsSupplied,
    /// None on the speed of the pumps. The trace ends at a gap.
    NoPumpSpeed,
}

const NAMES: [(NameKind, &str); 9] = [
    (NameKind::Part, "engine"),
    (NameKind::Part, "oxygen"),
    (NameKind::Part, "alcohol"),
    (NameKind::Part, "pumps"),
    (NameKind::Part, "tank"),
    (NameKind::Value, "duration"),
    (NameKind::Value, "throttle"),
    (NameKind::Value, "oxygen_load"),
    (NameKind::Value, "alcohol_load"),
];

pub fn names() -> Names {
    NAMES.into_iter().map(|(kind, id)| Name::new(kind, id)).collect()
}

pub fn part(id: &str) -> Component {
    let name = names().find(&Name::new(NameKind::Part, id)).unwrap_or_default();
    Component { name, which: 0 }
}

fn plan_said() -> Phrase {
    Phrase::new("trace.decision.plan")
        .with("name", Said::Name("duration".into()))
        .with("value", quantity(70.0, Quantity::TIME))
        .with("expected", quantity(30.0, Quantity::TIME))
}

fn ran_dry() -> Phrase {
    Phrase::new("trace.ran-out.dry").with("tank", Said::Name("oxygen".into())).with("value", quantity(11.0, Quantity::TIME))
}

/// An event of the chain with the one that led to it, if one is shown.
fn event(event: EventId, what: What, at: f64, sentence: Phrase, seen: Seen, cause: Option<(EventId, LinkKind)>) -> TraceEvent {
    let unit = if event == RAN_DRY { OXYGEN } else { ENGINE };
    let at = moment(LOST.zero(), at);
    TraceEvent {
        event,
        what,
        severity: what.severity(),
        unit,
        part: Some(part(if event == RAN_DRY { "tank" } else { "pumps" })),
        at,
        sentence,
        witnesses: vec![Witness { event: EventId(event.0 + 10), seen, at }],
        causes: cause.into_iter().map(|(event, kind)| Cause { event, kind, share: None }).collect(),
        smaller: 0,
        end: None,
    }
}

/// What the player finds under "Why?" once the loss is kept.
pub fn trace_of_the_loss(sensors: Sensors) -> Trace {
    let reading = |channel: &str| Seen::Reading(ChannelId::new(channel));
    let known = sensors == Sensors::AsSupplied;
    let burst = Phrase::new(if known { "failure.pump-overspeed" } else { "trace.engine-part-failed.failed" });
    let burst = burst.with("part", Said::Name("pumps".into()));
    let mut events =
        vec![event(PUMPS_BURST, What::EnginePartFailedFailed, 59.1, burst, reading("engine.chamber_pc"), known.then_some((RACED, LinkKind::Caused)))];
    let plan_at = moment(LOST.zero(), -229_000.0);
    if known {
        let speed = Phrase::new("trace.engine-limit.pump-speed").with("value", quantity(12_310.0 * RPM, Quantity::PUMP_SPEED));
        let speed = speed.with("limit", quantity(11_930.0 * RPM, Quantity::PUMP_SPEED));
        events.push(event(RACED, What::EngineLimitPassed, 59.09, speed, reading("engine.pump_speed"), Some((RAN_DRY, LinkKind::Caused))));
        events.push(event(RAN_DRY, What::RanOutDry, 59.05, ran_dry(), reading("oxygen.level"), Some((THE_PLAN, LinkKind::Caused))));
        events.push(TraceEvent {
            unit: STAND,
            part: None,
            at: plan_at,
            end: Some(End::Origin(Origin::Procedure, None)),
            ..event(THE_PLAN, What::DecisionPlan, 0.0, plan_said(), Seen::OnRecord, None)
        });
    } else {
        let missing = Missing { channel: Some(ChannelId::new("engine.pump_speed")), why: NotThere::NotCarried, cost: Some(Work { hours: 8.0, days: 0.5 }) };
        let candidate = |event, at, sentence| Candidate { event, at, sentence, struck: false, taken: false };
        let candidates = vec![candidate(THE_PLAN, plan_at, plan_said()), candidate(RAN_DRY, moment(LOST.zero(), 59.05), ran_dry())];
        events[0].end = Some(End::Gap(Gap { would_have_shown: vec![missing], candidates, and_earlier: false }));
    }
    let moments = Moments {
        first_sign: Some(moment(LOST.zero(), 59.05)),
        last_good: Some((moment(LOST.zero(), 58.6), Phrase::new("action.stop"))),
        last_gate: Some((moment(LOST.zero(), LOST.times().go), "Go for firing".into())),
        time_to_act: None,
        sentences: vec![Phrase::new("moments.plan-showed-it").with("line", Said::Phrase(ran_dry())), Phrase::new("moments.no-time")],
        before: vec![Phrase::new("moments.at-default").with("value", quantity(30.0, Quantity::TIME))],
    };
    let free = FreePart { event: PUMPS_BURST, unit: ENGINE, part: part("pumps"), at: moment(LOST.zero(), 59.1) };
    Trace { test: LOST.test(), free: Some(free), events, moments: Some(moments) }
}

fn row() -> TestRow {
    let names = names();
    let value = |id: &str| names.find(&Name::new(NameKind::Value, id)).unwrap_or_default();
    let used = |id: &str, unit, block| UnitUsed { part: part(id).name, unit, block: ObjectId(block) };
    let at = |seconds| Some(moment(LOST.zero(), seconds));
    let given =
        vec![(value("duration"), 70.0.into()), (value("throttle"), 1.0.into()), (value("oxygen_load"), 1560.0.into()), (value("alcohol_load"), 1200.0.into())];
    let run = RunRow {
        id: RunId(LOST.test().0),
        text: TextUsed { id: "base.static-fire".into(), version: 1, given },
        began: moment(LOST.zero(), -210.0),
        ended: at(63.1),
        result: Some(TestResult::Lost),
        by: StartedBy::Player,
        taken: None,
        conditions: Vec::new(),
        extremes: Vec::new(),
        verdict: None,
    };
    TestRow {
        id: LOST.test(),
        kind: TestKind::Firing,
        plan: None,
        runs: vec![run],
        article: ASSEMBLY,
        parts: vec![used("engine", ENGINE, 2), used("oxygen", OXYGEN, 3), used("alcohol", ALCOHOL, 4)],
        gates: vec![COUNT_GATE, GO_GATE],
        began: moment(LOST.zero(), -229_000.0),
        started: Some(LOST.zero()),
        ended: at(LOST.times().test_ends),
        kept: at(LOST.times().test_ends + 20.0),
        result: Some(TestResult::Lost),
        outcomes: vec![PUMPS_BURST],
        free: vec![PUMPS_BURST],
        inquiry: Some(InquiryId(1)),
        used: vec![Used { unit: ENGINE, counter: Counter::Life, amount: 0.23 }],
        charged: Work { hours: 727.0, days: 5.1 },
        marks: TestMarks::default(),
        recording: Some("firing-2".into()),
        aboard: Vec::new(),
    }
}

fn inquiry(sensors: Sensors) -> InquiryPage {
    let row = InquiryRow {
        id: InquiryId(1),
        opened: moment(LOST.zero(), 93.0),
        closed: None,
        tests: vec![LOST.test()],
        outcomes: vec![PUMPS_BURST],
        listed: vec![if sensors == Sensors::NoPumpSpeed { vec![THE_PLAN, RAN_DRY] } else { Vec::new() }],
        blocks: vec![ObjectId(2)],
        subsystem: Some(part("pumps").name),
        grounds: false,
        taken: None,
        struck: Vec::new(),
        finding: None,
        close: None,
    };
    let failed = Phrase::new("inquiry.failed").with("engine", Said::Count(7)).with("after", quantity(59.1, Quantity::TIME)).with("firing", Said::Count(2));
    let finding = match sensors {
        Sensors::AsSupplied => Phrase::new("inquiry.began-with").with("origin", Said::Phrase(plan_said())),
        Sensors::NoPumpSpeed => Phrase::new("inquiry.unknown").with("reading", Said::Channel(ChannelId::new("engine.pump_speed"))),
    };
    InquiryPage {
        row,
        happened: vec![failed],
        finding: vec![finding],
        covers: vec![Phrase::new("inquiry.covers").with("part", Said::Name("pumps".into())).with("block", Said::Count(1))],
        closes_by: vec![Phrase::new("inquiry.closes-by.plan")],
    }
}

/// The page of the test, once its loss has been kept.
pub fn page_of_the_loss(sensors: Sensors) -> Page {
    let at = |seconds| moment(LOST.zero(), seconds);
    let mark = |seconds, kind, event, key: &str| Mark { at: at(seconds), kind, event, words: Phrase::new(key) };
    let order = |seconds, line, key: &str| OrderLine { at: at(seconds), by_hand: false, line: Some(line), words: Phrase::new(key) };
    let narrowed = |half: [f64; 2]| {
        let band = |half: f64| Band { low: 93.8e3 * (1.0 - half), high: 93.8e3 * (1.0 + half) };
        Narrowed { id: LineId { part: None, line: Quantity::THRUST_ON_STAND }, before: band(half[0]), after: band(half[1]) }
    };
    let no_speed = |channel: &ChannelId| sensors == Sensors::NoPumpSpeed && channel.as_str() == "engine.pump_speed";
    let offers = match sensors {
        Sensors::AsSupplied => (THE_PLAN, vec![Offer::OpenPlan { value: Some("duration".into()) }, Offer::CloseInquiry(InquiryId(1))]),
        Sensors::NoPumpSpeed => {
            let fit = Offer::FitSensor { channel: ChannelId::new("engine.pump_speed"), units: vec![NEXT_ENGINE], work: Work { hours: 8.0, days: 0.5 } };
            (PUMPS_BURST, vec![fit, Offer::CloseInquiry(InquiryId(1))])
        }
    };
    Page::Test(Box::new(TestPage {
        row: row(),
        open: false,
        head: Phrase::new("test.head").with("firing", Said::Count(2)).with("engine", Said::Count(7)).with("after", quantity(59.1, Quantity::TIME)),
        call: Some(call_line(LOST)),
        marks: vec![
            mark(LOST.times().go, MarkKind::Gate, Some(GO_GATE), "mark.go"),
            mark(0.0, MarkKind::Start, None, "mark.start"),
            mark(58.6, MarkKind::LastGoodMoment, None, "mark.last-good-moment"),
            mark(59.05, MarkKind::FirstSign, Some(RAN_DRY), "mark.first-sign"),
            mark(59.1, MarkKind::Stop, Some(FIRST_SEEN), "mark.stop"),
        ],
        traces: vec![Arc::new(trace_of_the_loss(sensors))],
        offers: vec![offers],
        inquiry: Some(inquiry(sensors)),
        unread: Vec::new(),
        taught: Taught {
            this_unit: vec![narrowed([0.0072, 0.0068])],
            next_unit: vec![narrowed([0.0202, 0.0202])],
            reached: vec![Phrase::new("reached.longest-run")],
        },
        strips: firing::strips(LOST, 65.0).into_iter().filter(|strip| !no_speed(&strip.channel)).collect(),
        lines: firing::lines(LOST),
        not_believed: Vec::new(),
        orders: vec![order(-10.0, 84, "order.fill-off"), order(-5.0, 88, "order.water-on"), order(0.0, 101, "order.start")],
        found: Vec::new(),
    }))
}
