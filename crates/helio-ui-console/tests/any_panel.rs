//! Panels of many sizes, text sizes and channels, held to the rules that conformance/ground/README.md gives for one size.

use std::f64::consts::TAU;

use helio_command::ChannelId;
use helio_ui_console::{Channel, Instrument, Kind, Mark, Panel, Part, Rect, Scale, Shape};
use helio_view::Unit;
use helio_view::console::{ConsoleView, Position, Reading};

/// Repeatable chance (SplitMix).
struct Dice(u64);

impl Dice {
    fn below(&mut self, count: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % count as u64) as usize
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.below(1 << 30) as f64 / f64::from(1 << 30)
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

const NAMES: [&str; 8] = ["Fire", "Chamber pressure", "Oxygen tank", "Vent", "Turbine inlet temperature", "Lights", "Side thrust", "Main fuel valve"];
const SCALES: [(Unit, [f64; 2]); 12] = [
    (Unit::Pascal, [0.0, 3.0e6]),
    (Unit::Pascal, [0.0, 3.5e7]),
    (Unit::Pascal, [1.0e5, 1.7345e6]),
    (Unit::Newton, [-5.0e3, 20.0e3]),
    (Unit::Newton, [0.0, 7.5e6]),
    (Unit::RadianPerSecond, [0.0, 418.879_020_478_639_1]),
    (Unit::RadianPerSecond, [-1.0e3, 3.7e3]),
    (Unit::Kelvin, [73.15, 323.15]),
    (Unit::Kelvin, [0.0, 3600.0]),
    (Unit::Fraction, [0.2, 1.0]),
    (Unit::KilogramPerSecond, [0.0, 12.5]),
    (Unit::KilogramPerSecond, [0.0, 0.007]),
];

/// Gauges and switches in any order.
fn channels(dice: &mut Dice, gauges: usize, switches: usize) -> Vec<Channel> {
    let mut left = [gauges, switches];
    let one = |n: usize| {
        let is_gauge = left[1] == 0 || left[0] > 0 && dice.below(2) == 0;
        left[usize::from(!is_gauge)] -= 1;
        let instrument = if is_gauge {
            let (unit, ends) = dice.pick(&SCALES);
            Instrument::Gauge(Scale { unit, ends })
        } else {
            Instrument::Switch { is_guarded: dice.below(2) == 0 }
        };
        Channel { address: ChannelId::new(&format!("stand.channel_{n}")), name: dice.pick(&NAMES).into(), instrument }
    };
    (0..gauges + switches).map(one).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Live {
    Inside,
    /// Far past an end of the scale.
    Past,
    /// The sensor gives nothing.
    Missing,
}

fn view(dice: &mut Dice, channels: &[Channel], live: Live) -> ConsoleView {
    let mut view = ConsoleView::default();
    for Channel { address, instrument, .. } in channels {
        match instrument {
            Instrument::Gauge(Scale { ends: [low, high], .. }) => {
                let at = |share: f64| low + share * (high - low);
                let live = match live {
                    Live::Inside => Some(at(dice.between(0.0, 1.0))),
                    Live::Past => Some(at(dice.pick(&[-3.0, 4.0]))),
                    Live::Missing => None,
                };
                let plan = dice.between(0.2, 0.8);
                view.readings.push(Reading { channel: address.clone(), live, plan: at(plan), band: [at(plan - 0.001), at(plan + 0.1)] });
            }
            Instrument::Switch { .. } => view.switches.push(Position { channel: address.clone(), on: dice.below(2) == 0 }),
        }
    }
    view
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.left + 0.01 < b.right() && b.left + 0.01 < a.right() && a.top + 0.01 < b.bottom() && b.top + 0.01 < a.bottom()
}

fn apart(a: Rect, b: Rect) -> f64 {
    let gap = |low: f64, high: f64| low.max(high).max(0.0);
    gap(a.left - b.right(), b.left - a.right()).hypot(gap(a.top - b.bottom(), b.top - a.bottom()))
}

fn line_place([x1, y1, x2, y2]: [f64; 4]) -> Rect {
    Rect { left: x1.min(x2), top: y1.min(y2), width: (x1 - x2).abs(), height: (y1 - y2).abs() }
}

/// What is wrong with how a panel looks.
struct Looks<'a> {
    panel: &'a Panel,
    marks: Vec<Mark>,
    size: Rect,
}

impl Looks<'_> {
    fn faults(&self) -> Vec<String> {
        let controls = self.panel.controls();
        let texts: Vec<_> = self.marks.iter().filter_map(|m| if let Shape::Text(line) = &m.shape { Some((m.of.clone(), line)) } else { None }).collect();
        let ticks = self.marks.iter().filter(|m| matches!(m.kind, Kind::Tick { .. }));
        let ticks: Vec<_> = ticks.filter_map(|m| if let Shape::Line { ends, .. } = m.shape { Some((m.of.clone(), line_place(ends))) } else { None }).collect();
        let dials: Vec<_> = self
            .marks
            .iter()
            .filter_map(|m| if let Shape::Arc { center, radius, .. } = m.shape { (m.kind == Kind::Dial).then(|| (m.of.clone(), center, radius)) } else { None })
            .collect();
        let mut faults = Vec::new();
        for (n, (of, line)) in texts.iter().enumerate() {
            faults.extend(
                texts[..n].iter().filter(|(_, other)| overlap(line.place, other.place)).map(|(_, other)| format!("{} over {}", line.words, other.words)),
            );
            let is_whole = line.place.height >= line.capital && line.place.width >= 0.4 * line.capital * line.words.chars().count() as f64;
            if line.capital < 9.0 || !is_whole || !self.is_on(line.place) {
                faults.push(format!("{} at {:?}", line.words, line.place));
            }
            let is_own = |address: &ChannelId| Some(address) == of.as_ref();
            let own = controls.iter().filter(|c| is_own(&c.channel)).map(|c| apart(line.place, c.place));
            let dial = dials
                .iter()
                .filter(|(address, ..)| address == of)
                .map(|(_, [x, y], radius)| apart(line.place, Rect { left: *x, top: *y, ..Rect::default() }) - radius);
            let others = controls.iter().filter(|c| !is_own(&c.channel)).map(|c| apart(line.place, c.place));
            let strange = ticks.iter().filter(|(address, _)| address != of).map(|(_, place)| apart(line.place, *place));
            let (near, far) = (own.chain(dial).fold(f64::INFINITY, f64::min), others.chain(strange).fold(f64::INFINITY, f64::min));
            if near >= far || controls.iter().any(|c| !is_own(&c.channel) && overlap(line.place, c.place)) {
                faults.push(format!("{} of {of:?} is {near} from its own and {far} from another", line.words));
            }
        }
        for (n, (_, [x, y], radius)) in dials.iter().enumerate() {
            let touches = dials[..n].iter().any(|(_, [u, v], other)| (x - u).hypot(y - v) < radius + other);
            let pivot = Rect { left: *x, top: *y, ..Rect::default() };
            if touches || controls.iter().any(|c| apart(c.place, pivot) < *radius) {
                faults.push(format!("the dial at {x} {y} lies over something"));
            }
        }
        for (n, control) in controls.iter().enumerate() {
            if !self.is_on(control.place) || controls[..n].iter().any(|other| overlap(control.place, other.place)) {
                faults.push(format!("{control:?}"));
            }
        }
        faults
    }

