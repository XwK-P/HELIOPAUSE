//! How a test hands over what it measured.

use std::fs::OpenOptions;
use std::io::Write;

use serde::{Deserialize, Serialize};

/// Names the file that `cargo xtask conform` collects reports in.
pub const REPORTS: &str = "CONFORMANCE_REPORTS";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Report {
    pub id: String,
    pub quantity: String,
    /// None stands for a value that is not a finite number, which JSON can't hold.
    pub value: Option<f64>,
}

/// Reports one measured quantity of one check. Whether it is good enough is decided by the register, not here.
///
/// # Panics
/// If the report can't be written, because a lost report must not look like a finished test.
pub fn report(id: &str, quantity: &str, value: f64) {
    println!("{id}, {quantity}: {value}");
    let Some(path) = std::env::var_os(REPORTS) else { return };
    let line = Report { id: id.into(), quantity: quantity.into(), value: Some(value).filter(|v| v.is_finite()) };
    let mut text = serde_json::to_string(&line).expect("a report is plain text and a number");
    text.push('\n');
    // One write for each line, so that tests running side by side can't mix theirs.
    let file = OpenOptions::new().create(true).append(true).open(&path);
    file.and_then(|mut f| f.write_all(text.as_bytes())).expect("the reports file can be written");
}

/// Everything reported in one run.
pub fn read_reports(text: &str) -> Result<Vec<Report>, String> {
    text.lines().map(|line| serde_json::from_str(line).map_err(|e| format!("a report can't be read, {e}: {line}"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_comes_back_with_the_same_bits() {
        for value in [0.1 + 0.2, -0.0, 5e-324, f64::MAX] {
            let line = serde_json::to_string(&Report { id: "A".into(), quantity: "q".into(), value: Some(value) }).unwrap();
            assert_eq!(read_reports(&line).unwrap()[0].value.unwrap().to_bits(), value.to_bits());
        }
    }
}
