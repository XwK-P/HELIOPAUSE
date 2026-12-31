//! One line of the register.

use std::fmt;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub id: String,
    pub quantity: String,
    pub expected: Option<f64>,
    pub within: Option<f64>,
    pub within_percent: Option<f64>,
    pub within_factor: Option<f64>,
    pub at_least: Option<f64>,
    pub at_most: Option<f64>,
    pub unit: String,
    pub source: String,
    pub venue: Venue,
    pub state: State,
    /// How far off a miss is, as the document states it, or a target that will be one. See `Limit::stated`.
    pub error: Option<f64>,
    /// How many decimals `error` is written with. `rows` reads them.
    #[serde(skip)]
    pub decimals: usize,
    /// How the limit follows from the document's words, if its numbers don't stand there.
    pub note: Option<String>,
    #[serde(default)]
    pub evidence_for: Vec<String>,
    #[serde(default)]
    pub tuned_for: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Venue {
    #[serde(rename = "design script")]
    DesignScript,
    #[serde(rename = "component test")]
    ComponentTest,
    #[serde(rename = "headless mission")]
    HeadlessMission,
    #[serde(rename = "software graphics")]
    SoftwareGraphics,
    #[serde(rename = "graphics card")]
    GraphicsCard,
    /// Compares what several machines found.
    #[serde(rename = "several machines")]
    SeveralMachines,
}

/// In order: a move to an earlier one is a step back.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Target,
    Miss,
    Passing,
}

impl State {
    /// As a file of the register writes it.
    pub fn word(self) -> &'static str {
        match self {
            State::Target => "target",
            State::Miss => "miss",
            State::Passing => "passing",
        }
    }
}

/// What decides whether a value passes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit {
    Within { expected: f64, off: f64 },
    Percent { expected: f64, off: f64 },
    Factor { expected: f64, off: f64 },
    Between { least: f64, most: f64 },
}

impl Limit {
    /// How far a value is from what is wanted, in the measure the limit is given in.
    pub fn distance(self, value: f64) -> f64 {
        match self {
            Limit::Within { expected, .. } => (value - expected).abs(),
            Limit::Percent { expected, .. } => (value - expected).abs() / expected.abs() * 100.0,
            Limit::Factor { expected, .. } => {
                let ratio = value / expected;
                if ratio > 0.0 {
                    ratio.max(1.0 / ratio)
                } else if value.is_nan() {
                    value
                } else {
                    f64::INFINITY
                }
            }
            Limit::Between { .. } if value.is_nan() => value,
            Limit::Between { least, most } => (least - value).max(value - most).max(0.0),
        }
    }

    /// An error as `distance` measures it. Documents state a factor from either side: 0.2 of what is expected is 5 times off.
    pub fn stated(self, error: f64) -> f64 {
        if self.is_share(error) { 1.0 / error } else { error }
    }

    /// How far a value is off, in the measure and from the side in which a document stated `like`.
    pub fn error(self, value: f64, like: f64) -> f64 {
        if self.is_share(like) { 1.0 / self.distance(value) } else { self.distance(value) }
    }

    /// Whether an error, stated like another one, is larger than it.
    pub fn is_worse(self, error: f64, stated: f64) -> bool {
        if self.is_share(stated) { error < stated } else { error > stated }
    }

    fn is_share(self, error: f64) -> bool {
        matches!(self, Limit::Factor { .. }) && error > 0.0 && error < 1.0
    }

    pub fn allowed(self) -> f64 {
        match self {
            Limit::Within { off, .. } | Limit::Percent { off, .. } | Limit::Factor { off, .. } => off,
            Limit::Between { .. } => 0.0,
        }
    }

    pub fn holds(self, value: f64) -> bool {
        value.is_finite() && self.distance(value) <= self.allowed()
    }

    /// Whether every value this limit lets through also passes `before`.
    pub fn as_strict_as(self, before: Limit) -> bool {
        match (self, before) {
            (Limit::Within { expected: a, off: x }, Limit::Within { expected: b, off: y })
            | (Limit::Percent { expected: a, off: x }, Limit::Percent { expected: b, off: y })
            | (Limit::Factor { expected: a, off: x }, Limit::Factor { expected: b, off: y }) => a == b && x <= y,
            (Limit::Between { least: a, most: x }, Limit::Between { least: b, most: y }) => a >= b && x <= y,
            _ => false,
        }
    }
}

impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Limit::Within { expected, off } => write!(f, "{expected} within {off}"),
            Limit::Percent { expected, off } => write!(f, "{expected} within {off}%"),
            Limit::Factor { expected, off } => write!(f, "{expected} within a factor of {off}"),
            Limit::Between { least, most } if most == f64::INFINITY => write!(f, "at least {least}"),
            Limit::Between { least, most } if least == f64::NEG_INFINITY => write!(f, "at most {most}"),
            Limit::Between { least, most } => write!(f, "{least} to {most}"),
        }
    }
}

impl Row {
    /// The one limit the row gives.
    pub fn limit(&self) -> Result<Limit, String> {
        let limit = match (self.expected, self.within, self.within_percent, self.within_factor, self.at_least, self.at_most) {
            (Some(expected), Some(off), None, None, None, None) => Limit::Within { expected, off },
            (Some(expected), None, Some(off), None, None, None) if expected != 0.0 => Limit::Percent { expected, off },
            (Some(expected), None, None, Some(off), None, None) if expected != 0.0 && off >= 1.0 => Limit::Factor { expected, off },
            (None, None, None, None, least, most) if least.or(most).is_some() => {
                Limit::Between { least: least.unwrap_or(f64::NEG_INFINITY), most: most.unwrap_or(f64::INFINITY) }
            }
            (Some(0.0), None, Some(_), None, None, None) => return Err("allows a share of 0, which is 0. Give a number in the row's unit instead".into()),
            _ => return Err("needs one limit: expected with within, within_percent or within_factor, or at_least, at_most or both".into()),
        };
        let numbers = self.limit_numbers();
        if numbers.iter().any(|n| !n.is_finite()) || limit.allowed() < 0.0 {
            return Err("has a limit that is not a finite number, or allows less than nothing".into());
        }
        if matches!(limit, Limit::Between { least, most } if least > most) {
            return Err("has at_least above at_most, so nothing can pass".into());
        }
        Ok(limit)
    }

    /// The largest error that may be measured, because it is rounded like the one stated.
    pub fn worst(&self) -> Option<f64> {
        let (limit, error) = (self.limit().ok()?, self.error?);
        let half = self.half();
        // A share is worse the smaller it is.
        let least = error - half;
        Some(if !limit.is_share(error) {
            error + half
        } else if least > 0.0 {
            limit.stated(least)
        } else {
            f64::INFINITY
        })
    }

    /// Whether the last digit of `error` lets it grow by more than a tenth: 0.1 of what is wanted would hold down to 0.05.
    fn is_too_coarse(&self) -> bool {
        self.error.is_some_and(|error| self.half() > error / 10.0 * (1.0 + 1e-9))
    }

    /// Half the last digit that `error` is written with.
    fn half(&self) -> f64 {
        0.5 * 0.1_f64.powi(i32::try_from(self.decimals).unwrap_or(i32::MAX))
    }

    /// The numbers the limit is written with.
    pub fn limit_numbers(&self) -> Vec<f64> {
        [self.expected, self.within, self.within_percent, self.within_factor, self.at_least, self.at_most].into_iter().flatten().collect()
    }

    /// What is wrong with the row by itself.
    pub fn problems(&self) -> Vec<String> {
        let mut found = Vec::new();
        found.extend(self.limit().err());
        for (key, text) in [("quantity", &self.quantity), ("source", &self.source)] {
            if text.trim().is_empty() {
                found.push(format!("has an empty {key}"));
            }
        }
        match (self.state, self.error) {
            (State::Miss, None) => found.push("is a miss without the error that its document states".into()),
            (State::Passing, Some(_)) => found.push("has an error, and a passing check has none".into()),
            _ => {}
        }
        if self.error.is_some_and(|e| !e.is_finite() || e < 0.0) {
            found.push("has an error that is not a finite number, or has a minus sign".into());
        } else if self.error == Some(0.0) {
            found.push("has an error of 0, and a miss is off by more than nothing. Write as many digits as show it".into());
        } else if self.is_too_coarse() {
            found.push(format!(
                "has an error with too few digits, because rounding to them could hide a tenth of it. Write one more: {:.*}",
                self.decimals + 1,
                self.error.unwrap_or_default()
            ));
        }
        found
    }
}