    fn is_on(&self, place: Rect) -> bool {
        place.left >= 0.0 && place.top >= 0.0 && place.right() <= self.size.right() && place.bottom() <= self.size.bottom()
    }
}

fn lift_guards(panel: &mut Panel) {
    for guard in panel.controls().into_iter().filter(|c| c.part == Part::Guard) {
        let Rect { left, top, width, height } = guard.place;
        assert!(panel.click([left + width / 2.0, top + height / 2.0]).is_none());
    }
    assert!(panel.controls().iter().all(|c| c.up != Some(false)));
}

/// Every panel that the program agrees to build keeps the rules. How many it refused.
fn refused(dice: &mut Dice, sizes: &[[u32; 2]], texts: &[f64], most: [usize; 2], count: usize) -> usize {
    let mut refused = 0;
    for _ in 0..count {
        let (size, text) = (dice.pick(sizes), dice.pick(texts));
        let (gauges, switches) = (dice.below(most[0] + 1), dice.below(most[1] + 1));
        let channels = channels(dice, gauges, switches);
        let Ok(mut panel) = Panel::new(size, text, channels.clone()) else {
            refused += 1;
            continue;
        };
        for live in [Live::Inside, Live::Past, Live::Missing] {
            panel.show(view(dice, &channels, live)).expect("a right view");
            if live == Live::Past {
                lift_guards(&mut panel);
            }
            let size = Rect { left: 0.0, top: 0.0, width: f64::from(size[0]), height: f64::from(size[1]) };
            let faults = Looks { panel: &panel, marks: panel.marks(), size }.faults();
            assert!(faults.is_empty(), "{size:?}, text {text}, {channels:#?}: {faults:#?}");
        }
    }
    refused
}

