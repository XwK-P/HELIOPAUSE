//! The Bench after the first firing, with the supplied article, and with the plan that breaks it. The numbers are those that the
//! articles document prints (3.3, 3.5, 5.5 to 5.7).

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use helio_record::{Band, DefinitionHash, Estimate, ObjectId, Phrase, Place, Quantity, Said, Unit, Value, Work};
use helio_view::Given;
use helio_view::bench::{
    BenchView, Bill, BillLine, Design, DraftLine, Figure, Hours, Lesson, LimitRow, LineState, MarginLine, Narrowed, Offers, PartDesign, PartHolds, PartLine,
    TextView, ValueView, Verdict, Worked,
};
use helio_view::console::LineId;

use crate::article::{ALCOHOL_BLOCK, ASSEMBLY, BAR, ENGINE, ENGINE_BLOCK, NEXT_ENGINE, OXYGEN_BLOCK, RPM};
use crate::panels::{calls, quantity};
use crate::{Recording, firing, length, moment};

fn line(part: &str, quantity: Quantity, value: f64, half: f64, limit: f64, used: [f64; 2]) -> MarginLine {
    let band = (half > 0.0).then_some(Band { low: value - half, high: value + half });
    MarginLine {
        id: LineId { part: (!part.is_empty()).then(|| String::from(part)), line: quantity },
        value: Estimate { center: value, band },
        no_band_yet: false,
        limit: Some(limit),
        used: Some(used),
        crossed: None,
        may_be_named: true,
    }
}

fn without_limit(part: &str, quantity: Quantity, value: f64) -> MarginLine {
    MarginLine { limit: None, used: None, may_be_named: false, ..line(part, quantity, value, 0.0, 0.0, [0.0; 2]) }
}

fn engine_lines() -> Vec<MarginLine> {
    use Quantity as Q;
    let row = |quantity, value, half, limit, used| line("engine", quantity, value, half, limit, used);
    vec![
        without_limit("engine", Q::DRY_MASS, 234.1),
        without_limit("engine", Q::PUMP_POWER, 133e3),
        row(Q::THROAT_WALL, 836.0, 19.0, 1100.0, [0.67, 0.70]),
        row(Q::BURNOUT, 8.68e6, 0.45e6, 11.04e6, [0.79, 0.83]),
        row(Q::COOLANT_OUTLET, 350.0, 5.0, 469.0, [0.32, 0.35]),
        row(Q::TURBINE_GAS, 19.7, 0.6, 49.2, [0.40, 0.41]),
        row(Q::CHAMBER_PRESSURE, 17.44 * BAR, 0.13 * BAR, 19.2 * BAR, [0.91, 0.92]),
        row(Q::PUMP_SPEED, 10_630.0 * RPM, 90.0 * RPM, 11_930.0 * RPM, [0.89, 0.90]),
        row(Q::OXYGEN_SUCTION, 3.71, 0.40, 1.0, [0.27, 0.30]),
        row(Q::FUEL_SUCTION, 2.02, 0.10, 1.0, [0.50, 0.52]),
        row(Q::CHUG, 0.83, 0.05, 1.0, [0.83, 0.88]),
        row(Q::TONE, 0.313, 0.06, 0.40, [0.78, 0.93]),
        row(Q::SEPARATION, 3.20, 0.03, 1.0, [0.31, 0.32]),
        row(Q::WALL_STRENGTH, 16.9 * BAR, 0.3 * BAR, 25.1 * BAR, [0.67, 0.68]),
        row(Q::WEAR, 0.43, 0.25, 0.8, [0.54, 0.85]),
    ]
}

