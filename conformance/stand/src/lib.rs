//! What the tests of the Stand's core share. README.md says what the program must do to pass them.
//!
//! A test takes what it expects from the documents themselves, so a cell that changes there reaches the test without a change
//! here. The game's own code is only asked, never used to work out what it should have answered.

pub mod anew;
pub mod doc;
pub mod found;
pub mod measure;
pub mod pack;
pub mod words;