/// The rows of one file.
pub fn rows(text: &str) -> Result<Vec<Row>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct File {
        #[serde(default)]
        check: Vec<Row>,
    }
    /// The same file for a second look, because 7 and 7.0 are one number.
    #[derive(Deserialize)]
    struct Written {
        #[serde(default)]
        check: Vec<Miss>,
    }
    #[derive(Deserialize)]
    struct Miss {
        error: Option<toml::Spanned<f64>>,
    }
    let mut rows = toml::from_str::<File>(text).map_err(|e| e.to_string())?.check;
    let written = toml::from_str::<Written>(text).map_err(|e| e.to_string())?.check;
    for (row, miss) in rows.iter_mut().zip(written) {
        row.decimals = miss.error.and_then(|error| text.get(error.span())).map_or(0, decimals);
    }
    Ok(rows)
}

/// Of a number as TOML writes it: 2 for `7.00`, 4 for `1.5e-3`.
fn decimals(number: &str) -> usize {
    let (digits, power) = number.split_once(['e', 'E']).unwrap_or((number, "0"));
    let after = digits.split_once('.').map_or(0, |(_, after)| after.replace('_', "").len());
    let after = i64::try_from(after).unwrap_or(0) - power.parse::<i64>().unwrap_or(0);
    usize::try_from(after).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limit(keys: &str) -> Result<Limit, String> {
        let text = format!("[[check]]\nid='A'\nquantity='q'\nunit=''\nsource='s'\nvenue='component test'\nstate='target'\n{keys}");
        rows(&text)?.remove(0).limit()
    }

    #[test]
    fn each_kind_of_limit_holds_at_its_edge_and_not_past_it() {
        for (keys, inside, outside) in [
            ("expected = 10\nwithin = 2", [8.0, 12.0], [7.9, 12.1]),
            ("expected = -10\nwithin_percent = 10", [-9.0, -11.0], [-8.9, -11.1]),
            ("expected = 10\nwithin_factor = 2", [5.0, 20.0], [4.9, 20.1]),
            ("at_least = 1\nat_most = 3", [1.0, 3.0], [0.9, 3.1]),
            ("at_most = 3", [-1e300, 3.0], [3.1, f64::NEG_INFINITY]),
            ("expected = 0\nwithin = 0", [0.0, -0.0], [1e-300, -1e-300]),
        ] {
            let limit = limit(keys).unwrap();
            assert!(inside.iter().all(|v| limit.holds(*v)), "{keys}");
            assert!(outside.iter().all(|v| !limit.holds(*v)), "{keys}");
            assert!(!limit.holds(f64::NAN), "{keys}");
        }
        assert!(!limit("expected = 10\nwithin_factor = 2").unwrap().holds(-10.0));
    }

    #[test]
    fn refuses_limits_that_decide_nothing_or_twice() {
        for keys in [
            "",
            "expected = 1",
            "within = 1",
            "expected = 1\nwithin = 1\nat_most = 3",
            "expected = 0\nwithin_percent = 5",
            "at_least = 3\nat_most = 1",
            "expected = 1\nwithin = inf",
            "expected = 1\nwithin = -1",
            "at_most = nan",
        ] {
            assert!(limit(keys).is_err(), "{keys}");
        }
    }

    #[test]
    fn the_error_of_a_miss_has_enough_digits_to_hold_it() {
        for (error, enough) in [
            ("7", true),
            ("5", true),
            ("4", false),
            ("4.0", true),
            ("0.1", false),
            ("0.10", true),
            ("0.5", true),
            ("0.2", false),
            ("12", true),
            ("1e-3", false),
            ("1.0e-3", true),
            ("0", false),
            ("0.000", false),
        ] {
            let text = format!(
                "[[check]]\nid='A'\nquantity='q'\nexpected=1\nwithin_factor=2\nunit=''\nsource='s'\nvenue='component test'\nstate='miss'\nerror={error}"
            );
            assert_eq!(rows(&text).unwrap().remove(0).problems().is_empty(), enough, "{error}");
        }
    }

    #[test]
    fn knows_which_limit_is_stricter() {
        let strict = |a: &str, b: &str| limit(a).unwrap().as_strict_as(limit(b).unwrap());
        assert!(strict("expected = 1\nwithin = 1", "expected = 1\nwithin = 2"));
        assert!(!strict("expected = 1\nwithin = 2", "expected = 1\nwithin = 1"));
        assert!(!strict("expected = 1.5\nwithin = 1", "expected = 1\nwithin = 2"));
        assert!(strict("at_least = 1\nat_most = 2", "at_most = 2"));
        assert!(!strict("at_most = 2", "at_least = 1\nat_most = 2"));
        assert!(!strict("at_most = 2", "expected = 0\nwithin = 2"));
    }
}
