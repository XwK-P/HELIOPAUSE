//! What the acceptance tests in conformance/ground can't see: colors, patterns, and lettering that would mislead
//! (docs/direction/30, sections 2.1 to 2.4).

use helio_command::ChannelId;
use helio_ui_console::{Channel, Color, Instrument, Kind, Mark, Panel, Scale, Shape, Stroke};
use helio_view::Unit;
use helio_view::console::{ConsoleView, Position, Reading};

const PRESSURE: &str = "engine[1].chamber_pc";
const FIRE: &str = "engine[1].run";
const TEXTS: [f64; 5] = [0.75, 1.0, 1.5, 1.75, 2.0];

/// Six gauges of chamber pressure from 0 to 30 bar and four switches, so that the dials are nearly as small as on a full panel.
fn panel(text: f64) -> Panel {
    let gauge = |n: usize| Channel {
        address: ChannelId::new(&if n == 0 { PRESSURE.into() } else { format!("spare[{n}].chamber_pc") }),
        name: "Chamber pressure".into(),
        instrument: Instrument::Gauge(Scale { unit: Unit::Pascal, ends: [0.0, 3.0e6] }),
    };
    let switch = |n: usize| Channel {
        address: ChannelId::new(&if n == 0 { FIRE.into() } else { format!("spare[{n}].run") }),
        name: "Fire".into(),
        instrument: Instrument::Switch { is_guarded: true },
    };
    Panel::new([1920, 1080], text, (0..6).map(gauge).chain((0..4).map(switch)).collect()).unwrap()
}

/// The panel shows this on every gauge, and every switch in this position.
fn show(panel: &mut Panel, live: Option<f64>, plan: f64, band: [f64; 2], on: bool) -> Result<(), String> {
    let address = |n: usize, first: &str, rest: &str| ChannelId::new(&if n == 0 { first.into() } else { format!("spare[{n}].{rest}") });
    let readings = (0..6).map(|n| Reading { channel: address(n, PRESSURE, "chamber_pc"), live, plan, band }).collect();
    let switches = (0..4).map(|n| Position { channel: address(n, FIRE, "run"), on }).collect();
    panel.show(ConsoleView { readings, switches })
}

/// What one channel has drawn.
fn marks(panel: &Panel, of: &str) -> Vec<Mark> {
    panel.marks().into_iter().filter(|mark| mark.of.as_ref().is_some_and(|address| address.as_str() == of)).collect()
}

fn one(marks: &[Mark], is_it: impl Fn(&Kind) -> bool) -> &Mark {
    let found: Vec<&Mark> = marks.iter().filter(|mark| is_it(&mark.kind)).collect();
    assert_eq!(found.len(), 1);
    found[0]
}

fn line(mark: &Mark) -> ([f64; 4], Stroke) {
    if let Shape::Line { ends, stroke } = mark.shape { (ends, stroke) } else { panic!("{mark:?} is no line") }
}

/// The piece of lettering with these words: the middle of its place, and its color.
fn words(marks: &[Mark], words: &str) -> ([f64; 2], Color) {
    let found = marks.iter().find_map(|mark| match &mark.shape {
        Shape::Text(line) if line.words == words => Some((line.place, mark.color)),
        _ => None,
    });
    let (place, color) = found.unwrap_or_else(|| panic!("no {words}"));
    ([place.left + place.width / 2.0, place.top + place.height / 2.0], color)
}

fn figure(live: f64, band: [f64; 2]) -> String {
    let mut panel = panel(1.0);
    show(&mut panel, Some(live), band[0], band, false).unwrap();
    let marks = marks(&panel, PRESSURE);
    if let Shape::Text(line) = &one(&marks, |kind| *kind == Kind::Figure).shape { line.words.clone() } else { panic!("not lettering") }
}

