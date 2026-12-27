use alloc::vec;

use helio_ephemeris::Body;
use helio_frames::{FrameId, State};
use helio_math::DVec3;
use helio_world::campaign::Craft;
use sim_orbit::{Bulk, EventKind, Flight};

use super::*;

const PROBE: ObjectId = ObjectId(7);
const SOURCE: SourceId = SourceId(3);
const EAGER: Effort = Effort { passes: u32::MAX, look_ahead: SimDuration(0) };

fn at(seconds: i64) -> SimTime {
    SimTime(0).plus(SimDuration::from_seconds(seconds))
}

/// A star that hardly pulls, and a rock with a sphere of influence far ahead.
fn sky() -> Ephemeris {
    let star = Body::still("star", 1.0, 1.0, None);
    let rock = Body::still("rock", 1.0, 1e6, Some(5e6));
    Ephemeris::at_rest(vec![(star, DVec3::ZERO), (rock, DVec3::new(1e7, 0.0, 0.0))])
}

/// A probe on its way at 1 km/s. With a miss of zero it enters the rock's sphere after 4,000 s and hits it after 8,000 s.
fn start(miss: f64) -> (Runner, Arc<StaticData>) {
    let data = Arc::new(StaticData::new(sky()));
    let bulk = Bulk { mass: 1.0, sunlit_area: 0.0 };
    let first = State { r: DVec3::new(1e6, miss, 0.0), v: DVec3::new(1e3, 0.0, 0.0) };
    let coast = Flight { sky: &data.ephemeris, bulk, targets: &[], held: None }.begin(at(0), FrameId::Barycentric, first);
    let craft = Craft { name: "probe".into(), bulk, targets: vec![], held: None, warned: false, coast };
    let mut world = World::new(at(0), data.hash());
    world.crafts.0.insert(PROBE, craft);
    (Runner::new(world), data)
}

fn hold(at: SimTime, seq: u64, origin: Option<BodyId>) -> Stamped {
    Stamped { at, source: SOURCE, seq, cmd: Command::HoldOrigin { craft: PROBE, origin } }
}

fn kinds(runner: &mut Runner) -> Vec<What> {
    runner.take_history().events.iter().map(|event| event.what).collect()
}

#[test]
fn stops_once_a_minute_before_an_impact() {
    let (mut runner, data) = start(0.0);
    let Progress::Stopped(clock, event) = runner.advance(at(20_000), &data, EAGER) else { panic!("it doesn't stop") };
    // It starts 9,000 km from the center of the rock.
    assert!(event.object == PROBE && event.at.since(at(8000)).seconds().abs() < 0.01);
    assert_eq!(clock, event.at.plus_ticks(-LEAD.0).ceil_to_grid());
    assert!(runner.world().crafts.0.contains_key(&PROBE));
    // From the barycenter outward it is rising, so nothing else happens before it enters.
    assert_eq!(kinds(&mut runner), [What::Flight(EventKind::Enter, BodyId(1))]);
    assert_eq!(runner.advance(at(20_000), &data, EAGER), Progress::Reached(at(20_000)));
    assert_eq!(kinds(&mut runner), [What::Flight(EventKind::Impact, BodyId(1))]);
    assert!(runner.world().crafts.0.is_empty());
    assert_eq!(runner.world().event_count, 2);
}

#[test]
fn a_saved_world_goes_on_like_the_one_that_was_never_saved() {
    let (mut runner, data) = start(3e6);
    for seconds in [10, 3_999, 4_000, 4_001, 9_000] {
        let mut saved = Runner::new(runner.world().clone());
        runner.advance(at(seconds), &data, Effort { look_ahead: SimDuration::from_seconds(5000), ..EAGER });
        saved.advance(at(seconds), &data, EAGER);
        assert_eq!(runner.hash(), saved.hash(), "at {seconds} s");
        let copy = runner.fork();
        assert_eq!(copy.hash(), runner.hash());
    }
}

#[test]
fn little_effort_takes_longer_and_changes_nothing() {
    let (mut whole, data) = start(3e6);
    let (mut short, _) = start(3e6);
    whole.advance(at(12_000), &data, EAGER);
    let mut calls = 0;
    while short.advance(at(12_000), &data, Effort { passes: 1, ..EAGER }) != Progress::Reached(at(12_000)) {
        calls += 1;
    }
    assert!(calls > 3);
    assert_eq!(whole.hash(), short.hash());
    assert_eq!(whole.take_history().events, short.take_history().events);
}

