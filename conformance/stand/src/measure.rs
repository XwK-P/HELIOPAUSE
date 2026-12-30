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

    /// The other number over this one, if this is a power of ten.
    fn under(self, other: Exact) -> Option<Exact> {
        (self.digits == 1).then(|| Exact { digits: other.digits, tens: other.tens - self.tens })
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

/// The units that have no prefix in the grammar of docs/tech/05, section 5. Degrees and years are no whole multiple of the SI unit, and no
/// table that is read here has them.
const WHOLE: &[(&str, Exact, Dimension)] = &[
    ("kg", Exact::new(1, 0), Dimension::MASS),
    ("min", Exact::new(6, 1), Dimension::TIME),
    ("h", Exact::new(36, 2), Dimension::TIME),
    ("d", Exact::new(864, 2), Dimension::TIME),
    ("t", Exact::new(1, 3), Dimension::MASS),
    ("bar", Exact::new(1, 5), Dimension::PRESSURE),
    ("g0", Exact::new(980_665, -5), Dimension::ACCELERATION),
    ("Wh", Exact::new(36, 2), Dimension::ENERGY),
    ("%", Exact::new(1, -2), Dimension::NUMBER),
];
/// Those that take a prefix.
const BASE: &[(&str, Exact, Dimension)] = &[
    ("m", Exact::new(1, 0), Dimension::LENGTH),
    ("g", Exact::new(1, -3), Dimension::MASS),
    ("s", Exact::new(1, 0), Dimension::TIME),
    ("A", Exact::new(1, 0), Dimension::CURRENT),
    ("K", Exact::new(1, 0), Dimension::TEMPERATURE),
    ("rad", Exact::new(1, 0), Dimension::ANGLE),
    ("N", Exact::new(1, 0), Dimension::FORCE),
    ("Pa", Exact::new(1, 0), Dimension::PRESSURE),
    ("J", Exact::new(1, 0), Dimension::ENERGY),
    ("W", Exact::new(1, 0), Dimension::POWER),
    ("Hz", Exact::new(1, 0), Dimension::FREQUENCY),
    ("V", Exact::new(1, 0), Dimension::VOLTAGE),
    ("L", Exact::new(1, -3), Dimension::VOLUME),
];
const PREFIXES: &[(&str, i32)] = &[("", 0), ("n", -9), ("u", -6), ("µ", -6), ("m", -3), ("c", -2), ("k", 3), ("M", 6), ("G", 9)];

/// One symbol, the longest that fits first, so `min` is a minute.
fn symbol(text: &str) -> Option<(Exact, Dimension)> {
    let of = |units: &[(&str, Exact, Dimension)], name: &str| units.iter().find(|(unit, ..)| *unit == name).map(|(_, scale, dimension)| (*scale, *dimension));
    let prefixed = |(prefix, tens): &(&str, i32)| {
        text.strip_prefix(prefix).and_then(|rest| of(BASE, rest)).map(|(scale, dimension)| (scale.times(Exact::new(1, *tens)), dimension))
    };
    of(WHOLE, text).or_else(|| PREFIXES.iter().find_map(prefixed))
}

/// A unit by the grammar of files: symbols with whole powers, joined by `*` and `/`. Nothing if it is none, or if it divides by something
/// that isn't a power of ten, such as a minute.
fn unit(text: &str) -> Option<(Exact, Dimension)> {
    let mut whole = (Exact::new(1, 0), Dimension::NUMBER);
    if text.is_empty() {
        return Some(whole);
    }
    let mut over = false;
    for part in text.split_inclusive(['*', '/']) {
        let (name, power) = part.trim_end_matches(['*', '/']).split_once('^').unwrap_or((part.trim_end_matches(['*', '/']), "1"));
        let (scale, dimension) = symbol(name)?;
        let power: i32 = power.parse().ok()?;
        let power = if over { -power } else { power };
        for _ in 0..power.unsigned_abs() {
            whole = if power.is_negative() { (scale.under(whole.0)?, whole.1.over(dimension)) } else { (whole.0.times(scale), whole.1.times(dimension)) }; // not a limit: how to write a quotient
        }
        over = part.ends_with('/');
    }
    Some(whole)
}

/// As the documents write it. A file has `g0`, and there `g` is a gram.
fn in_a_document(text: &str) -> Option<(Exact, Dimension)> {
    unit(if text == "g" { "g0" } else { text })
}

impl Measure {
    fn of(number: &str, unit: Option<(Exact, Dimension)>) -> Option<Measure> {
        let (scale, dimension) = unit?;
        Some(Measure { si: Exact::read(number)?.times(scale), dimension })
    }

    /// `0.1 mm`, or `0.01`, or `5,000,000 kg` at the start of a longer text of a document.
    pub fn read(text: &str) -> Measure {
        let (number, unit) = parts(text);
        Measure::of(number, in_a_document(unit)).unwrap_or_else(|| panic!("this isn't a number with a unit: \"{text}\""))
    }

    /// The whole text of a field in a file, such as `"-80.58 kg"`.
    pub fn in_a_file(text: &str) -> Option<Measure> {
        let (number, name) = text.split_once(' ').unwrap_or((text, ""));
        Measure::of(number, unit(name))
    }

    pub fn written(written: &Written) -> Option<Measure> {
        Measure::of(&written.number, unit(written.unit.as_deref().unwrap_or("")))
    }

    pub fn number(self) -> f64 {
        self.si.number()
    }
}

/// The number at the start of a text and its unit. Behind a plain number a few words may go on, as in "0.40 to 1.07 of the rated chamber
/// pressure". Any other word has to be a unit, or a new one would be taken for none.
fn parts(text: &str) -> (&str, &str) {
    let mut words = text.split_whitespace().map(|word| word.trim_end_matches(','));
    let (number, name) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    if ["of", "at", "and", "in"].contains(&name) {
        return (number, "");
    }
    (number, name)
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