/// `left` is what remains of the propellant, kg, below zero if the plan asks for more than there is.
fn tank_lines(part: &str, left: f64, dry_mass: f64, pressure: f64, relief: f64) -> Vec<MarginLine> {
    use Quantity as Q;
    let used = if left < 0.0 { [1.17, 1.19] } else { [0.50, 0.52] };
    let crossed = (left < 0.0).then(|| length(59.05));
    vec![
        without_limit(part, Q::DRY_MASS, dry_mass),
        MarginLine { crossed, ..line(part, Q::LEFT, left, 23.0, 0.0, used) },
        MarginLine { no_band_yet: true, ..without_limit(part, Q::BOIL_OFF, 0.07) },
        line(part, Q::RELIEF, pressure, 0.12 * BAR, relief, [0.83, 0.87]),
        line(part, Q::SKIN, relief + 0.2 * BAR, 0.0, 13.6 * BAR, [0.23, 0.23]),
        line(part, Q::OUTSIDE_PRESSURE, pressure - 1.013 * BAR, 0.12 * BAR, -0.11 * BAR, [0.0, 0.0]),
        line(part, Q::CYCLES, 14.0, 0.0, 6_590_000.0, [0.0, 0.0]),
    ]
}

fn design(long: bool) -> Design {
    use Quantity as Q;
    let figure = |id: &str, unit, center: f64, half: f64| Figure {
        id: id.into(),
        unit,
        value: Estimate { center, band: Some(Band { low: center - half, high: center + half }) },
    };
    let hours = |table: &str, entry: &str, hours| Hours { table: table.into(), entry: entry.into(), hours };
    let engine = PartDesign {
        part: "engine".into(),
        figures: vec![
            figure("thrust", Unit::Newton, 93.8e3, 0.7e3),
            figure("specific_impulse", Unit::Second, 209.6, 2.1),
            figure("total_flow", Unit::KilogramPerSecond, 45.6, 0.6),
            figure("pump_speed", Unit::RadianPerSecond, 1_041.0, 8.0),
            figure("wall_temperature", Unit::Kelvin, 836.0, 19.0),
        ],
        lines: engine_lines(),
        hours: vec![hours("firing", "check_out", 84.0), hours("turnaround", "refit", 60.0)],
    };
    let left = if long { [-269.0, -206.0] } else { [747.0, 576.0] };
    let tank = |part: &str, left, dry_mass, pressure: f64, relief: f64| PartDesign {
        part: part.into(),
        figures: vec![figure("capacity", Unit::Kilogram, 1_720.0, 0.0)],
        lines: tank_lines(part, left, dry_mass, pressure * BAR, relief * BAR),
        hours: vec![hours("firing", "check_out", 16.0)],
    };
    let whole = PartDesign {
        part: String::new(),
        figures: Vec::new(),
        lines: vec![
            without_limit("", Q::INSTRUMENTS, 5.8),
            line("", Q::ELECTRIC_POWER, 495.0, 0.0, 5_000.0, [0.10, 0.10]),
            line("", Q::NITROGEN, 5.13, 0.26, 300.0, [0.02, 0.02]),
            line("", Q::THRUST_ON_STAND, 93.8e3, 0.7e3, 250e3, [0.38, 0.38]),
        ],
        hours: Vec::new(),
    };
    let parts = vec![whole, engine, tank("oxygen", left[0], 66.9, 2.40, 2.9), tank("alcohol", left[1], 68.3, 2.20, 2.7)];
    Design { parts, reasons: Vec::new() }
}

fn range(part: &str, name: &str, value: f64, [min, max, step]: [f64; 3]) -> ValueView {
    let offers = Offers::Range { min, max, step };
    ValueView { part: part.into(), name: name.into(), value: value.into(), offers, was: None, auto: false, held: None, at_its_end: false }
}

fn choice(part: &str, name: &str, value: &str, names: &[&str]) -> ValueView {
    let offers = Offers::OneOf(names.iter().map(|name| String::from(*name)).collect());
    ValueView { part: part.into(), name: name.into(), value: Value::from(value), offers, was: None, auto: false, held: None, at_its_end: false }
}

