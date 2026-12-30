//! What is proven of a design, in the words of docs/design/record/06-heritage.md, section 6.2.

/// Whether a test has shown that a subsystem works.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Proven {
    /// A tested block has every value that touches it the same.
    Kept,
    /// None has, but another block of the family was tested.
    Changed,
    Untested,
}

/// How near a block is to another one (docs/design/articles/01, section 1.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Likeness {
    Near,
    SomeWay,
    Far,
}

impl Likeness {
    /// From 1, which is the same, down to 0.
    pub fn of(likeness: f64) -> Likeness {
        match likeness {
            _ if likeness >= 0.9 => Likeness::Near,
            _ if likeness >= 0.6 => Likeness::SomeWay,
            _ => Likeness::Far,
        }
    }
}
