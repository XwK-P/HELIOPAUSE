//! The closed lists agree with themselves. That they agree with the documents is the business of REC-01.

use std::collections::BTreeSet;

use helio_record::{Condition, Kind, LinkKind, Name, NameKind, Names, Quantity, What, may_cause};

/// Two with the same name could not be told apart in a file.
fn all_differ<'a>(ids: impl Iterator<Item = &'a str>) {
    let mut met = BTreeSet::new();
    for id in ids {
        assert!(!id.is_empty() && met.insert(id), "{id} is there twice");
    }
}

#[test]
fn no_name_stands_for_two_things() {
    all_differ(Kind::ALL.iter().map(|kind| kind.id()));
    all_differ(LinkKind::ALL.iter().map(|kind| kind.id()));
    all_differ(Quantity::ALL.iter().map(|quantity| quantity.id()));
    all_differ(Condition::ALL.iter().map(|condition| condition.id()));
    let whats: BTreeSet<_> = What::ALL.iter().map(|what| (what.kind(), what.word_id())).collect();
    assert_eq!(whats.len(), What::ALL.len());
}

#[test]
fn types_are_counted_from_one_without_a_gap() {
    for (place, kind) in Kind::ALL.iter().enumerate() {
        assert_eq!(*kind as usize, place + 1, "{}", kind.id());
    }
}

#[test]
fn weather_has_no_cause_and_everything_else_has_one() {
    for child in Kind::ALL {
        let caused = Kind::ALL.iter().any(|parent| may_cause(*parent, *child));
        assert_eq!(caused, !matches!(child, Kind::Weather | Kind::SpaceWeather), "{}", child.id());
        assert!(*child == Kind::Observation || !may_cause(Kind::Observation, *child) || leads_to_a_choice(*child), "{}", child.id());
    }
}

/// What somebody has seen changes what they do and nothing else.
fn leads_to_a_choice(child: Kind) -> bool {
    matches!(child, Kind::Command | Kind::Gate | Kind::Abort | Kind::Decision | Kind::Person | Kind::GroundWork)
}

#[test]
fn a_name_keeps_its_number() {
    let mut names = Names::default();
    let (tank, valve) = (Name::new(NameKind::Part, "tank"), Name::new(NameKind::Part, "valve"));
    let first = names.number(tank.clone());
    let second = names.number(valve.clone());
    assert_eq!((names.number(tank.clone()), names.number(valve)), (first, second));
    assert_eq!(names.name(first), Some(&tank));
    // The same word for something else is another name.
    assert_eq!(names.find(&Name::new(NameKind::Channel, "tank")), None);
    let again: Names = names.all().iter().cloned().collect();
    assert_eq!(again.all(), names.all());
}
