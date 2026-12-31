//! The grammar that content files and Procedures share (docs/tech/05, section 5): numbers with units, addresses and expressions.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::reader::Reader;
use crate::unit::{self, Decimal, Unit};
use crate::{Dimension, print, work};

/// Where a text is wrong, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wrong {
    /// The byte at which it stands, counted from 0.
    pub at: usize,
    pub why: String,
}

/// A number and its unit as somebody wrote them, such as `0.10 m`. Printing gives the same text again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub number: String,
    pub unit: Option<String>,
}

impl Written {
    /// In SI units, with angles in radians, and which kind of quantity it is.
    ///
    /// # Errors
    /// It isn't a number, or there is no such unit.
    pub fn si(&self) -> Result<(f64, Dimension), Wrong> {
        let (number, unit) = self.exact()?;
        let size = unit.si(number).ok_or_else(|| self.too_long())?;
        Ok((size, unit.dimension))
    }

    /// The digits and the unit, before anything is rounded.
    pub(crate) fn exact(&self) -> Result<(Decimal, Unit), Wrong> {
        let digits = self.number.starts_with(|c: char| c.is_ascii_digit()) && self.number.ends_with(|c: char| c.is_ascii_digit());
        if !digits || self.number.contains(|c: char| !c.is_ascii_digit() && c != '.') || self.number.matches('.').count() > 1 {
            return Err(Wrong { at: 0, why: format!("\"{}\" is no number", self.number) });
        }
        let number = Decimal::read(&self.number).ok_or_else(|| self.too_long())?;
        let Some(symbol) = &self.unit else { return Ok((number, Unit::ONE)) };
        let no_unit = || Wrong { at: self.number.len() + 1, why: format!("there is no unit \"{symbol}\"") };
        Ok((number, unit::whole(symbol).ok_or_else(no_unit)?))
    }

    fn too_long(&self) -> Wrong {
        Wrong { at: 0, why: format!("\"{}\" has more digits than the game can work with", self.number) }
    }
}

impl fmt::Display for Written {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.number)?;
        self.unit.iter().try_for_each(|unit| write!(f, " {unit}"))
    }
}

/// `engine[3].chamber_pc`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address(pub Vec<Segment>);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Segment {
    pub name: String,
    pub index: Option<Index>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Index {
    /// They count from 1.
    Number(u32),
    /// `[*]`: every such part that is still attached.
    Every,
}

/// The tree of an expression. A content file may use only sums, products, powers, names and the three calls `sqrt`, `min` and
/// `max`.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Measure(Written),
    /// As it is written, in UTC.
    Date(String),
    Address(Address),
    /// `?`, which the sentence view leaves for the player to fill.
    Gap,
    Call(String, Vec<Expression>),
    /// `table(x, x1: y1, x2: y2)`.
    Table(Box<Expression>, Vec<(Expression, Expression)>),
    Negative(Box<Expression>),
    Power(Box<Expression>, i32),
    Not(Box<Expression>),
    Two(Box<Expression>, Sign, Box<Expression>),
}

/// What stands between the two sides of an expression.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Sign {
    Or,
    And,
    Less,
    AtMost,
    More,
    AtLeast,
    Is,
    IsNot,
    Plus,
    Minus,
    Times,
    Over,
}

impl Expression {
    /// # Errors
    /// The first place at which it isn't one.
    pub fn read(text: &str) -> Result<Expression, Wrong> {
        Reader::new(text).all()
    }

    /// The expression with which a text begins, and at which byte it ends. A statement of a Procedure goes on behind it.
    ///
    /// # Errors
    /// The first place at which it isn't one.
    pub fn begin(text: &str) -> Result<(Expression, usize), Wrong> {
        Reader::new(text).beginning()
    }

    /// The one way to write it. Reading that gives the same tree.
    pub fn written(&self) -> String {
        print::written(self)
    }

    /// Those of which it is made directly.
    pub fn inner(&self) -> Vec<&Expression> {
        match self {
            Expression::Measure(_) | Expression::Date(_) | Expression::Address(_) | Expression::Gap => Vec::new(),
            Expression::Call(_, arguments) => arguments.iter().collect(),
            Expression::Table(of, points) => core::iter::once(&**of).chain(points.iter().flat_map(|(at, value)| [at, value])).collect(),
            Expression::Negative(of) | Expression::Power(of, _) | Expression::Not(of) => [&**of].into(),
            Expression::Two(left, _, right) => [&**left, &**right].into(),
        }
    }

    /// Which kind of quantity it gives, if the names give these.
    ///
    /// # Errors
    /// A sentence that names what doesn't go together, such as a length and a speed.
    pub fn dimension(&self, of: &dyn Fn(&Address) -> Option<Dimension>) -> Result<Dimension, String> {
        work::dimension(self, of)
    }

    /// In SI units, for one without dates, gaps and comparisons.
    ///
    /// # Errors
    /// A sentence that names what has no value.
    pub fn value(&self, of: &dyn Fn(&Address) -> Option<f64>) -> Result<f64, String> {
        work::value(self, of)
    }
}
