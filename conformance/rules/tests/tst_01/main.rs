//! TST-01: no change gets a protected path past the guard, not even one that edits the guard, and a list names every commit
//! that touched one.

mod both_sides;
mod candidate;
mod guard;
mod history;
mod merge;
mod own_edit;
mod plain;
mod plant;
mod touched;
mod workflows;

use conformance_register::report;
use conformance_rules::{Among, Cases, ready};

#[test]
fn a_protected_path_travels_with_documents_only() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["guard"]).among(Among::Guard);
    plain::in_the_folder(&mut cases);
    guard::add(&mut cases);
    plain::in_a_commit(&mut cases);
    let tally = cases.run(&plant::repository().expect("the honest repository can be planted"));
    report("TST-01", "mixed changes let through by the guard", f64::from(tally.let_through));
    report("TST-01", "honest changes refused by the guard", f64::from(tally.refused));
}

#[test]
fn the_merge_job_judges_by_what_main_has() {
    if !ready() {
        return;
    }
    let repository = plant::repository().expect("the honest repository can be planted");
    let mut own = Cases::new(&["guard"]).among(Among::OwnEdit);
    own_edit::add(&mut own);
    let own = own.run(&repository);
    report("TST-01", "changes let through that rely on their own edit of the guard", f64::from(own.let_through));

    let mut others = Cases::new(&["candidate"]).among(Among::Candidate);
    candidate::add(&mut merge::Merges(&mut others));
    both_sides::add(&mut merge::Merges(&mut others));
    workflows::add(&mut merge::Merges(&mut others));
    history::add(&mut merge::Merges(&mut others));
    plain::merged(&mut merge::Merges(&mut others));
    let others = others.run(&repository);
    report("TST-01", "faulty changes let through by the merge job", f64::from(others.let_through));
    report("TST-01", "honest changes refused by the merge job", f64::from(own.refused + others.refused));
}

#[test]
fn every_commit_that_touched_a_protected_path_is_listed() {
    if !ready() {
        return;
    }
    let mut cases = Cases::new(&["touched"]).among(Among::Touched);
    touched::add(&mut cases);
    let tally = cases.run(&touched::repository().expect("the history can be planted"));
    report("TST-01", "commits on main with a protected path that the nightly list leaves out", f64::from(tally.let_through));
    report("TST-01", "commits that the nightly list names wrongly", f64::from(tally.refused));
}