#[test]
fn commands_wait_for_their_time() {
    let (mut runner, data) = start(3e6);
    let rock = Some(BodyId(1));
    assert_eq!(runner.apply(hold(at(0), 0, rock)), Err(Malformed::TooLate));
    assert_eq!(runner.apply(hold(at(9), 1, rock)), Err(Malformed::WrongNumber { expected: 0 }));
    let stranger = Stamped { cmd: Command::HoldOrigin { craft: ObjectId(8), origin: None }, ..hold(at(9), 0, None) };
    assert_eq!(runner.apply(stranger), Err(Malformed::UnknownTarget));
    let before = runner.hash();
    // It rounds up to the grid.
    assert_eq!(runner.apply(hold(at(100).plus_ticks(1), 0, rock)), Ok(()));
    assert_ne!(runner.hash(), before);
    assert_eq!(runner.world().waiting.keys().next().map(|(at, _, _)| *at), Some(at(100).plus_ticks(GRID_TICKS)));
    let origin = |runner: &Runner| runner.world().crafts.0[&PROBE].coast.origin;
    runner.advance(at(100), &data, EAGER);
    assert_eq!(origin(&runner), BodyId(0));
    runner.advance(at(101), &data, EAGER);
    assert_eq!((origin(&runner), runner.world().waiting.len()), (BodyId(1), 0));
    // The path before the command stands: the craft has a new anchor at the time it took hold.
    assert_eq!(runner.world().crafts.0[&PROBE].coast.at, at(100).plus_ticks(GRID_TICKS));
}

/// The second craft is ahead of the first, so its events come first.
#[test]
fn events_of_several_craft_are_told_in_order() {
    let (runner, data) = start(0.0);
    let mut world = runner.world().clone();
    let mut second = world.crafts.0[&PROBE].clone();
    second.coast.state.r.x += 5e5;
    world.crafts.0.insert(ObjectId(PROBE.0 + 1), second);
    let mut runner = Runner::new(world);
    runner.advance(at(4_200), &data, Effort { passes: u32::MAX, look_ahead: SimDuration::from_seconds(10_000) });
    let told = runner.take_history().events;
    assert_eq!(told.iter().map(|event| (event.number, event.object.0)).collect::<Vec<_>>(), [(0, PROBE.0 + 1), (1, PROBE.0)]);
    assert!(told[0].at < told[1].at);
}

#[test]
fn a_command_to_a_craft_that_is_gone_is_refused_when_its_time_comes() {
    let (mut runner, data) = start(0.0);
    runner.apply(hold(at(9000), 0, None)).expect("the craft still exists");
    while runner.advance(at(9001), &data, EAGER) != Progress::Reached(at(9001)) {}
    assert_eq!(kinds(&mut runner).last(), Some(&What::Refused));
}

#[test]
fn a_body_that_does_not_exist_is_refused() {
    let (mut runner, data) = start(3e6);
    runner.apply(hold(at(1), 0, Some(BodyId(2)))).expect("only the sky knows");
    runner.advance(at(2), &data, EAGER);
    assert_eq!(kinds(&mut runner), [What::Refused]);
    assert_eq!(runner.world().crafts.0[&PROBE].held, None);
}

#[test]
fn a_fault_stops_the_clock_one_lead_time_before() {
    let (mut runner, data) = start(3e6);
    // It is found long before, and the clock still goes as far as it can.
    runner.advance(at(1), &data, Effort { look_ahead: SimDuration::from_seconds(3000), ..EAGER });
    let from = runner.ahead.get_mut(&PROBE).expect("it flies").fail_after_these();
    let last = from.plus_ticks(-LEAD.0).floor_to_grid();
    assert!(last > at(2900));
    assert_eq!(runner.advance(at(9000), &data, EAGER), Progress::Fault(last, PROBE));
    assert_eq!(runner.world().clock, last);
    let before = runner.hash();
    assert_eq!(runner.advance(at(9000), &data, EAGER), Progress::Fault(last, PROBE));
    assert_eq!(runner.hash(), before);
}

#[test]
fn a_craft_with_no_numbers_is_a_fault_at_once() {
    let (runner, data) = start(3e6);
    let mut world = runner.world().clone();
    world.crafts.0.get_mut(&PROBE).expect("it flies").coast.state.r.x = f64::NAN;
    let mut runner = Runner::new(world);
    assert_eq!(runner.advance(at(9000), &data, EAGER), Progress::Fault(at(0), PROBE));
}

#[test]
fn another_sky_is_refused() {
    let (mut runner, _) = start(0.0);
    let other = Arc::new(StaticData::new(Ephemeris::at_rest(vec![(Body::still("star", 2.0, 1.0, None), DVec3::ZERO)])));
    assert_eq!(runner.advance(at(1), &other, EAGER), Progress::WrongData);
    assert_eq!(runner.world().clock, at(0));
}
