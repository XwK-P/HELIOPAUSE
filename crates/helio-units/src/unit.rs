//! The units that a text may use, worked out in whole numbers, so that `0.1 mm` is the number nearest to 0.0001 and nothing beside it.

use alloc::format;
use alloc::string::String;
use core::cmp::Ordering;

use crate::{Dimension, degrees};

/// A number of decimal digits: `digits` with `tens` zeros behind them, or, below zero, places after the point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decimal {
    pub digits: u128,
    pub tens: i32,
}

impl Decimal {
    pub const ONE: Decimal = Decimal { digits: 1, tens: 0 };

    /// Digits with or without a point. Nothing if there are more than we can count with.
    pub fn read(text: &str) -> Option<Decimal> {
        let (whole, part) = text.split_once('.').unwrap_or((text, ""));
        let mut decimal = Decimal { digits: 0, tens: 0 };
        for digit in whole.chars().chain(part.chars()).map(|c| c.to_digit(10)) {
            decimal.digits = decimal.digits.checked_mul(10)?.checked_add(u128::from(digit?))?;
        }
        decimal.tens = -i32::try_from(part.len()).ok()?;
        Some(decimal.short())
    }

    /// Without the zeros at its end.
    fn short(mut self) -> Decimal {
        while self.digits != 0 && self.digits.is_multiple_of(10) {
            self.digits /= 10;
            self.tens += 1;
        }
        if self.digits == 0 { Decimal { digits: 0, tens: 0 } } else { self }
    }

    pub fn times(self, other: Decimal) -> Option<Decimal> {
        let digits = self.digits.checked_mul(other.digits)?;
        Some(Decimal { digits, tens: self.tens + other.tens }.short())
    }

    /// The nearest number that the machine has.
    pub fn number(self) -> f64 {
        format!("{}e{}", self.digits, self.tens).parse().unwrap_or(f64::INFINITY)
    }

    /// In as few characters as it goes, without a power of ten.
    pub fn written(self) -> String {
        let places = self.tens.min(0).unsigned_abs() as usize;
        let zeros = self.tens.max(0) as usize;
        let digits = format!("{:0>width$}{:0>zeros$}", self.digits, "", width = places + 1);
        let (whole, part) = digits.split_at(digits.len() - places);
        if part.is_empty() { whole.into() } else { format!("{whole}.{part}") }
    }

    /// Nothing if something stands behind the point.
    pub fn whole(self) -> Option<i64> {
        i64::try_from(10_u128.checked_pow(u32::try_from(self.tens).ok()?)?.checked_mul(self.digits)?).ok()
    }

    /// Nothing if it can't be written with digits alone, or not with as many as we can count with.
    pub fn over(mut self, other: Decimal) -> Option<Decimal> {
        while !self.digits.is_multiple_of(other.digits) {
            self.digits = self.digits.checked_mul(10)?;
            self.tens -= 1;
        }
        Some(Decimal { digits: self.digits / other.digits, tens: self.tens - other.tens }.short())
    }
}

/// How much one of a unit is in SI, as `up` over `down` and that many times the size of a degree in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    pub up: Decimal,
    pub down: Decimal,
    pub degrees: i32,
    pub dimension: Dimension,
}

impl Unit {
    pub const ONE: Unit = Unit { up: Decimal::ONE, down: Decimal::ONE, degrees: 0, dimension: Dimension::NUMBER };

    fn joined(self, other: Unit, over: bool) -> Option<Unit> {
        let other = if over { other.turned() } else { other };
        Some(Unit {
            up: self.up.times(other.up)?,
            down: self.down.times(other.down)?,
            degrees: self.degrees + other.degrees,
            dimension: self.dimension.times(other.dimension),
        })
    }

    /// One over this.
    pub fn turned(self) -> Unit {
        Unit { up: self.down, down: self.up, degrees: -self.degrees, dimension: Dimension::NUMBER.over(self.dimension) }
    }

    /// How many of another unit so many of this one are, if digits alone can say it.
    pub fn count(self, number: Decimal, of: Unit) -> Option<Decimal> {
        let ratio = self.joined(of, true).filter(|ratio| ratio.degrees == 0)?;
        ratio.up.times(number)?.over(ratio.down)
    }

    fn power(self, power: i8) -> Option<Unit> {
        (0..power.unsigned_abs()).try_fold(Unit::ONE, |all, _| all.joined(self, power < 0))
    }

    /// So many of it, in SI. Only a division or an angle can round twice.
    pub fn si(self, number: Decimal) -> Option<f64> {
        let up = self.up.times(number)?;
        let size =
            if self.down.digits == 1 { Decimal { digits: up.digits, tens: up.tens - self.down.tens }.number() } else { up.number() / self.down.number() };
        Some(match self.degrees.cmp(&0) {
            Ordering::Less => (self.degrees..0).fold(size, |size, _| size / degrees(1.0)),
            Ordering::Equal => size,
            Ordering::Greater => (0..self.degrees).fold(size, |size, _| degrees(size)),
        })
    }
}