#[test]
fn the_needle_is_doubled_and_in_the_color_of_caution_only_outside_the_band() {
    let mut panel = panel(1.0);
    for (live, is_outside) in [(1.89e6, true), (1.91e6, false), (2.1e6, false), (2.29e6, false), (2.31e6, true)] {
        show(&mut panel, Some(live), 2.1e6, [1.9e6, 2.3e6], false).unwrap();
        let marks = marks(&panel, PRESSURE);
        let needle = one(&marks, |kind| *kind == Kind::Needle);
        assert_eq!(matches!(line(needle).1, Stroke::Doubled { .. }), is_outside, "{live}");
        assert_eq!(needle.color, if is_outside { Color::Caution } else { Color::Ink }, "{live}");
    }
}

#[test]
fn the_plan_is_hollow_thinner_than_the_needle_and_covers_no_hatching() {
    for text in TEXTS {
        let mut panel = panel(text);
        show(&mut panel, Some(2.1e6), 2.1e6, [1.9e6, 2.3e6], false).unwrap();
        let marks = marks(&panel, PRESSURE);
        let (needle, Stroke::Solid { width: heavy }) = line(one(&marks, |kind| *kind == Kind::Needle)) else { panic!("the needle isn't solid") };
        let (plan, Stroke::Hollow { width, .. }) = line(one(&marks, |kind| *kind == Kind::PlanPointer)) else { panic!("the plan isn't hollow") };
        assert!((heavy - 2.0 * width).abs() < 1e-9);
        let from_pivot = |x: f64, y: f64| (x - needle[0]).hypot(y - needle[1]);
        for (path, _) in hatching(&marks) {
            assert!(path.iter().all(|[x, y]| from_pivot(*x, *y) > from_pivot(plan[2], plan[3]) - 1e-6), "text {text}");
        }
    }
}

/// The hatch lines of a gauge and how long each is.
fn hatching(marks: &[Mark]) -> Vec<(Vec<[f64; 2]>, f64)> {
    let lines =
        marks.iter().filter(|mark| mark.kind == Kind::Band).filter_map(|mark| if let Shape::Paths { paths, .. } = &mark.shape { Some(paths) } else { None });
    lines.flatten().map(|path| (path.clone(), (path[1][0] - path[0][0]).hypot(path[1][1] - path[0][1]))).collect()
}

#[test]
fn hatch_lines_are_one_unit_wide_and_six_apart() {
    for text in TEXTS {
        let mut panel = panel(text);
        show(&mut panel, None, 1.5e6, [1.0e6, 2.0e6], false).unwrap();
        let marks = marks(&panel, PRESSURE);
        let width = marks.iter().find_map(|mark| if let Shape::Paths { width, .. } = mark.shape { Some(width) } else { None }).unwrap();
        assert!((width - (1.5 * text)).abs() < 1e-9);
        // The band is at the top of the dial, so its lines rise to the right at 45° on the screen too.
        let mut places: Vec<f64> = hatching(&marks).iter().map(|(path, _)| (path[0][0] + path[0][1]) / 2.0_f64.sqrt()).collect();
        places.sort_by(f64::total_cmp);
        places.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        assert!(places.len() > 3 && places.windows(2).all(|pair| (pair[1] - pair[0] - 6.0 * width).abs() < 1e-6), "text {text}: {places:?}");
    }
}

/// The two sides of a gauge's band that point at its ends.
fn sides(marks: &[Mark]) -> [[f64; 4]; 2] {
    let sides: Vec<[f64; 4]> = marks.iter().filter(|mark| mark.kind == Kind::BandEdge).map(|mark| line(mark).0).collect();
    sides.try_into().unwrap()
}

