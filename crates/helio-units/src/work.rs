//! What an expression gives: which kind of quantity, and how much of it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{Address, Dimension, Expression, Sign};

type Of<'a, T> = &'a dyn Fn(&Address) -> Option<T>;

const NO_QUANTITY: &str = "gives yes or no, and no quantity";

pub fn dimension(expression: &Expression, of: Of<Dimension>) -> Result<Dimension, String> {
    match expression {
        Expression::Measure(written) => written.si().map(|(_, dimension)| dimension).map_err(|wrong| wrong.why),
        Expression::Address(address) => of(address).ok_or_else(|| format!("nothing here is called {address}")),
        Expression::Date(_) | Expression::Gap | Expression::Not(_) => no_value(expression),
        Expression::Negative(inner) => dimension(inner, of),
        Expression::Power(inner, power) => {
            let one = dimension(inner, of)?;
            let power = i8::try_from(*power).map_err(|_| format!("{} is too high a power", expression.written()))?;
            Ok(Dimension(one.0.map(|times| times.saturating_mul(power))))
        }
        Expression::Two(left, sign, right) => {
            let (one, other) = (dimension(left, of)?, dimension(right, of)?);
            match sign {
                Sign::Times => Ok(one.times(other)),
                Sign::Over => Ok(one.over(other)),
                Sign::Plus | Sign::Minus if one == other => Ok(one),
                Sign::Plus | Sign::Minus => Err(apart(left, one, right, other)),
                _ => no_value(expression),
            }
        }
        Expression::Call(name, arguments) => {
            let kinds: Vec<Dimension> = arguments.iter().map(|argument| dimension(argument, of)).collect::<Result<_, _>>()?;
            called(name, &kinds).ok_or_else(|| not_called(name, &kinds))
        }
        Expression::Table(at, points) => {
            let start = dimension(at, of)?;
            let mut gives = None;
            for (place, value) in points {
                same(at, start, place, of)?;
                let (first, kind) = *gives.get_or_insert((value, dimension(value, of)?));
                same(first, kind, value, of)?;
            }
            gives.map(|(_, kind)| kind).ok_or_else(|| format!("{} has no points", expression.written()))
        }
    }
}

/// Refuses an expression that isn't of the kind that another one is of.
fn same(left: &Expression, one: Dimension, right: &Expression, of: Of<Dimension>) -> Result<(), String> {
    let other = dimension(right, of)?;
    if one == other { Ok(()) } else { Err(apart(left, one, right, other)) }
}

fn apart(left: &Expression, one: Dimension, right: &Expression, other: Dimension) -> String {
    format!("{} is {}, and {} is {}, so they don't go together", left.written(), one.words(), right.written(), other.words())
}

fn no_value<T>(expression: &Expression) -> Result<T, String> {
    let what = match expression {
        Expression::Gap => "is still open",
        Expression::Date(_) => "is a date, and no quantity",
        _ => NO_QUANTITY,
    };
    Err(format!("{} {what}", expression.written()))
}

fn not_called(name: &str, kinds: &[Dimension]) -> String {
    let kinds: Vec<String> = kinds.iter().map(|kind| kind.words()).collect();
    format!("there is no {name}({}). Either no function is called {name}, or it takes other values", kinds.join(", "))
}

/// What a function gives for values of these kinds, or nothing if it doesn't take them.
fn called(name: &str, kinds: &[Dimension]) -> Option<Dimension> {
    const NUMBER: Dimension = Dimension::NUMBER;
    let root = |of: Dimension, root: i8| of.0.iter().all(|power| power % root == 0).then(|| Dimension(of.0.map(|power| power / root)));
    match (name, kinds) {
        ("sqrt", [x]) => root(*x, 2),
        ("cbrt", [x]) => root(*x, 3),
        ("abs", [x]) => Some(*x),
        ("min" | "max", [x, more @ ..]) if !more.is_empty() && more.iter().all(|kind| kind == x) => Some(*x),
        ("clamp", [x, low, high]) if low == x && high == x => Some(*x),
        ("lerp", [x, y, NUMBER]) if x == y => Some(*x),
        ("sin" | "cos" | "tan", [Dimension::ANGLE]) => Some(NUMBER),
        ("atan", [NUMBER]) => Some(Dimension::ANGLE),
        ("atan2", [y, x]) if x == y => Some(Dimension::ANGLE),
        ("exp" | "log" | "log10" | "sinh" | "cosh" | "tanh" | "floor", [NUMBER]) | ("pow", [NUMBER, NUMBER]) => Some(NUMBER),
        _ => None,
    }
}

