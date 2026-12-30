//! The closed lists agree with themselves. That they agree with the documents is the business of REC-01.

use std::collections::BTreeSet;

use helio_record::{Condition, Event, EventId, Kind, Link, LinkKind, Name, NameKind, Names, ObjectId, Quantity, What, may_cause, refused};
use helio_time::SimTime;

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

#[test]
fn a_state_is_ended_only_by_a_row_of_its_own() {
    let (one, other) = (ObjectId::default(), ObjectId(7));
    let row = |id: u64, what, object, quantity| Event { quantity, ..Event::new(EventId(id), SimTime(id as i64), object, what) };
    let speed = Some(Quantity::PUMP_SPEED);
    let began = row(1, What::EngineLimitPassed, one, speed);
    let link = Link::new(began.id, LinkKind::Ends);
    let ended = |what, object, quantity| refused(&link, &began, &row(2, what, object, quantity)).is_none();
    assert!(ended(What::EngineLimitBackWithin, one, speed));
    assert!(!ended(What::EngineLimitBackWithin, other, speed));
    assert!(!ended(What::EngineLimitBackWithin, one, Some(Quantity::THROAT_WALL)));
    assert!(!ended(What::EngineStoppedOrdered, one, speed));
}

/// Two engines burn. The stop of one ends its own run, and a pump that breaks ends only the ringing beside it.
#[test]
fn a_row_of_another_type_ends_a_state_of_its_own_unit() {
    let (one, other) = (ObjectId::default(), ObjectId(7));
    let row = |id: u64, object, what| Event::new(EventId(id), SimTime(id as i64), object, what);
    for (began, ends) in [(What::EngineStartedLit, What::EngineStoppedOrdered), (What::PartFailedFailed, What::GroundWorkRepaired)] {
        let began = row(1, one, began);
        let link = Link::new(began.id, LinkKind::Ends);
        assert_eq!(refused(&link, &began, &row(2, one, ends)), None);
        assert_eq!(refused(&link, &began, &row(2, other, ends)), Some("it ends a state of something else"));
    }
}

/// Nobody has worked out what such a touch does, so nothing may be laid at its door.
#[test]
fn a_touch_without_a_model_causes_nothing() {
    let row = |id: u64, what| Event::new(EventId(id), SimTime(id as i64), ObjectId::default(), what);
    let broken = row(2, What::ALL.iter().copied().find(|what| what.kind() == Kind::LoadOverStrength).expect("there is one"));
    for (touch, may) in [(What::ContactStruck, true), (What::ContactStruckUnmodeled, false), (What::ContactRestedUnmodeled, false)] {
        let touched = row(1, touch);
        assert_eq!(refused(&Link::new(touched.id, LinkKind::Caused), &touched, &broken).is_none(), may, "{touch:?}");
    }
}