const TEXTS: [f64; 6] = [0.75, 1.0, 1.25, 1.5, 1.8, 2.0];

#[test]
fn six_gauges_and_four_switches_have_room_on_every_desk_screen() {
    let screens = [[1920, 1080], [2560, 1440], [3440, 1440], [3840, 2160]];
    assert_eq!(refused(&mut Dice(1), &screens, &TEXTS, [6, 4], 400), 0);
    // Smaller and narrower ones have it up to one and a half times the default text size. Beyond that some panels are refused.
    let others = [[1280, 720], [1470, 956], [1920, 1200], [2940, 1912]];
    assert_eq!(refused(&mut Dice(3), &others, &TEXTS[..4], [6, 4], 200), 0);
}

#[test]
fn a_panel_that_has_no_room_is_refused_and_never_drawn_wrong() {
    let sizes = [[640, 480], [1080, 1920], [800, 600], [1024, 768], [1920, 1080], [300, 200]];
    assert!(refused(&mut Dice(2), &sizes, &TEXTS, [14, 12], 300) > 0);
}

/// Numbers too wide for the smallest dial fit around a larger one.
#[test]
fn long_numbers_only_need_a_larger_dial() {
    let gauge = Instrument::Gauge(Scale { unit: Unit::KilogramPerSecond, ends: [123_456_789.0, 543_219_876.0] });
    let channel = |n: usize| Channel { address: ChannelId::new(&format!("stand.flow[{n}]")), name: "Flow".into(), instrument: gauge };
    assert!(Panel::new([1280, 720], 1.0, (1..=4).map(channel).collect()).is_ok());
}

#[test]
fn lettering_and_controls_grow_with_the_text_size_on_every_screen() {
    let gauge = Channel {
        address: ChannelId::new("engine[1].chamber_pc"),
        name: "Chamber pressure".into(),
        instrument: Instrument::Gauge(Scale { unit: Unit::Pascal, ends: [0.0, 3.0e6] }),
    };
    let switch = Channel { address: ChannelId::new("engine[1].run"), name: "Fire".into(), instrument: Instrument::Switch { is_guarded: true } };
    // The smallest capitals, and the smallest side of a control.
    let smallest = |size, text| {
        let panel = Panel::new(size, text, vec![gauge.clone(), switch.clone()]).unwrap();
        let capitals = panel.marks().into_iter().filter_map(|m| if let Shape::Text(line) = m.shape { Some(line.capital) } else { None });
        [capitals.fold(f64::INFINITY, f64::min), panel.controls().iter().map(|c| c.place.width.min(c.place.height)).fold(f64::INFINITY, f64::min)]
    };
    for size in [[1280, 720], [1470, 956], [1920, 1080], [3840, 2160]] {
        for (larger, default) in smallest(size, 2.0).into_iter().zip(smallest(size, 1.0)) {
            assert!((larger / default - 2.0).abs() < 1e-9, "{size:?}: {default} became {larger}");
        }
    }
}

#[test]
fn a_needle_points_where_its_number_stands() {
    let channel = ChannelId::new("engine[1].chamber_pc");
    let gauge = Instrument::Gauge(Scale { unit: Unit::Pascal, ends: [0.0, 3.0e6] });
    let mut panel = Panel::new([1920, 1080], 1.0, vec![Channel { address: channel.clone(), name: "Chamber pressure".into(), instrument: gauge }]).unwrap();
    panel.show(ConsoleView { readings: vec![Reading { channel, live: Some(2.0e6), plan: 1.0e6, band: [0.9e6, 1.2e6] }], switches: Vec::new() }).unwrap();
    let turn = |ends: [f64; 4]| (ends[3] - ends[1]).atan2(ends[2] - ends[0]).rem_euclid(TAU);
    let marks = panel.marks();
    let find = |is_it: &dyn Fn(&Kind) -> bool| {
        let mark = marks.iter().find(|m| is_it(&m.kind)).unwrap();
        if let Shape::Line { ends, .. } = mark.shape { turn(ends) } else { panic!("not a line") }
    };
    let [needle, tick] = [find(&|k| *k == Kind::Needle), find(&|k| matches!(k, Kind::Tick { label: Some(label) } if label == "20"))];
    assert!((needle - tick).abs() < 1e-9, "{needle} {tick}");
}
