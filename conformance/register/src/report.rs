//! How a test hands over what it measured.

use std::fs::OpenOptions;
use std::io::Write;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Names the file that `cargo xtask conform` collects reports in.
pub const REPORTS: &str = "CONFORMANCE_REPORTS";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Report {
    pub id: String,
    pub quantity: String,
    /// None stands for a value that is not a finite number. Written as text, because the reader of JSON may be one step off in the
    /// last bit of a number.
    #[serde(serialize_with = "to_text", deserialize_with = "from_text")]
    pub value: Option<f64>,
    /// Why this machine can't measure it.
    #[serde(default)]
    pub not_here: Option<String>,
}

/// Reports one measured quantity of one check. Whether it is good enough is decided by the register, not here.
///
/// # Panics
/// If the report can't be written, because a lost report must not look like a finished test.
pub fn report(id: &str, quantity: &str, value: f64) {
    println!("{id}, {quantity}: {value}");
    write(&Report { id: id.into(), quantity: quantity.into(), value: Some(value).filter(|v| v.is_finite()), not_here: None });
}

/// Says that this machine can't measure a quantity whose row has the venue `software graphics`, `graphics card` or
/// `several machines`, and why, such as "no graphics driver". Without it a test that ends early looks like a check that failed.
///
/// # Panics
/// As `report` does.
pub fn not_here(id: &str, quantity: &str, why: &str) {
    println!("{id}, {quantity}: not measured, {why}");
    write(&Report { id: id.into(), quantity: quantity.into(), value: None, not_here: Some(why.into()) });
}

fn to_text<S: Serializer>(value: &Option<f64>, to: S) -> Result<S::Ok, S::Error> {
    value.map(|v| v.to_string()).serialize(to)
}

fn from_text<'a, D: Deserializer<'a>>(from: D) -> Result<Option<f64>, D::Error> {
    let text = Option::<String>::deserialize(from)?;
    text.map(|t| t.parse().map_err(serde::de::Error::custom)).transpose()
}

fn write(line: &Report) {
    let Some(path) = std::env::var_os(REPORTS) else { return };
    let mut text = serde_json::to_string(line).expect("a report is plain text and a number");
    text.push('\n');
    // One write for each line, so that tests running side by side can't mix theirs.
    let file = OpenOptions::new().create(true).append(true).open(&path);
    file.and_then(|mut f| f.write_all(text.as_bytes())).expect("the reports file can be written");
}

/// The largest of some measured values. Not a number if one of them isn't or is infinite, or if there are none, because
/// then the measurement failed. `f64::max` would pass over all of that.
pub fn largest(values: impl IntoIterator<Item = f64>) -> f64 {
    choose(values, f64::max)
}

/// The smallest, by the same rule.
pub fn smallest(values: impl IntoIterator<Item = f64>) -> f64 {
    choose(values, f64::min)
}

fn choose(values: impl IntoIterator<Item = f64>, better: fn(f64, f64) -> f64) -> f64 {
    let sound = |value: f64| if value.is_finite() { value } else { f64::NAN };
    let pick = |a: f64, b: f64| if a.is_nan() || b.is_nan() { f64::NAN } else { better(a, b) };
    values.into_iter().map(sound).reduce(pick).unwrap_or(f64::NAN)
}

/// Everything reported in one run.
pub fn read_reports(text: &str) -> Result<Vec<Report>, String> {
    text.lines().map(|line| serde_json::from_str(line).map_err(|e| format!("a report can't be read, {e}: {line}"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_measurement_is_never_the_best_one() {
        assert_eq!((largest([1.0, 3.0, 2.0]), smallest([1.0, 3.0, -2.0])), (3.0, -2.0));
        assert!(smallest([f64::INFINITY, 1.0]).is_nan() && largest([1.0, f64::NEG_INFINITY]).is_nan());
        assert!(largest([]).is_nan() && largest([f64::NAN, 1.0]).is_nan() && smallest([1.0, f64::NAN]).is_nan());
    }

    #[test]
    fn a_report_comes_back_with_the_same_bits() {
        // A plain generator, for numbers that nobody picked.
        let mut state = 1_u64;
        let random = std::iter::repeat_with(|| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            f64::from_bits(state)
        });
        for value in random.filter(|v| v.is_finite()).take(10_000).chain([0.1 + 0.2, -0.0, 5e-324, f64::MAX, 0.151_002_163_278_080_03]) {
            let line = serde_json::to_string(&Report { id: "A".into(), quantity: "q".into(), value: Some(value), not_here: None }).unwrap();
            assert_eq!(read_reports(&line).unwrap()[0].value.unwrap().to_bits(), value.to_bits());
        }
    }
}
