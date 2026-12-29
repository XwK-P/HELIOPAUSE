//! TST-02: the register holds every check, and no test holds a limit.

mod cells;
mod compared;
mod full;
mod ids;
mod limits;
mod rows;
mod words;

use conformance_register::report;
use conformance_rules::{Among, Cases, lab, ready};

#[test]
fn the_register_and_the_tests_agree_with_the_documents() {
    if !ready() {
        return;
    }
    let base = lab::repository();
    let mut in_tests = Cases::new(&["limits"]);
    limits::add(&mut in_tests);
    full::add_reports(&mut in_tests);
    let mut tally = in_tests.run(&base);

    base.becomes_main().expect("Git can hold the honest repository");
    let mut in_register = Cases::new(&["register"]).among(Among::Register);
    ids::add(&mut in_register);
    rows::add(&mut in_register);
    words::add(&mut in_register);
    cells::add(&mut in_register);
    compared::add(&mut in_register);
    full::add(&mut in_register);
    tally += in_register.run(&base);

    report("TST-02", "planted faults let through", f64::from(tally.let_through));
    report("TST-02", "honest copies refused", f64::from(tally.refused));
}
