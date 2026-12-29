//! TST-14: a failing check that has passed blocks a merge, a failing target doesn't, and a target that passes becomes
//! passing.

mod conform;
mod parts;
mod rowless;
mod settle;
mod shared;

use conformance_register::report;
use conformance_rules::{Cases, ready};

#[test]
fn a_check_that_has_passed_may_not_fail() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["conform"]);
    conform::add(&mut cases);
    let tally = cases.run_in_turn(&conform::repository().expect("the workspace can be planted"));
    report("TST-14", "failures of passing checks that block nothing", f64::from(tally.let_through));
    report("TST-14", "copies blocked though no passing check failed", f64::from(tally.refused));
}

#[test]
fn a_target_that_passed_becomes_passing_and_nothing_else_does() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["settle"]);
    settle::add(&mut cases);
    let tally = cases.run(&settle::repository().expect("the register can be planted"));
    report("TST-14", "states set that no machine earned", f64::from(tally.let_through));
    report("TST-14", "targets that passed and stayed targets", f64::from(tally.refused));
}