/// The band of the contract's own example is a twentieth of the scale.
#[test]
fn two_hatch_lines_cross_a_narrow_band_beside_its_middle_at_every_text_size_and_place() {
    for text in TEXTS {
        for low in [0.0, 0.5e6, 1.0e6, 1.4e6, 2.04e6, 2.85e6] {
            let mut panel = panel(text);
            show(&mut panel, None, low, [low, low + 0.15e6], false).unwrap();
            let marks = marks(&panel, PRESSURE);
            let arc = marks.iter().filter(|mark| mark.kind == Kind::Band).find_map(|mark| match mark.shape {
                Shape::Arc { center, from, to, .. } => Some((center, (from + to) / 2.0)),
                _ => None,
            });
            let (center, turn) = arc.unwrap();
            let out = [turn.cos(), turn.sin()];
            let [x1, y1, x2, y2] = sides(&marks)[0];
            let from_pivot = ((x1 - center[0]).hypot(y1 - center[1]) + (x2 - center[0]).hypot(y2 - center[1])) / 2.0;
            let [x, y] = [0, 1].map(|n| center[n] + from_pivot * out[n]);
            let beside = |path: &[[f64; 2]], long: f64| {
                let [across, down] = [path[1][0] - path[0][0], path[1][1] - path[0][1]];
                let lean = (across * out[0] + down * out[1]).abs() / long;
                assert!((lean - 0.5_f64.sqrt()).abs() < 1e-6, "text {text}, band from {low}: not at 45°");
                (across * (y - path[0][1]) - down * (x - path[0][0])) / long
            };
            let mut places: Vec<f64> = hatching(&marks).iter().map(|(path, long)| beside(path, *long)).collect();
            places.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
            assert!(places.len() >= 2 && places[0] * places[1] < 0.0, "text {text}, band from {low}: {places:?}");
            assert!(places[..2].iter().all(|place| (place.abs() - 4.5 * text).abs() < 1e-6), "text {text}, band from {low}: {places:?}");
        }
    }
}

#[test]
fn a_band_has_one_bright_edge_and_is_deep_enough_for_its_hatching_on_the_smallest_dial() {
    for count in [1, 6, 12] {
        let address = |n: usize| ChannelId::new(&format!("tank[{n}].pressure"));
        let instrument = Instrument::Gauge(Scale { unit: Unit::Pascal, ends: [0.0, 3.0e6] });
        let mut panel = Panel::new([1920, 1080], 2.0, (0..count).map(|n| Channel { address: address(n), name: "Tank".into(), instrument }).collect()).unwrap();
        let readings = (0..count).map(|n| Reading { channel: address(n), live: None, plan: 1.0e6, band: [1.0e6, 1.02e6] }).collect();
        panel.show(ConsoleView { readings, switches: Vec::new() }).unwrap();
        let marks = marks(&panel, address(0).as_str());
        let ends = sides(&marks);
        let deep = (ends[0][2] - ends[0][0]).hypot(ends[0][3] - ends[0][1]);
        assert!(deep >= 10.0 * 3.0 - 1e-9 && hatching(&marks).len() >= 2, "{count} gauges: {deep}");
        // The arcs go from corner to corner.
        let mut corners = Vec::new();
        for mark in marks.iter().filter(|mark| matches!(mark.kind, Kind::Band | Kind::BandEdge)) {
            if let Shape::Arc { center: [x, y], radius, from, to, .. } = mark.shape {
                corners.extend([from, to].map(|turn| [x + radius * turn.cos(), y + radius * turn.sin()]));
            }
            assert!(mark.color == Color::Ink || matches!(mark.shape, Shape::Paths { .. }));
        }
        assert_eq!(corners.len(), 4);
        for [x1, y1, x2, y2] in ends {
            assert!([[x1, y1], [x2, y2]].iter().all(|[x, y]| corners.iter().any(|[u, v]| (x - u).hypot(y - v) < 1e-6)));
        }
    }
}

#[test]
fn the_arrow_for_a_value_past_the_scale_is_at_that_end() {
    let mut panel = panel(1.0);
    let arrow = |panel: &Panel| marks(panel, PRESSURE).into_iter().find(|mark| mark.kind == Kind::PastEnd);
    show(&mut panel, Some(3.0e6), 2.1e6, [1.9e6, 2.3e6], false).unwrap();
    assert!(arrow(&panel).is_none());
    for (live, own, other) in [(-0.1e6, "0", "30"), (3.1e6, "30", "0")] {
        show(&mut panel, Some(live), 2.1e6, [1.9e6, 2.3e6], false).unwrap();
        let Some(Mark { shape: Shape::Area(corners), color: Color::Caution, .. }) = arrow(&panel) else { panic!("no arrow in the color of caution") };
        let [near, far] = [own, other].map(|label| {
            let tick = marks(&panel, PRESSURE).into_iter().find(|mark| mark.kind == Kind::Tick { label: Some(label.into()) }).unwrap();
            let end = line(&tick).0;
            corners.iter().map(|[x, y]| (x - end[2]).hypot(y - end[3])).fold(f64::INFINITY, f64::min)
        });
        assert!(near < far, "{live}");
    }
}

