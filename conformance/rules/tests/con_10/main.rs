//! CON-10: what the license ledger stops.

mod entry;
mod files;
mod names;
mod terms;

use conformance_register::report;
use conformance_rules::{Cases, ready};

#[test]
fn nothing_ships_without_terms_we_can_keep() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["licenses"]);
    files::add(&mut cases);
    terms::add(&mut cases);
    names::add(&mut cases);
    let tally = cases.run(&entry::repository().expect("the honest repository can be planted"));
    report("CON-10", "planted faults let through", f64::from(tally.let_through));
    report("CON-10", "honest copies refused", f64::from(tally.refused));
}