const fn unit(digits: u128, tens: i32, dimension: Dimension) -> Unit {
    Unit { up: Decimal { digits, tens }, down: Decimal::ONE, degrees: 0, dimension }
}

const WHOLE: [(&str, Unit); 12] = [
    ("kg", unit(1, 0, Dimension::MASS)),
    ("min", unit(6, 1, Dimension::TIME)),
    ("h", unit(36, 2, Dimension::TIME)),
    ("d", unit(864, 2, Dimension::TIME)),
    // A Julian year, 365.25 days.
    ("yr", unit(315_576, 2, Dimension::TIME)),
    ("deg", Unit { degrees: 1, ..unit(1, 0, Dimension::ANGLE) }),
    ("t", unit(1, 3, Dimension::MASS)),
    ("AU", unit(1_495_978_707, 2, Dimension::LENGTH)),
    ("bar", unit(1, 5, Dimension::PRESSURE)),
    ("g0", unit(980_665, -5, Dimension::ACCELERATION)),
    ("Wh", unit(36, 2, Dimension::ENERGY)),
    ("%", unit(1, -2, Dimension::NUMBER)),
];

/// Those that may have a prefix.
const BASE: [(&str, Unit); 18] = [
    ("m", unit(1, 0, Dimension::LENGTH)),
    ("g", unit(1, -3, Dimension::MASS)),
    ("s", unit(1, 0, Dimension::TIME)),
    ("A", unit(1, 0, Dimension::CURRENT)),
    ("K", unit(1, 0, Dimension::TEMPERATURE)),
    ("mol", unit(1, 0, Dimension::AMOUNT)),
    ("rad", unit(1, 0, Dimension::ANGLE)),
    ("N", unit(1, 0, Dimension::FORCE)),
    ("Pa", unit(1, 0, Dimension::PRESSURE)),
    ("J", unit(1, 0, Dimension::ENERGY)),
    ("W", unit(1, 0, Dimension::POWER)),
    ("Hz", unit(1, 0, Dimension::FREQUENCY)),
    ("V", unit(1, 0, Dimension::VOLTAGE)),
    ("ohm", unit(1, 0, Dimension([2, 1, -3, -2, 0, 0, 0]))),
    ("Gy", unit(1, 0, Dimension::DOSE)),
    ("Sv", unit(1, 0, Dimension::DOSE)),
    ("L", unit(1, -3, Dimension::VOLUME)),
    ("T", unit(1, 0, Dimension::FIELD)),
];

const PREFIXES: [(&str, i32); 8] = [("n", -9), ("u", -6), ("µ", -6), ("m", -3), ("c", -2), ("k", 3), ("M", 6), ("G", 9)];

/// The unit with this symbol. No symbol means two things: whatever is a whole one is that, and `min` is no thousandth of anything.
fn symbol(word: &str) -> Option<Unit> {
    let of = |list: &[(&str, Unit)], word: &str| list.iter().find(|(symbol, _)| *symbol == word).map(|(_, unit)| *unit);
    let with_prefix = |(prefix, tens): &(&str, i32)| {
        let base = of(&BASE, word.strip_prefix(prefix)?)?;
        Some(Unit { up: Decimal { digits: base.up.digits, tens: base.up.tens + tens }, ..base })
    };
    of(&WHOLE, word).or_else(|| of(&BASE, word)).or_else(|| PREFIXES.iter().find_map(with_prefix))
}

/// How many bytes of the start of a text could be the symbol of a unit.
pub fn word(text: &str) -> usize {
    text.find(|c: char| !c.is_ascii_alphanumeric() && !['µ', '%', '_'].contains(&c)).unwrap_or(text.len())
}

/// The digit and its sign behind a `^`, and how many bytes they are.
fn power(text: &str) -> Option<(i8, usize)> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let digit = i8::try_from(digits.chars().next()?.to_digit(10)?).ok()?;
    let more = digits[1..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    let sign = text.len() - digits.len();
    (!more).then_some((if sign == 0 { digit } else { -digit }, sign + 1))
}

/// The unit at the start of a text and how many bytes it has. What follows and can't belong to it, such as the name in `5 m*width`, is
/// left. Nothing if the text doesn't begin with a unit.
pub fn at_the_start(text: &str) -> Option<(Unit, usize)> {
    let part = |text: &str| {
        let symbol_ends = word(text);
        let unit = symbol(&text[..symbol_ends])?;
        match text[symbol_ends..].strip_prefix('^').map(power) {
            None => Some((unit, symbol_ends)),
            Some(power) => power.and_then(|(power, bytes)| Some((unit.power(power)?, symbol_ends + 1 + bytes))),
        }
    };
    let (mut unit, mut end) = part(text)?;
    while let Some(sign) = text[end..].chars().next().filter(|c| ['*', '/'].contains(c)) {
        let Some((more, bytes)) = part(&text[end + 1..]) else { break };
        unit = unit.joined(more, sign == '/')?;
        end += 1 + bytes;
    }
    Some((unit, end))
}

/// The unit that is the whole text.
pub fn whole(text: &str) -> Option<Unit> {
    at_the_start(text).filter(|(_, end)| *end == text.len()).map(|(unit, _)| unit)
}
