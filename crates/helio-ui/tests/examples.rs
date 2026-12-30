//! The example recordings say what the core would say, so that whoever builds against them meets nothing that will never come.

use helio_command::Refusal;
use helio_view_example::{Recording, STAND};

#[test]
fn a_control_is_refused_for_reasons_that_the_core_has() {
    let known = |key: &str| Refusal::ALL.iter().any(|why| key.strip_prefix("refused.") == Some(why.id()));
    for recording in Recording::ALL {
        let times = recording.times();
        let moments = [times.begins, times.gate_opens, times.go, 0.0, times.flame_ends, times.test_ends - 1.0, times.last_picture];
        for given in moments.map(|t| recording.at(t)).into_iter().chain([recording.before_the_count()]) {
            let console = given.view.console(STAND).expect("there is one Console");
            let why = console.controls.iter().filter_map(|control| control.refused.as_ref()).chain(&console.steps.no_stop);
            for phrase in why {
                assert!(known(&phrase.key), "{}", phrase.key);
            }
        }
    }
}

/// The table of docs/design/procedures/04, section 4.2.
#[test]
fn the_stand_is_locked_without_a_test_and_the_start_before_the_go() {
    let first = Recording::FirstFiring;
    let refused = |given: helio_view::Given| {
        let console = given.view.console(STAND).expect("there is one Console");
        let all = console.controls.iter().filter_map(|control| Some((control.channel.to_string(), control.refused.clone()?.key)));
        (all.collect::<Vec<_>>(), console.controls.len())
    };
    let locked = |(all, controls): (Vec<(String, String)>, usize)| all.len() == controls && all.iter().all(|(_, key)| key == "refused.stand-locked");
    assert!(locked(refused(first.before_the_count())));
    assert!(locked(refused(first.at(first.times().test_ends))));
    let start = ("engine.start".to_owned(), "refused.before-the-go".to_owned());
    assert_eq!(refused(first.at(first.times().go - 1.0)).0, [start]);
    assert_eq!(refused(first.at(first.times().go)).0, []);
}
