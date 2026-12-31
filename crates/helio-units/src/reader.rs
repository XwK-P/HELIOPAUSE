//! Reads an expression from left to right.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::unit;
use crate::{Address, Expression, Index, Segment, Sign, Written, Wrong};

/// Brackets in brackets, so that no text can fill the memory of whoever reads it.
const DEEPEST: u32 = 64;

/// They join two values, so they can't be names, except behind a dot.
const JOINING: [&str; 4] = ["and", "or", "not", "is"];

type Read<T> = Result<T, Wrong>;

pub struct Reader<'a> {
    text: &'a str,
    at: usize,
    deep: u32,
}

/// How many characters of the start of a text are a name, or a number that stands where a name should.
fn word(text: &str) -> &str {
    let end = text.find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')).unwrap_or(text.len());
    &text[..end]
}

fn digits(text: &str) -> usize {
    text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len())
}

/// How long the date is with which a text begins, such as `1959-10-04T02:24`, or 0.
fn date(text: &str) -> usize {
    let mut end = digits(text);
    for sign in ['-', '-', 'T', ':'] {
        let Some(rest) = text[end..].strip_prefix(sign).filter(|rest| digits(rest) > 0) else { return 0 };
        end += 1 + digits(rest);
    }
    let seconds = text[end..].strip_prefix(':').map_or(0, digits);
    if seconds == 0 { end } else { end + 1 + seconds }
}

