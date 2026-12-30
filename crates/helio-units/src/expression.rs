//! The grammar that content files and Procedures share (docs/tech/05, section 5): numbers with units, addresses and expressions.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Dimension;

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
        unimplemented!("stand/content")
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
        let _ = text;
        unimplemented!("stand/content")
    }

    /// The one way to write it. Reading that gives the same tree.
    pub fn written(&self) -> String {
        unimplemented!("stand/content")
    }

    /// Which kind of quantity it gives, if the names give these.
    ///
    /// # Errors
    /// A sentence that names what doesn't go together, such as a length and a speed.
    pub fn dimension(&self, of: &dyn Fn(&Address) -> Option<Dimension>) -> Result<Dimension, String> {
        let _ = of;
        unimplemented!("stand/content")
    }

    /// In SI units, for one without dates, gaps and comparisons.
    ///
    /// # Errors
    /// A sentence that names what has no value.
    pub fn value(&self, of: &dyn Fn(&Address) -> Option<f64>) -> Result<f64, String> {
        let _ = of;
        unimplemented!("stand/content")
    }
}
