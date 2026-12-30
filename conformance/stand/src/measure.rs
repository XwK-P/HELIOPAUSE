//! Numbers with units as the documents and the files write them, turned into SI without any code of the game. Counts of steps are
//! worked out in whole numbers, so no rounding can hide a step.

use helio_units::{Dimension, Written};

/// Exactly `digits` times ten to the power of `tens`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exact {
    digits: i128,
    tens: i32,
}

impl Exact {
    pub const fn new(digits: i128, tens: i32) -> Exact {
        Exact { digits, tens }
    }

    /// `1,000.0`, `−0.10` or `28.47`.
    pub fn read(text: &str) -> Option<Exact> {
        let text = text.replace(',', "").replace('−', "-");
        let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
        if whole.trim_start_matches('-').is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let digits = format!("{whole}{part}").parse().ok()?;
        Some(Exact { digits, tens: -(part.len() as i32) }.shortest())
    }

    /// The same number without zeros at its end, so that two of them can be compared.
    fn shortest(mut self) -> Exact {
        while self.digits != 0 && self.digits % 10 == 0 {
            self.digits /= 10;
            self.tens += 1;
        }
        if self.digits == 0 { Exact::new(0, 0) } else { self }
    }

    pub fn times(self, other: Exact) -> Exact {
        Exact { digits: self.digits * other.digits, tens: self.tens + other.tens }.shortest()
    }

    /// How many whole steps of this size it is. Nothing if it is none.
    pub fn over(self, step: Exact) -> Option<i64> {
        let shift = self.tens - step.tens;
        let ten = |power: i32| 10_i128.pow(power.unsigned_abs());
        let (above, below) = if shift.is_negative() { (self.digits, step.digits * ten(shift)) } else { (self.digits * ten(shift), step.digits) }; // not a limit: how to write a power of ten
        (below != 0 && above % below == 0).then(|| (above / below) as i64)
    }

    pub fn number(self) -> f64 {
        format!("{}e{}", self.digits, self.tens).parse().expect("it is written like a number")
    }
}

/// A number in SI units and which kind of quantity it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure {
    pub si: Exact,
    pub dimension: Dimension,
}

/// The units that the tables and files of the Stand use, by the grammar of docs/tech/05, section 5.
const UNITS: &[(&str, Exact, Dimension)] = &[
    ("", Exact::new(1, 0), Dimension::NUMBER),
    ("%", Exact::new(1, -2), Dimension::NUMBER),
    ("m", Exact::new(1, 0), Dimension::LENGTH),
    ("cm", Exact::new(1, -2), Dimension::LENGTH),
    ("mm", Exact::new(1, -3), Dimension::LENGTH),
    ("km", Exact::new(1, 3), Dimension::LENGTH),
    ("kg", Exact::new(1, 0), Dimension::MASS),
    ("t", Exact::new(1, 3), Dimension::MASS),
    ("s", Exact::new(1, 0), Dimension::TIME),
    ("min", Exact::new(6, 1), Dimension::TIME),
    ("h", Exact::new(36, 2), Dimension::TIME),
    ("d", Exact::new(864, 2), Dimension::TIME),
    ("K", Exact::new(1, 0), Dimension::TEMPERATURE),
    ("Pa", Exact::new(1, 0), Dimension::PRESSURE),
    ("kPa", Exact::new(1, 3), Dimension::PRESSURE),
    ("MPa", Exact::new(1, 6), Dimension::PRESSURE),
    ("bar", Exact::new(1, 5), Dimension::PRESSURE),
    ("N", Exact::new(1, 0), Dimension::FORCE),
    ("kN", Exact::new(1, 3), Dimension::FORCE),
    ("MN", Exact::new(1, 6), Dimension::FORCE),
    ("W", Exact::new(1, 0), Dimension::POWER),
    ("kW", Exact::new(1, 3), Dimension::POWER),
    ("MW", Exact::new(1, 6), Dimension::POWER),
    ("m/s", Exact::new(1, 0), Dimension::SPEED),
    ("kg/s", Exact::new(1, 0), Dimension::FLOW),
    ("g0", Exact::new(980_665, -5), Dimension::ACCELERATION),
    // As the documents write it. A file has `g0`.
    ("g", Exact::new(980_665, -5), Dimension::ACCELERATION),
];

impl Measure {
    /// From a number and a unit, which may be nothing.
    pub fn of(number: &str, unit: &str) -> Option<Measure> {
        let (_, scale, dimension) = UNITS.iter().find(|(name, ..)| *name == unit)?;
        Some(Measure { si: Exact::read(number)?.times(*scale), dimension: *dimension })
    }

    /// `0.1 mm`, or `0.01`, or `5,000,000 kg` at the start of a longer text.
    pub fn read(text: &str) -> Measure {
        let (number, unit) = parts(text);
        Measure::of(number, unit).unwrap_or_else(|| panic!("this isn't a number with a unit: \"{text}\""))
    }

    pub fn written(written: &Written) -> Option<Measure> {
        Measure::of(&written.number, written.unit.as_deref().unwrap_or(""))
    }

    pub fn number(self) -> f64 {
        self.si.number()
    }
}

/// The number at the start of a text and its unit. What follows a plain number is none, as in "0.40 to 1.07 of the rated chamber
/// pressure".
fn parts(text: &str) -> (&str, &str) {
    let mut words = text.split_whitespace().map(|word| word.trim_end_matches(','));
    let (number, unit) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    (number, if UNITS.iter().any(|(name, ..)| *name == unit) { unit } else { "" })
}

/// Two ends of a range, such as `3 to 400 bar`. The unit stands behind the second, and may stand behind the first too.
pub fn range(text: &str) -> [Measure; 2] {
    let (low, high) = text.split_once(" to ").unwrap_or_else(|| panic!("this isn't a range: \"{text}\""));
    let unit = parts(high).1;
    let low = if low.contains(' ') { Measure::read(low) } else { Measure::read(&format!("{low} {unit}")) };
    [low, Measure::read(high)]
}

/// Whether two ways to work out one number gave the same one.
pub fn same(a: f64, b: f64) -> bool {
    a == b || ((a - b) / b).abs() < 1e-12 // not a limit: the last digits of a sum depend on the order in which it is made
}