impl<'a> Reader<'a> {
    pub fn new(text: &'a str) -> Reader<'a> {
        Reader { text, at: 0, deep: 0 }
    }

    pub fn all(mut self) -> Read<Expression> {
        let expression = self.or()?;
        self.skip();
        let rest = self.rest();
        if rest.is_empty() {
            return Ok(expression);
        }
        let end = unit::word(rest);
        if end > 0 && self.text[..self.at].trim_end().ends_with(|c: char| c.is_ascii_digit()) {
            return self.wrong(format!("there is no unit \"{}\"", &rest[..end]));
        }
        let next = if end > 0 { &rest[..end] } else { rest.split_inclusive(|_: char| true).next().unwrap_or(rest) };
        self.wrong(format!("\"{next}\" can't stand here. Everything before it is already whole"))
    }

    pub fn beginning(mut self) -> Read<(Expression, usize)> {
        let expression = self.or()?;
        Ok((expression, self.at))
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn skip(&mut self) {
        self.at = self.text.len() - self.rest().trim_ascii_start().len();
    }

    fn wrong<T>(&self, why: impl Into<String>) -> Read<T> {
        Err(Wrong { at: self.at, why: why.into() })
    }

    /// Goes past this sign, if it is the next thing.
    fn sign(&mut self, sign: &str) -> bool {
        let before = self.at;
        self.skip();
        let is = self.rest().starts_with(sign);
        self.at = if is { self.at + sign.len() } else { before };
        is
    }

    /// Goes past this word, if it is the next one.
    fn word(&mut self, wanted: &str) -> bool {
        let before = self.at;
        self.skip();
        let is = word(self.rest()) == wanted;
        self.at = if is { self.at + wanted.len() } else { before };
        is
    }

    fn must(&mut self, sign: &str) -> Read<()> {
        if self.sign(sign) {
            return Ok(());
        }
        self.skip();
        self.wrong(format!("here a \"{sign}\" is missing"))
    }

    fn joined(left: Expression, sign: Sign, right: Expression) -> Expression {
        Expression::Two(Box::new(left), sign, Box::new(right))
    }

    fn or(&mut self) -> Read<Expression> {
        let mut left = self.and()?;
        while self.word("or") {
            left = Self::joined(left, Sign::Or, self.and()?);
        }
        Ok(left)
    }

    fn and(&mut self) -> Read<Expression> {
        let mut left = self.not()?;
        while self.word("and") {
            left = Self::joined(left, Sign::And, self.not()?);
        }
        Ok(left)
    }

    fn not(&mut self) -> Read<Expression> {
        if self.word("not") { Ok(Expression::Not(Box::new(self.compare()?))) } else { self.compare() }
    }

    fn compare(&mut self) -> Read<Expression> {
        let left = self.sum()?;
        let sign = if self.sign("<=") {
            Sign::AtMost
        } else if self.sign(">=") {
            Sign::AtLeast
        } else if self.sign("<") {
            Sign::Less
        } else if self.sign(">") {
            Sign::More
        } else if self.word("is") {
            if self.word("not") { Sign::IsNot } else { Sign::Is }
        } else {
            return Ok(left);
        };
        Ok(Self::joined(left, sign, self.sum()?))
    }

    fn sum(&mut self) -> Read<Expression> {
        let mut left = self.term()?;
        loop {
            let sign = if self.sign("+") {
                Sign::Plus
            } else if self.sign("-") {
                Sign::Minus
            } else {
                return Ok(left);
            };
            left = Self::joined(left, sign, self.term()?);
        }
    }

    fn term(&mut self) -> Read<Expression> {
        let mut left = self.unary()?;
        loop {
            let sign = if self.sign("*") {
                Sign::Times
            } else if self.sign("/") {
                Sign::Over
            } else {
                return Ok(left);
            };
            left = Self::joined(left, sign, self.unary()?);
        }
    }

    fn unary(&mut self) -> Read<Expression> {
        let negative = self.sign("-");
        let atom = self.atom()?;
        let value = if self.sign("^") { Expression::Power(Box::new(atom), self.power()?) } else { atom };
        Ok(if negative { Expression::Negative(Box::new(value)) } else { value })
    }

    fn power(&mut self) -> Read<i32> {
        self.skip();
        let sign = usize::from(self.rest().starts_with('-'));
        let end = sign + digits(&self.rest()[sign..]);
        let Ok(power) = self.rest()[..end].parse() else { return self.wrong("a power is a whole number") };
        if self.rest()[end..].starts_with('.') {
            return self.wrong("a power is a whole number");
        }
        self.at += end;
        Ok(power)
    }

    fn atom(&mut self) -> Read<Expression> {
        self.skip();
        if self.sign("?") {
            return Ok(Expression::Gap);
        }
        match self.rest().chars().next() {
            Some('(') => self.inside(|reader| {
                let expression = reader.or()?;
                reader.must(")")?;
                Ok(expression)
            }),
            Some('0'..='9') => Ok(self.number()),
            Some('a'..='z') => self.name(),
            _ => self.wrong("here a number, a name or a bracket is missing"),
        }
    }

    /// Goes past an opening bracket and reads what stands in it.
    fn inside<T>(&mut self, read: impl FnOnce(&mut Self) -> Read<T>) -> Read<T> {
        if self.deep == DEEPEST {
            return self.wrong("so many brackets in brackets can't be read");
        }
        self.must("(")?;
        self.deep += 1;
        let inside = read(self)?;
        self.deep -= 1;
        Ok(inside)
    }

    /// A date, or a number with or without a unit.
    fn number(&mut self) -> Expression {
        let rest = self.rest();
        let date = date(rest);
        if date > 0 {
            self.at += date;
            return Expression::Date(rest[..date].into());
        }
        let whole = digits(rest);
        let part = rest[whole..].strip_prefix('.').map_or(0, digits);
        let end = if part == 0 { whole } else { whole + 1 + part };
        let gap = usize::from(rest[end..].starts_with(' '));
        let unit = unit::at_the_start(&rest[end + gap..]).map(|(_, bytes)| &rest[end + gap..end + gap + bytes]);
        self.at += end + unit.map_or(0, |unit| gap + unit.len());
        Expression::Measure(Written { number: rest[..end].into(), unit: unit.map(String::from) })
    }

    /// An address, or the call of a function.
    fn name(&mut self) -> Read<Expression> {
        let name = word(self.rest());
        if JOINING.contains(&name) {
            return self.wrong(format!("before \"{name}\" a value is missing"));
        }
        if !self.rest()[name.len()..].trim_ascii_start().starts_with('(') {
            return Ok(Expression::Address(self.address()?));
        }
        self.at += name.len();
        if name == "table" {
            return self.inside(Self::table);
        }
        let arguments = self.inside(|reader| {
            let mut arguments = Vec::new();
            if reader.sign(")") {
                return Ok(arguments);
            }
            loop {
                arguments.push(reader.or()?);
                if !reader.sign(",") {
                    reader.must(")")?;
                    return Ok(arguments);
                }
            }
        });
        Ok(Expression::Call(name.into(), arguments?))
    }

    fn table(&mut self) -> Read<Expression> {
        let of = self.or()?;
        let mut points = Vec::new();
        while self.sign(",") {
            let at = self.or()?;
            self.must(":")?;
            points.push((at, self.or()?));
        }
        self.must(")")?;
        Ok(Expression::Table(Box::new(of), points))
    }

    fn address(&mut self) -> Read<Address> {
        let mut segments = Vec::new();
        loop {
            let name = word(self.rest());
            if !name.starts_with(|c: char| c.is_ascii_lowercase()) {
                return self.wrong("behind a dot stands a name");
            }
            self.at += name.len();
            let index = if self.rest().starts_with('[') { Some(self.index()?) } else { None };
            segments.push(Segment { name: name.into(), index });
            if !self.rest().starts_with('.') {
                return Ok(Address(segments));
            }
            self.at += 1;
        }
    }

    fn index(&mut self) -> Read<Index> {
        self.at += 1;
        let index = if self.sign("*") {
            Index::Every
        } else {
            self.skip();
            let end = digits(self.rest());
            match self.rest()[..end].parse() {
                Ok(number) if number > 0 => {
                    self.at += end;
                    Index::Number(number)
                }
                _ => return self.wrong("in these brackets stands a number from 1 on, or \"*\" for all of them"),
            }
        };
        self.must("]")?;
        Ok(index)
    }
}