fn values() -> Vec<ValueView> {
    let throat = ValueView { held: Some(("thrust".into(), 93.8e3)), ..range("engine", "throat_diameter", 0.240, [0.005, 1.5, 1e-4]) };
    vec![
        choice("engine", "propellants", "lox-ethanol75", &["lox-ethanol75"]),
        throat,
        range("engine", "chamber_pressure", 16.0 * BAR, [3.0 * BAR, 400.0 * BAR, 0.1 * BAR]),
        range("engine", "area_ratio", 4.0, [1.5, 400.0, 0.01]),
        range("engine", "mixture_ratio", 1.30, [0.70, 2.00, 0.01]),
        choice("engine", "wall_material", "nickel", &["nickel", "copper-chromium", "steel-304l"]),
        range("engine", "contraction_ratio", 3.00, [1.30, 5.00, 0.01]),
        range("engine", "film_cooling", 0.10, [0.0, 0.18, 0.01]),
        range("engine", "wall_thickness", 0.0025, [0.001, 0.010, 0.0001]),
        range("engine", "orifice_diameter", 0.005, [0.001, 0.012, 0.0001]),
        choice("engine", "build", "sturdy", &["sturdy", "conventional", "light"]),
        range("oxygen", "relief_pressure", 2.9 * BAR, [1.5 * BAR, 60.0 * BAR, 0.1 * BAR]),
        range("alcohol", "relief_pressure", 2.7 * BAR, [1.5 * BAR, 60.0 * BAR, 0.1 * BAR]),
    ]
}

fn plan(long: bool) -> Vec<ValueView> {
    let duration = if long { 70.0 } else { 30.0 };
    vec![
        range("", "duration", duration, [1.0, 600.0, 1.0]),
        range("", "throttle", 1.0, [0.40, 1.07, 0.01]),
        range("", "mixture_trim", 0.0, [-0.10, 0.10, 0.01]),
        range("", "igniter_delay", -0.20, [-0.50, 0.50, 0.01]),
        range("", "oxygen_load", 1560.0, [0.0, 1608.0, 1.0]),
        range("", "alcohol_load", 1200.0, [0.0, 1237.0, 1.0]),
        range("", "oxygen_pressure", 2.4 * BAR, [1.05 * BAR, 2.9 * BAR, 0.05 * BAR]),
        range("", "alcohol_pressure", 2.2 * BAR, [1.05 * BAR, 2.7 * BAR, 0.05 * BAR]),
    ]
}

fn text() -> TextView {
    let row = |line, words: &str, number| LimitRow { line, row: 0, words: Phrase::new(words), number };
    TextView {
        id: "base.static-fire".into(),
        name: Phrase::new("text.base.static-fire"),
        version: Some(1),
        text: "procedure \"Static fire\" id base.static-fire language 1\nfor vehicle base.stand-article\nruns on board\n".into(),
        limits: vec![row(16, "limit.chamber-pressure", Some(1.2)), row(68, "limit.nitrogen", Some(150.0 * BAR))],
        wrong: Vec::new(),
    }
}

fn bill(now: Recording) -> Bill {
    let jobs = [
        ("check_out", 176.0, 1.1),
        ("load", 48.0, 0.5),
        ("count", 160.0, 1.0),
        ("make_safe", 48.0, 0.5),
        ("read_data", 78.0, 0.5),
        ("inspect", 158.0, 1.0),
        ("refit", 60.0, 0.5),
    ];
    let work = |hours, days| Work { hours, days };
    Bill {
        jobs: jobs.iter().map(|(job, hours, days)| BillLine { job: (*job).into(), work: work(*hours, *days) }).collect(),
        before: work(384.0, 2.6),
        after: work(344.0, 2.5),
        fire: Some(moment(now.zero(), 5.1 * 86_400.0)),
        free: Some(moment(now.zero(), 7.6 * 86_400.0)),
        if_it_breaks: Some([work(320.0, 2.0), work(3_000.0, 18.8)]),
        build: Some([work(4_600.0, 14.4), work(3_600.0, 11.3), work(3_000.0, 9.4), work(2_400.0, 7.5)]),
        drawings: None,
    }
}

