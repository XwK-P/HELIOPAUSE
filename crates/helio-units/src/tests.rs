use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::*;

fn si(text: &str) -> Result<(f64, Dimension), String> {
    let (number, unit) = text.split_once(' ').map_or((text, None), |(number, unit)| (number, Some(unit)));
    Written { number: number.into(), unit: unit.map(String::from) }.si().map_err(|wrong| wrong.why)
}

fn read(text: &str) -> Expression {
    Expression::read(text).unwrap_or_else(|wrong| panic!("{text}: {wrong:?}"))
}

fn at(text: &str) -> usize {
    Expression::read(text).expect_err(text).at
}

#[test]
fn light_takes_the_known_time_for_an_au() {
    assert!((AU / LIGHT - 499.004_784).abs() < 1e-6);
}

#[test]
fn a_force_over_an_area_is_a_pressure() {
    assert_eq!(Dimension::FORCE.over(Dimension::AREA), Dimension::PRESSURE);
    assert_eq!(Dimension::PRESSURE.times(Dimension::AREA).id(), Some("force"));
}

#[test]
fn half_a_turn_is_pi() {
    assert_eq!(degrees(180.0), core::f64::consts::PI);
}

#[test]
fn units_become_si_with_one_rounding() {
    for (text, number, dimension) in [
        ("0.1 mm", 1e-4, Dimension::LENGTH),
        ("1.05 bar", 1.05e5, Dimension::PRESSURE),
        ("16", 16.0, Dimension::NUMBER),
        ("12 %", 0.12, Dimension::NUMBER),
        ("3 MPa", 3e6, Dimension::PRESSURE),
        ("5 m^2", 5.0, Dimension::AREA),
        ("7.9 g/cm^3", 7.9e3, Dimension::DENSITY),
        ("0.5 d", 43_200.0, Dimension::TIME),
        ("2 min", 120.0, Dimension::TIME),
        ("1 yr", 31_557_600.0, Dimension::TIME),
        ("1 AU", AU, Dimension::LENGTH),
        ("100 g0", 980.665, Dimension::ACCELERATION),
        ("180 deg", core::f64::consts::PI, Dimension::ANGLE),
        ("36 km/h", 10.0, Dimension::SPEED),
        ("1 kg*m*s^-2", 1.0, Dimension::FORCE),
        ("250 kN", 2.5e5, Dimension::FORCE),
        ("4 µm", 4e-6, Dimension::LENGTH),
        ("8 mT", 8e-3, Dimension::FIELD),
        ("3 V/A", 3.0, Dimension([2, 1, -3, -2, 0, 0, 0])),
        ("3 ohm", 3.0, Dimension([2, 1, -3, -2, 0, 0, 0])),
        ("2 L", 2e-3, Dimension::VOLUME),
        ("3 Wh", 10_800.0, Dimension::ENERGY),
    ] {
        assert_eq!(si(text), Ok((number, dimension)), "{text}");
    }
    for wrong in ["1 kkg", "1 M", "1 m^", "1 m^12", "1 m*", "1 kWh", "1 K2", "1.5.1 m", ". m", "1. m", "-1 m", "1e3 m", " m", "1  m"] {
        assert!(si(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn signs_hold_as_closely_as_the_grammar_says() {
    let number = |text: &str| read(text).value(&|_| None).unwrap_or_else(|why| panic!("{why}"));
    for (text, is) in [
        ("-2^2", -4.0),
        ("(-2)^2", 4.0),
        ("2^-1", 0.5),
        ("7 - 2 - 1", 4.0),
        ("8 / 4 / 2", 1.0),
        ("1 + 2 * 3", 7.0),
        ("2 * -3", -6.0),
        ("(5 m)^2", 25.0),
        ("sqrt(16) * max(1, 2, 3) / min(4, 2)", 6.0),
        ("table(5, 0: 10, 10: 20)", 15.0),
        ("table(-5, 0: 10, 10: 20)", 10.0),
        ("table(50, 0: 10, 10: 20)", 20.0),
        ("12 m/s*2", 24.0),
    ] {
        assert_eq!(number(text), is, "{text}");
    }
    let either = read("not a < 1 and b or c");
    let Expression::Two(left, Sign::Or, _) = either else { panic!("{either:?}") };
    let Expression::Two(left, Sign::And, _) = *left else { panic!("{left:?}") };
    let Expression::Not(inner) = *left else { panic!("{left:?}") };
    assert!(matches!(*inner, Expression::Two(_, Sign::Less, _)));
}

#[test]
fn a_unit_ends_where_a_name_begins() {
    assert_eq!(read("90 h * wide"), read("90 h*wide"));
    assert_eq!(read("5 m/s"), Expression::Measure(Written { number: "5".into(), unit: Some("m/s".into()) }));
    assert!(matches!(read("5 m / s"), Expression::Two(_, Sign::Over, _)));
    assert_eq!(read("5 m/smooth"), read("5 m / smooth"));
}

#[test]
fn addresses_keep_their_numbers() {
    let address = read("stage[2].engine[*].start");
    let Expression::Address(Address(segments)) = &address else { panic!("{address:?}") };
    let of: Vec<_> = segments.iter().map(|segment| (segment.name.as_str(), segment.index)).collect();
    assert_eq!(of, [("stage", Some(Index::Number(2))), ("engine", Some(Index::Every)), ("start", None)]);
    assert_eq!(address.written(), "stage[2].engine[*].start");
}

#[test]
fn says_where_a_text_goes_wrong() {
    for (text, place) in [
        ("", 0),
        ("1 +", 3),
        ("2 m 3", 4),
        ("5 parsecs", 2),
        ("(1 + 2", 6),
        ("sqrt(2", 6),
        ("a.", 2),
        ("a[0]", 2),
        ("a < b < c", 6),
        ("x^2.5", 2),
        ("a and", 5),
        ("Wide", 0),
        ("table(x, 1)", 10),
        ("--1", 1),
    ] {
        assert_eq!(at(text), place, "{text}");
    }
    assert!(Expression::read(&"(".repeat(100_000)).is_err());
}

#[test]
fn a_statement_goes_on_behind_its_expression() {
    let (expression, end) = Expression::begin("engine.chamber_pc < 4.2 MPa until x").expect("it begins with one");
    assert_eq!((expression.written().as_str(), end), ("engine.chamber_pc < 4.2 MPa", 27));
}

#[test]
fn kinds_of_quantity_go_together_or_not() {
    let of = |address: &Address| match address.to_string().as_str() {
        "thrust" => Some(Dimension::FORCE),
        "width" => Some(Dimension::LENGTH),
        _ => None,
    };
    let kind = |text: &str| read(text).dimension(&of);
    assert_eq!(kind("thrust / width^2"), Ok(Dimension::PRESSURE));
    assert_eq!(kind("sqrt(width * 2 m) + 3 mm"), Ok(Dimension::LENGTH));
    assert_eq!(kind("table(width, 1 m: 3 K, 2 m: 5 K)"), Ok(Dimension::TEMPERATURE));
    assert_eq!(kind("sin(90 deg)"), Ok(Dimension::NUMBER));
    let refused = kind("width + 3 m/s").expect_err("a length and a speed");
    assert_eq!(refused, "width is a length, and 3 m/s is a speed, so they don't go together");
    for wrong in ["sqrt(width)", "min(width)", "min(width, 2)", "high", "width < 3 m", "?", "sine(1)", "table(width, 1 m: 3 K, 2 s: 5 K)", "1951-01-01T00:22"] {
        assert!(kind(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn what_has_no_value_is_refused() {
    for text in ["1 / 0", "sqrt(-1)", "wide", "?", "1 < 2", "table(1, 2: 3, 1: 4)", "table(1)"] {
        assert!(read(text).value(&|_| None).is_err(), "{text}");
    }
}

/// The next of a row of numbers that look like chance.
fn next(seed: &mut u64) -> u64 {
    *seed = helio_math::chance::mix(*seed);
    *seed
}

/// Some expression with so many levels at most.
fn some(seed: &mut u64, levels: u32) -> Expression {
    const SIGNS: [Sign; 12] =
        [Sign::Or, Sign::And, Sign::Less, Sign::AtMost, Sign::More, Sign::AtLeast, Sign::Is, Sign::IsNot, Sign::Plus, Sign::Minus, Sign::Times, Sign::Over];
    let leaf = |seed: &mut u64| match next(seed) % 6 {
        0 => Expression::Gap,
        1 => Expression::Date("1951-01-01T00:22".into()),
        2 => Expression::Address(Address([Segment { name: "s".into(), index: Some(Index::Number(3)) }, Segment { name: "and".into(), index: None }].into())),
        3 => Expression::Measure(Written { number: "5".into(), unit: None }),
        _ => Expression::Measure(Written { number: "0.10".into(), unit: Some("m/s^2".into()) }),
    };
    if levels == 0 {
        return leaf(seed);
    }
    let mut inner = || Box::new(some(seed, levels - 1));
    let (one, other) = (inner(), inner());
    match next(seed) % 8 {
        0 => Expression::Not(one),
        1 => Expression::Negative(one),
        2 => Expression::Power(one, 3),
        3 => Expression::Call("max".into(), [*one, *other].into()),
        4 => Expression::Table(one, [(*other, leaf(seed))].into()),
        _ => Expression::Two(one, SIGNS[(next(seed) % 12) as usize], other),
    }
}

#[test]
fn whatever_is_written_reads_as_the_same_tree() {
    let mut seed = 20;
    for _ in 0..4000 {
        let tree = some(&mut seed, 4);
        assert_eq!(read(&tree.written()), tree, "{}", tree.written());
    }
}

#[test]
fn no_text_stops_the_reader() {
    let pieces = [
        "1",
        "5 m",
        ".",
        "(",
        ")",
        "-",
        "^",
        "9",
        "[",
        "]",
        "*",
        "/",
        "x",
        "min",
        " ",
        ",",
        ":",
        "table(",
        "µ",
        "%",
        "1951-01-01T00:22",
        "é",
        "<",
        "is",
        "not",
    ];
    let mut seed = 7;
    for _ in 0..20_000 {
        let text: String = (0..next(&mut seed) % 9).map(|_| pieces[(next(&mut seed) % pieces.len() as u64) as usize]).collect();
        match Expression::read(&text) {
            Ok(tree) => assert_eq!(read(&tree.written()), tree, "{text}"),
            Err(wrong) => assert!(text.is_char_boundary(wrong.at), "{text}: {wrong:?}"),
        }
    }
}

#[test]
fn steps_count_without_rounding_twice() {
    let step = Step::read("0.1 mm").expect("a step");
    assert_eq!(step.dimension, Dimension::LENGTH);
    assert_eq!((step.si(2000), step.si(3), step.si(-3)), (0.2, 3e-4, -3e-4));
    assert_eq!((step.nearest(0.2), step.nearest(2.4e-4), step.nearest(-2.6e-4)), (2000, 2, -3));
    assert_eq!(step.written(2000, Some("m")), "0.2 m");
    assert_eq!(step.written(-2000, None), "-200 mm");
    assert_eq!(step.written(5, Some("s")), "0.5 mm");
    assert_eq!(Step::read("0.05").expect("a step").written(21, None), "1.05");
    assert_eq!(Step::read("10 kg").expect("a step").written(500_000, None), "5000000 kg");
    assert_eq!(Step::read("1 min").expect("a step").written(90, Some("h")), "1.5 h");
    assert_eq!(Step::read("1 s").expect("a step").written(0, Some("h")), "0 h");
    let turn = Step::read("0.5 deg").expect("a step");
    assert_eq!((turn.written(180, None), turn.nearest(degrees(90.0))), ("90 deg".into(), 180));
    for wrong in ["0 m", "0", "x", "1 parsec", "-1 m", ""] {
        assert!(Step::read(wrong).is_err(), "{wrong}");
    }
}

#[test]
fn a_number_is_a_whole_number_of_steps_or_not() {
    let measure = |text: &str| match read(text) {
        Expression::Measure(written) => written,
        other => panic!("{other:?}"),
    };
    let step = Step::read("0.1 mm").expect("a step");
    for (text, count) in [("0.10 m", Some(1000)), ("200 mm", Some(2000)), ("0 m", Some(0)), ("0.15 mm", None), ("3 s", None), ("3", None)] {
        assert_eq!(step.count(&measure(text)), count, "{text}");
    }
    let step = step.in_unit(Some("m"));
    assert_eq!((step.written(2000, None).as_str(), step.si(3)), ("0.2 m", 3e-4));
    assert_eq!(Step::read("1 min").expect("a step").in_unit(Some("h")).size.unit.as_deref(), Some("min"));
    assert_eq!(Step::read("0.5 deg").expect("a step").count(&measure("0.7853981633974483 rad")), Some(90));
}

#[test]
fn every_count_comes_back() {
    let mut seed = 3;
    for size in ["0.1 mm", "0.01 MPa", "0.05 bar", "1 kg", "0.01", "0.5 deg", "5 min"] {
        let step = Step::read(size).expect(size);
        for _ in 0..500 {
            let count = (next(&mut seed) % 5_000_000) as i64 - 2_500_000;
            assert_eq!(step.nearest(step.si(count)), count, "{count} times {size}");
        }
    }
}
