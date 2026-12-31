//! What the tests of the design calculation share: the supplied article and changes to it, how a result is read, the printed tables
//! and seeded drafts. README.md says what a builder has to know.

pub mod article;
pub mod draw;
pub mod result;
pub mod table;

pub const BAR: f64 = 1e5;
pub const MM: f64 = 1e-3;
pub const KN: f64 = 1e3;