fn lessons() -> Vec<Lesson> {
    let narrowed = |from: f64, to: f64| {
        let band = |half: f64| Band { low: 93.8e3 * (1.0 - half), high: 93.8e3 * (1.0 + half) };
        vec![Narrowed { id: LineId { part: None, line: Quantity::THRUST_ON_STAND }, before: band(from), after: band(to) }]
    };
    let lesson = |key: &str, serial, this: [f64; 2], next: [f64; 2], days| Lesson {
        test: Phrase::new(key).with("engine", Said::Count(serial)),
        this_unit: narrowed(this[0], this[1]),
        next_unit: narrowed(next[0], next[1]),
        days,
        reaches: Vec::new(),
        teaches_nothing_new: false,
    };
    vec![lesson("lesson.same-plan", 7, [0.0072, 0.0068], [0.0202, 0.0202], 5.1), lesson("lesson.next-unit", 8, [0.0202, 0.0072], [0.0202, 0.0202], 6.1)]
}

fn view(long: bool) -> BenchView {
    let recording = if long { Recording::LostEngine } else { Recording::FirstFiring };
    let design = Arc::new(design(long));
    let worst = design.parts.iter().flat_map(|part| &part.lines).find(|line| line.state() == LineState::Past);
    let short = Phrase::new("line.left").with("part", Said::Name("oxygen".into())).with("short", quantity(269.0, Quantity::MASS));
    let verdict = worst.map_or(Verdict::Closes, |line| Verdict::PastLimit(line.id.clone(), short));
    BenchView {
        name: "Block 1".into(),
        from: Some(ASSEMBLY),
        block: Some(ASSEMBLY),
        hash: DefinitionHash(5),
        parts: vec![part("engine", ENGINE_BLOCK), part("oxygen", OXYGEN_BLOCK), part("alcohol", ALCOHOL_BLOCK)],
        open: "engine".into(),
        values: values(),
        sensors: vec![range("engine", "chamber_pc", 2.0, [1.0, 3.0, 1.0]), range("engine", "pump_speed", 1.0, [0.0, 3.0, 1.0])],
        plan: plan(long),
        text: text(),
        verdict,
        design,
        was: None,
        worked: Worked::ByRuns,
        lines: firing::lines(recording),
        unit: Some(ENGINE),
        units_on_hand: vec![ENGINE, NEXT_ENGINE],
        head: vec![Phrase::new("line.closest").with("line", Said::Name("engine.chug".into())).with("used", quantity(0.83, Quantity::RATIO))],
        bill: Some(bill(Recording::FirstFiring)),
        lessons: lessons(),
        booked: Vec::new(),
        waits: None,
        nearest: None,
        moves: None,
        heritage: vec![("pumps".into(), Phrase::new("heritage.proven").with("firings", Said::Count(1)).with("units", Said::Count(1)))],
        calls: calls(recording, false),
        inquiries: Vec::new(),
        no_build: None,
        fits: Vec::new(),
    }
}

fn part(name: &str, block: ObjectId) -> PartLine {
    PartLine { part: name.into(), hash: DefinitionHash(block.0), holds: PartHolds::Block(block) }
}

fn given(long: bool) -> Given {
    let firing = Recording::FirstFiring;
    let drafts = Arc::new([DraftLine { number: 1, name: "Block 1".into(), from: Some(ASSEMBLY), open: true }]);
    Given { place: Place::Bench, drafts, bench: Some(Arc::new(view(long))), ..firing.at(firing.times().last_picture + 60.0) }
}

/// The supplied article with the supplied plan, after its first firing was kept.
pub fn bench() -> Given {
    given(false)
}

/// The same with 70 s: both tanks would run dry, and the Lines are cut where the first one does.
pub fn bench_past_a_limit() -> Given {
    given(true)
}
