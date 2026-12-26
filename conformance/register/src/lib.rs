//! The register of checks: what a row says, how a measured value is judged by it, and how a test reports one.
//! README.md in this folder is the full description.

mod judge;
mod report;
mod row;

pub use judge::{Verdict, judge};
pub use report::{REPORTS, Report, largest, not_here, read_reports, report, smallest};
pub use row::{Limit, Row, State, Venue, rows};
