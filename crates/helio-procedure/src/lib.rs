//! Procedures: one text in two views, a compiler and a small machine that runs it (docs/tech/05).
//!
//! A run knows its vehicle or stand only through a [`Host`], which `helio-sched` implements. So it can't read the truth.
#![no_std]
extern crate alloc;

mod check;
mod hand;
mod machine;
mod sentence;
mod tree;

pub use check::{Channels, Checked, Kind, Module, Of, Problem, check};
pub use hand::Hands;
pub use machine::{Answer, Answered, BUDGET, Cause, Ended, Host, RESERVED, Run, State};
pub use sentence::{Field, Limit, Row, fields, limits, sentences};
pub use tree::{Aim, Bound, Branch, Declaration, For, GateAnswers, Line, Procedure, RunsOn, Steer, Step, read, written};
