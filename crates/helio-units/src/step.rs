//! The steps of a value (docs/tech/06, section 7.1).

use alloc::format;
use alloc::string::String;

use crate::unit::{self, Decimal, Unit};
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
        let (number, unit) = text.split_once(' ').map_or((text, None), |(number, unit)| (number, Some(unit)));
        let size = Written { number: number.into(), unit: unit.map(String::from) };
        let (one, dimension) = size.si()?;
        if one > 0.0 { Ok(Step { size, dimension }) } else { Err(Wrong { at: 0, why: format!("a step is more than 0, and this is {text}") }) }
    }

    pub fn si(&self, count: i64) -> f64 {
        let exact = self.steps(count).and_then(|(number, unit)| unit.si(number));
        // So many digits come up in no file of ours. Then the last one may be rounded twice.
        let size = exact.unwrap_or_else(|| self.size.si().map_or(f64::NAN, |(one, _)| one * count.unsigned_abs() as f64));
        if count < 0 { -size } else { size }
    }

    /// The nearest whole number of steps.
    pub fn nearest(&self, si: f64) -> i64 {
        let about = helio_math::floor(si / self.si(1) + 0.5) as i64;
        let off = |count: i64| (self.si(count) - si).abs();
        [about.saturating_sub(1), about.saturating_add(1)].into_iter().fold(about, |best, count| if off(count) < off(best) { count } else { best })
    }

    /// How many steps this number is, if it is a whole number of them. It has no sign.
    pub fn count(&self, value: &Written) -> Option<i64> {
        let ((number, unit), (step, own)) = (value.exact().ok()?, self.size.exact().ok()?);
        if unit.dimension != self.dimension {
            return None;
        }
        if let Some(count) = unit.count(number, own).and_then(|number| number.over(step)) {
            return count.whole();
        }
        // An angle in radians is no whole number of degrees, and no digits say how near it is.
        let (si, _) = value.si().ok()?;
        let count = self.nearest(si);
        ((self.si(count) - si).abs() <= 1e-9 * self.si(1)).then_some(count)
    }

    /// The same step with its size in another unit, if digits can say that. Then [`Step::written`] writes in this unit too.
    pub fn in_unit(self, unit: Option<&str>) -> Step {
        let size = || {
            let ((number, own), other) = (self.size.exact().ok()?, unit::whole(unit?).filter(|unit| unit.dimension == self.dimension)?);
            Some(Written { number: own.count(number, other)?.written(), unit: unit.map(String::from) })
        };
        Step { size: size().unwrap_or_else(|| self.size.clone()), ..self }
    }

    /// The shortest decimal of so many steps in this unit, such as `0.2 m`. Without a unit, or with one that measures something else, it
    /// is the unit of the step.
    pub fn written(&self, count: i64, unit: Option<&str>) -> String {
        let asked = unit.and_then(|symbol| Some((unit::whole(symbol).filter(|unit| unit.dimension == self.dimension)?, symbol)));
        let own = || (self.steps(1).map_or(Unit::ONE, |(_, unit)| unit), self.size.unit.as_deref().unwrap_or(""));
        let (unit, symbol) = asked.unwrap_or_else(own);
        let exact = self.steps(count).and_then(|(number, own)| own.count(number, unit)).map(Decimal::written);
        let digits = exact.unwrap_or_else(|| format!("{}", self.si(count).abs() / unit.si(Decimal::ONE).unwrap_or(1.0)));
        let (sign, gap) = (if count < 0 { "-" } else { "" }, if symbol.is_empty() { "" } else { " " });
        format!("{sign}{digits}{gap}{symbol}")
    }

    /// So many steps without their sign, before anything is rounded.
    fn steps(&self, count: i64) -> Option<(Decimal, Unit)> {
        let (number, unit) = self.size.exact().ok()?;
        Some((number.times(Decimal { digits: count.unsigned_abs().into(), tens: 0 })?, unit))
    }
}