#[test]
fn a_figure_is_no_finer_than_a_tenth_of_the_half_width_of_the_band() {
    assert_eq!(figure(2.1234e6, [2.0e6, 2.1e6]), "21.2");
    assert_eq!(figure(2.1234e6, [1.9e6, 2.3e6]), "21");
}

#[test]
fn the_lever_points_at_the_word_that_is_lit() {
    let mut panel = panel(1.0);
    for on in [true, false] {
        show(&mut panel, None, 2.1e6, [1.9e6, 2.3e6], on).unwrap();
        let marks = marks(&panel, FIRE);
        let ([x1, y1, x2, y2], _) = line(one(&marks, |kind| *kind == Kind::Lever));
        assert_eq!(y2 < y1, on);
        let [(lit, bright), (other, dark)] = if on { ["On", "Off"] } else { ["Off", "On"] }.map(|end| words(&marks, end));
        let away = |[x, y]: [f64; 2]| (x - x2).hypot(y - y2);
        assert!(away(lit) < away(other) && (x1 - x2).abs() < 1e-9);
        assert_eq!((bright, dark), (Color::Ink, Color::Dim));
    }
}

#[test]
fn the_cover_is_there_only_while_the_guard_is_down() {
    let mut panel = panel(1.0);
    let covers = |panel: &Panel| marks(panel, FIRE).iter().filter(|mark| mark.kind == Kind::Cover).count();
    assert_eq!(covers(&panel), 1);
    let guard = panel.controls()[0].place;
    assert!(panel.click([guard.left + guard.width / 2.0, guard.top + guard.height / 2.0]).is_none());
    assert_eq!(covers(&panel), 0);
}

#[test]
fn a_view_that_can_not_be_drawn_changes_nothing() {
    let mut panel = panel(1.0);
    show(&mut panel, Some(2.0e6), 2.1e6, [1.9e6, 2.3e6], true).unwrap();
    let before = panel.marks();
    assert!(show(&mut panel, Some(2.0e6), 2.1e6, [2.3e6, 1.9e6], false).is_err());
    assert!(show(&mut panel, Some(2.0e6), 3.1e6, [1.9e6, 2.3e6], false).is_err());
    assert!(show(&mut panel, Some(2.0e6), 2.1e6, [-0.1e6, 2.3e6], false).is_err());
    assert!(show(&mut panel, Some(f64::NAN), 2.1e6, [1.9e6, 2.3e6], false).is_err());
    assert_eq!(panel.marks(), before);
}

#[test]
fn a_scale_whose_ends_look_alike_is_refused() {
    let open = |unit, ends| {
        let instrument = Instrument::Gauge(Scale { unit, ends });
        Panel::new([1920, 1080], 1.0, vec![Channel { address: ChannelId::new(PRESSURE), name: "Chamber pressure".into(), instrument }])
    };
    assert!(open(Unit::KilogramPerSecond, [0.0, 0.007]).is_ok());
    let top = 1.0e9_f64;
    for (unit, ends) in [
        (Unit::KilogramPerSecond, [0.0, 1.0e-310]),
        (Unit::KilogramPerSecond, [0.0, 1.0e-20]),
        (Unit::KilogramPerSecond, [top, top.next_up()]),
        (Unit::KilogramPerSecond, [0.0, 0.0]),
        (Unit::KilogramPerSecond, [1.0, 0.0]),
        (Unit::KilogramPerSecond, [f64::MIN, f64::MAX]),
        (Unit::Fraction, [0.0, f64::MAX]),
    ] {
        assert!(open(unit, ends).is_err(), "{ends:?}");
    }
}
