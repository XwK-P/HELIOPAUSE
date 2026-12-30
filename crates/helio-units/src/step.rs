//! The steps of a value (docs/tech/06, section 7.1).

use alloc::string::String;

use crate::{Dimension, Written, Wrong};

/// The finest change that somebody makes to a value, such as `0.1 mm`. A value is a whole number of steps, counted from zero, and
/// is kept as that count. **Only the functions here turn a count into SI and back,** so nobody compares two roundings of one
/// number.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub size: Written,
    pub dimension: Dimension,
}

impl Step {
    /// # Errors
    /// It isn't a number with a unit, or it isn't above zero.
    pub fn read(text: &str) -> Result<Step, Wrong> {
        let _ = text;
        unimplemented!("stand/content")
    }

    pub fn si(&self, count: i64) -> f64 {
        let _ = count;
        unimplemented!("stand/content")
    }

    /// The nearest whole number of steps.
    pub fn nearest(&self, si: f64) -> i64 {
        let _ = si;
        unimplemented!("stand/content")
    }

    /// The shortest decimal of so many steps in this unit, such as `0.2 m`.
    pub fn written(&self, count: i64, unit: Option<&str>) -> String {
        let _ = (count, unit);
        unimplemented!("stand/content")
    }
}