pub fn value(expression: &Expression, of: Of<f64>) -> Result<f64, String> {
    let is = match expression {
        Expression::Measure(written) => written.si().map(|(number, _)| number).map_err(|wrong| wrong.why)?,
        Expression::Address(address) => of(address).ok_or_else(|| format!("{address} has no value here"))?,
        Expression::Date(_) | Expression::Gap | Expression::Not(_) => return no_value(expression),
        Expression::Negative(inner) => -value(inner, of)?,
        Expression::Power(inner, power) => {
            let one = value(inner, of)?;
            let all = (0..power.unsigned_abs().min(1024)).fold(1.0, |all, _| all * one);
            if *power < 0 { 1.0 / all } else { all }
        }
        Expression::Two(left, sign, right) => {
            let (one, other) = (value(left, of)?, value(right, of)?);
            match sign {
                Sign::Plus => one + other,
                Sign::Minus => one - other,
                Sign::Times => one * other,
                Sign::Over => one / other,
                _ => return no_value(expression),
            }
        }
        Expression::Call(name, arguments) => {
            let values: Vec<f64> = arguments.iter().map(|argument| value(argument, of)).collect::<Result<_, _>>()?;
            call(name, &values).ok_or_else(|| format!("{} can't be worked out", expression.written()))?
        }
        Expression::Table(at, points) => {
            let points: Vec<(f64, f64)> = points.iter().map(|(at, gives)| Ok((value(at, of)?, value(gives, of)?))).collect::<Result<_, String>>()?;
            between(value(at, of)?, &points).ok_or_else(|| format!("the points of {} don't stand in order", expression.written()))?
        }
    };
    if is.is_finite() { Ok(is) } else { Err(format!("{} has no value, because something in it is divided by 0 or too large", expression.written())) }
}

fn call(name: &str, values: &[f64]) -> Option<f64> {
    let largest = |least: bool, first: f64, more: &[f64]| more.iter().fold(first, |a, b| if least { helio_math::min(a, *b) } else { helio_math::max(a, *b) });
    Some(match (name, values) {
        ("sqrt", [x]) if *x >= 0.0 => helio_math::sqrt(*x),
        ("cbrt", [x]) => helio_math::cbrt(*x),
        ("abs", [x]) => x.abs(),
        ("min" | "max", [x, more @ ..]) => largest(name == "min", *x, more),
        ("clamp", [x, low, high]) => helio_math::clamp(*x, *low, *high),
        ("lerp", [x, y, share]) => helio_math::lerp(*x, *y, *share),
        ("sin", [x]) => helio_math::sin(*x),
        ("cos", [x]) => helio_math::cos(*x),
        ("tan", [x]) => helio_math::tan(*x),
        ("atan", [x]) => helio_math::atan(*x),
        ("atan2", [y, x]) => helio_math::atan2(*y, *x),
        ("exp", [x]) => helio_math::exp(*x),
        ("log", [x]) => helio_math::log(*x),
        ("log10", [x]) => helio_math::log10(*x),
        ("sinh", [x]) => helio_math::sinh(*x),
        ("cosh", [x]) => helio_math::cosh(*x),
        ("tanh", [x]) => helio_math::tanh(*x),
        ("floor", [x]) => helio_math::floor(*x),
        ("pow", [x, y]) => helio_math::pow(*x, *y),
        _ => return None,
    })
}

/// Between two points a table goes in a straight line, and beyond its ends it keeps the last value (PRC, docs/design/procedures/07,
/// 7.4). Nothing if its points don't rise.
fn between(at: f64, points: &[(f64, f64)]) -> Option<f64> {
    let (first, last) = (points.first()?, points.last()?);
    if points.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return None;
    }
    if at <= first.0 || at >= last.0 {
        return Some(if at <= first.0 { first.1 } else { last.1 });
    }
    let pair = points.windows(2).find(|pair| at < pair[1].0)?;
    Some(helio_math::lerp(pair[0].1, pair[1].1, (at - pair[0].0) / (pair[1].0 - pair[0].0)))
}

impl Dimension {
    /// As a sentence says it: "a length", or by the base units if it has no name.
    pub fn words(self) -> String {
        const BASE: [&str; 7] = ["m", "kg", "s", "A", "K", "mol", "rad"];
        match self.id() {
            Some("number") => "a plain number".into(),
            Some(id) if id.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {id}"),
            Some(id) => format!("a {id}"),
            None => {
                let units: Vec<String> = BASE
                    .iter()
                    .zip(self.0)
                    .filter(|(_, power)| *power != 0)
                    .map(|(unit, power)| if power == 1 { (*unit).into() } else { format!("{unit}^{power}") })
                    .collect();
                format!("in {}", units.join("*"))
            }
        }
    }
}
