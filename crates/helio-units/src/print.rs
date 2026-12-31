//! Writes an expression in its one way (docs/tech/05, section 9).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::{Address, Expression, Index, Sign};

pub fn written(expression: &Expression) -> String {
    match expression {
        Expression::Measure(written) => format!("{written}"),
        Expression::Date(date) => date.clone(),
        Expression::Address(address) => format!("{address}"),
        Expression::Gap => "?".into(),
        Expression::Call(name, arguments) => format!("{name}({})", arguments.iter().map(written).collect::<Vec<_>>().join(", ")),
        Expression::Table(of, points) => {
            let points: String = points.iter().map(|(at, value)| format!(", {}: {}", written(at), written(value))).collect();
            format!("table({}{points})", written(of))
        }
        Expression::Negative(of) => format!("-{}", within(of, POWER)),
        Expression::Power(of, power) => format!("{}^{power}", within(of, ATOM)),
        Expression::Not(of) => format!("not {}", within(of, COMPARE)),
        Expression::Two(left, sign, right) => {
            let (least, more) = (rank(expression), rank(expression) + 1);
            // Two comparisons in a row can't be read, on neither side.
            let left_least = if least == COMPARE { more } else { least };
            format!("{} {} {}", within(left, left_least), sign.symbol(), within(right, more))
        }
    }
}

const NOT: u8 = 2;
const COMPARE: u8 = 3;
const POWER: u8 = 7;
const ATOM: u8 = 8;

/// How closely it holds together. What holds less closely than its place asks for needs brackets.
fn rank(expression: &Expression) -> u8 {
    match expression {
        Expression::Two(_, sign, _) => match sign {
            Sign::Or => 0,
            Sign::And => 1,
            Sign::Less | Sign::AtMost | Sign::More | Sign::AtLeast | Sign::Is | Sign::IsNot => COMPARE,
            Sign::Plus | Sign::Minus => 4,
            Sign::Times | Sign::Over => 5,
        },
        Expression::Not(_) => NOT,
        Expression::Negative(_) => 6,
        Expression::Power(..) => POWER,
        // `5 m^2` is five square meters.
        Expression::Measure(written) if written.unit.is_some() => POWER,
        _ => ATOM,
    }
}

fn within(expression: &Expression, least: u8) -> String {
    if rank(expression) < least { format!("({})", written(expression)) } else { written(expression) }
}

impl Sign {
    pub fn symbol(self) -> &'static str {
        match self {
            Sign::Or => "or",
            Sign::And => "and",
            Sign::Less => "<",
            Sign::AtMost => "<=",
            Sign::More => ">",
            Sign::AtLeast => ">=",
            Sign::Is => "is",
            Sign::IsNot => "is not",
            Sign::Plus => "+",
            Sign::Minus => "-",
            Sign::Times => "*",
            Sign::Over => "/",
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (place, segment) in self.0.iter().enumerate() {
            let dot = if place == 0 { "" } else { "." };
            write!(f, "{dot}{}", segment.name)?;
            match segment.index {
                Some(Index::Number(number)) => write!(f, "[{number}]")?,
                Some(Index::Every) => f.write_str("[*]")?,
                None => {}
            }
        }
        Ok(())
    }
}
