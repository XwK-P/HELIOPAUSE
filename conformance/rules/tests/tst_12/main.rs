//! TST-12: libraries have a license we allow, an exact version, a decision record and no known vulnerability.

mod advisories;
mod libraries;
mod server;

use conformance_register::report;
use conformance_rules::{Cases, ready};

#[test]
fn a_library_that_breaks_a_rule_fails_the_build() {
    if !ready() {
        return;
    }
    let mut on_paper = Cases::new(&["libraries"]);
    libraries::add(&mut on_paper);
    let mut tally = on_paper.run(&libraries::repository().expect("Cargo can read the honest workspace"));

    let mut known = Cases::new(&["advisories"]);
    advisories::add(&mut known);
    tally += known.run(&advisories::repository().expect("the honest Cargo.lock can be planted"));

    report("TST-12", "planted faults let through", f64::from(tally.let_through));
    report("TST-12", "honest copies refused", f64::from(tally.refused));
}
