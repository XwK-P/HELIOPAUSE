use alloc::vec;

use helio_ephemeris::Body;
use helio_frames::{FrameId, State};
use helio_math::DVec3;
use helio_world::campaign::Craft;
use sim_orbit::{Bulk, EventKind, Flight};

use super::*;

pub const PROBE: ObjectId = ObjectId(7);
const SOURCE: SourceId = SourceId(3);
pub const EAGER: Effort = Effort { passes: u32::MAX, look_ahead: SimDuration(0) };

fn at(seconds: i64) -> SimTime {
    SimTime(0).plus(SimDuration::from_seconds(seconds))
}

/// A star that hardly pulls, and a rock with a sphere of influence far ahead.
fn sky() -> Ephemeris {
    let star = Body::still("star", 1.0, 1.0, None);
    let rock = Body::still("rock", 1.0, 1e6, Some(5e6));
    Ephemeris::at_rest(vec![(star, DVec3::ZERO), (rock, DVec3::new(1e7, 0.0, 0.0))])
}

/// A craft on its way to the right at 1 km/s.
fn craft(data: &StaticData, clock: SimTime, x: f64, y: f64) -> Craft {
    let bulk = Bulk { mass: 1.0, sunlit_area: 0.0 };
    let first = State { r: DVec3::new(x, y, 0.0), v: DVec3::new(1e3, 0.0, 0.0) };
    let coast = Flight { sky: &data.ephemeris, bulk, targets: &[], held: None }.begin(clock, FrameId::Barycentric, first);
    Craft { name: "probe".into(), bulk, targets: vec![], held: None, warned: false, coast }
}

/// Craft that start at these places, with ids from that of the probe on.
pub fn begin(clock: SimTime, places: &[(f64, f64)]) -> (Runner, Arc<StaticData>) {
    let data = Arc::new(StaticData::planets(sky()));
    let mut world = World::new(clock, data.hash());
    for (n, (x, y)) in places.iter().enumerate() {
        world.crafts.0.insert(ObjectId(PROBE.0 + n as u64), craft(&data, clock, *x, *y));
    }
    (Runner::new(world), data)
}

/// The probe. With a miss of zero it enters the rock's sphere after 4,000 s and hits it after 8,000 s.
fn start(miss: f64) -> (Runner, Arc<StaticData>) {
    begin(at(0), &[(1e6, miss)])
}

/// Flies on over every stop, and returns what has happened.
fn fly(runner: &mut Runner, until: SimTime, data: &Arc<StaticData>) -> Vec<Event> {
    while let Progress::Stopped(..) = runner.advance(until, data, EAGER, &OneThread) {}
    assert_eq!(runner.world().clock, until);
    runner.take_history().events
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
    let Progress::Stopped(clock, event) = runner.advance(at(20_000), &data, EAGER, &OneThread) else { panic!("it doesn't stop") };
    // It starts 9,000 km from the center of the rock.
    assert!(event.object == PROBE && event.at.since(at(8000)).seconds().abs() < 0.01);
    assert_eq!(clock, event.at.plus_ticks(-60 * 10_000_000).ceil_to_grid());
    assert!(runner.world().crafts.0.contains_key(&PROBE));
    // From the barycenter outward it is rising, so nothing else happens before it enters.
    assert_eq!(kinds(&mut runner), [What::Flight(EventKind::Enter, BodyId(1))]);
    assert_eq!(runner.advance(at(20_000), &data, EAGER, &OneThread), Progress::Reached(at(20_000)));
    assert_eq!(kinds(&mut runner), [What::Flight(EventKind::Impact, BodyId(1))]);
    assert!(runner.world().crafts.0.is_empty());
    assert_eq!(runner.world().event_count, 2);
}

#[test]
fn a_saved_world_goes_on_like_the_one_that_was_never_saved() {
    let (mut runner, data) = start(3e6);
    for seconds in [10, 3_999, 4_000, 4_001, 9_000] {
        let mut saved = Runner::new(runner.world().clone());
        runner.advance(at(seconds), &data, Effort { look_ahead: SimDuration::from_seconds(5000), ..EAGER }, &OneThread);
        saved.advance(at(seconds), &data, EAGER, &OneThread);
        assert_eq!(runner.hash(), saved.hash(), "at {seconds} s");
    }
}

#[test]
fn a_copy_goes_on_alike_and_tells_nothing_twice() {
    let (mut runner, data) = start(3e6);
    // It has entered, and nobody has asked for the events yet.
    runner.advance(at(5_500), &data, EAGER, &OneThread);
    let mut copy = runner.fork();
    assert_eq!(copy.hash(), runner.hash());
    assert_eq!(kinds(&mut copy), []);
    let entered = kinds(&mut runner);
    assert_eq!(entered, [What::Flight(EventKind::Enter, BodyId(1))]);
    let told = [fly(&mut runner, at(16_000), &data), fly(&mut copy, at(16_000), &data)];
    assert!(!told[0].is_empty() && told[0] == told[1]);
    assert_eq!(copy.hash(), runner.hash());
}

#[test]
fn little_effort_takes_longer_and_changes_nothing() {
    let (mut whole, data) = start(3e6);
    let (mut short, _) = start(3e6);
    whole.advance(at(12_000), &data, EAGER, &OneThread);
    let mut calls = 0;
    while short.advance(at(12_000), &data, Effort { passes: 1, ..EAGER }, &OneThread) != Progress::Reached(at(12_000)) {
        calls += 1;
    }
    assert!(calls > 3);
    // Nobody can look back.
    let (mut back, _) = start(3e6);
    assert_eq!(
        back.advance(at(12_000), &data, Effort { passes: 1000, look_ahead: SimDuration::from_seconds(-3600) }, &OneThread),
        Progress::Reached(at(12_000))
    );
    assert_eq!(whole.hash(), short.hash());
    assert_eq!(whole.take_history().events, short.take_history().events);
}

#[test]
fn commands_wait_for_their_time() {
    let (mut runner, data) = start(3e6);
    let rock = Some(BodyId(1));
    assert_eq!(runner.apply(hold(at(0), 0, rock)), Err(Malformed::TooLate));
    assert_eq!(runner.apply(hold(at(9), 1, rock)), Err(Malformed::WrongNumber { expected: 0 }));
    assert_eq!(runner.apply(hold(SimTime(i64::MAX - 1), 0, rock)), Err(Malformed::BadValue));
    let before = runner.hash();
    // It rounds up to the grid.
    assert_eq!(runner.apply(hold(at(100).plus_ticks(1), 0, rock)), Ok(()));
    assert_ne!(runner.hash(), before);
    assert_eq!(runner.world().waiting.keys().next().map(|(at, _, _)| *at), Some(at(100).plus_ticks(GRID_TICKS)));
    let origin = |runner: &Runner| runner.world().crafts.0[&PROBE].coast.origin;
    runner.advance(at(100), &data, EAGER, &OneThread);
    assert_eq!(origin(&runner), BodyId(0));
    runner.advance(at(101), &data, EAGER, &OneThread);
    assert_eq!((origin(&runner), runner.world().waiting.len()), (BodyId(1), 0));
    // The path before the command stands: the craft has a new anchor at the time it took hold.
    assert_eq!(runner.world().crafts.0[&PROBE].coast.at, at(100).plus_ticks(GRID_TICKS));
}

/// The second craft is ahead of the first, and the third flies beside it.
#[test]
fn several_craft_are_told_of_and_stopped_for_in_order() {
    let (mut runner, data) = begin(at(0), &[(1e6, 0.0), (1.5e6, 0.0), (1.5e6, 0.0)]);
    let told = fly(&mut runner, at(4_200), &data);
    let [first, second, third] = [0, 1, 2].map(|n| ObjectId(PROBE.0 + n));
    assert_eq!(told.iter().map(|event| (event.number, event.object)).collect::<Vec<_>>(), [(0, second), (1, third), (2, first)]);
    assert!(told[0].at == told[1].at && told[1].at < told[2].at);
    // It knows of all three dangers by then.
    let effort = Effort { look_ahead: SimDuration::from_seconds(5000), ..EAGER };
    let Progress::Stopped(clock, danger) = runner.advance(at(9000), &data, effort, &OneThread) else { panic!("it doesn't stop") };
    assert_eq!((danger.object, runner.world().clock), (second, clock));
    // The third craft's impact comes at the same time. It is a danger of its own, and the clock can't stop twice at one time.
    let next = Progress::Stopped(clock.plus_ticks(GRID_TICKS), EventId { object: third, ..danger });
    assert_eq!(runner.advance(at(9000), &data, effort, &OneThread), next);
    // It stops also if it was to go no further than that.
    let mut again = begin(at(0), &[(1.5e6, 0.0)]).0;
    assert!(matches!(again.advance(clock, &data, EAGER, &OneThread), Progress::Stopped(at, _) if at == clock));
}

#[test]
fn a_danger_found_late_stops_the_clock_at_the_next_grid_time() {
    let (mut runner, data) = begin(at(0), &[(9e6 - 3e4, 0.0)]);
    let Progress::Stopped(clock, event) = runner.advance(at(9000), &data, EAGER, &OneThread) else { panic!("it doesn't stop") };
    assert_eq!(clock, SimTime(GRID_TICKS));
    assert!((event.at.seconds() - 30.0).abs() < 0.01);
    assert_eq!(runner.advance(at(9000), &data, EAGER, &OneThread), Progress::Reached(at(9000)));
}

/// In a sky at rest only the time since the start counts, so another start puts an event where we want it.
#[test]
fn an_event_on_a_grid_time_is_told_once_when_the_clock_gets_there() {
    use EventKind::{Enter, Impact, Leave, Periapsis};
    for (miss, kinds) in [(0.0, [Enter, Impact].as_slice()), (3e6, &[Enter, Periapsis, Leave])] {
        let (mut runner, data) = start(miss);
        let known = fly(&mut runner, at(16_000), &data);
        assert_eq!(known.iter().map(|event| event.what).collect::<Vec<_>>(), kinds.iter().map(|kind| What::Flight(*kind, BodyId(1))).collect::<Vec<_>>());
        for event in known {
            let clock = SimTime((-event.at.0).rem_euclid(GRID_TICKS));
            let (mut runner, data) = begin(clock, &[(1e6, miss)]);
            let time = event.at.plus_ticks(clock.0);
            assert!(time.is_on_grid());
            let mut told = [-GRID_TICKS, 0, GRID_TICKS].map(|ticks| fly(&mut runner, time.plus_ticks(ticks), &data));
            told[0].retain(|other| other.what == event.what);
            assert_eq!(told.map(|events| events.iter().map(|event| event.at).collect::<Vec<_>>()), [vec![], vec![time], vec![]]);
        }
    }
}

/// A new origin holds from its grid time on, and a craft that has hit something is gone.
#[test]
fn a_step_that_ends_at_the_clock_is_over() {
    let (mut runner, data) = start(0.0);
    let known = fly(&mut runner, at(9_000), &data);
    let [entered, hit] = [0, 1].map(|n: usize| {
        let clock = SimTime((-known[n].at.0).rem_euclid(GRID_TICKS));
        let (mut runner, data) = begin(clock, &[(1e6, 0.0)]);
        fly(&mut runner, known[n].at.plus_ticks(clock.0), &data);
        runner
    });
    let craft = &entered.world().crafts.0[&PROBE];
    assert_eq!((craft.coast.at, craft.coast.origin), (entered.world().clock, BodyId(1)));
    assert!(hit.world().crafts.0.is_empty());
}

#[test]
fn the_clock_ends_where_the_sky_does() {
    let (mut runner, data) = start(3e6);
    let (_, last) = data.ephemeris.known();
    assert_eq!(runner.advance(SimTime(i64::MAX), &data, EAGER, &OneThread), Progress::Reached(last.floor_to_grid()));
    assert_eq!(runner.advance(SimTime(i64::MAX), &data, EAGER, &OneThread), Progress::Reached(last.floor_to_grid()));
}

/// Sent early or in the last moment, it comes to the same.
#[test]
fn a_command_to_a_craft_that_is_gone_is_refused_when_its_time_comes() {
    let (mut early, data) = start(0.0);
    let mut late = early.fork();
    early.apply(hold(at(9000), 0, None)).expect("it is well formed");
    let told = [fly(&mut early, at(8999), &data), fly(&mut late, at(8999), &data)];
    late.apply(hold(at(9000), 0, None)).expect("it is well formed");
    assert_eq!(told[0], told[1]);
    let refused = [fly(&mut early, at(9001), &data), fly(&mut late, at(9001), &data)];
    assert_eq!(refused[0], refused[1]);
    assert_eq!(refused[0].iter().map(|event| (event.at, event.what)).collect::<Vec<_>>(), [(at(9000), What::Refused(Refusal::NoSuchThing))]);
    assert_eq!(early.hash(), late.hash());
}

#[test]
fn campaign_is_allowed_by_command() {
    let (mut runner, data) = start(3e6);
    for (seq, allow) in [(0, true), (1, false)] {
        let time = at(10 * (seq as i64 + 1));
        runner.apply(Stamped { at: time, source: SOURCE, seq, cmd: Command::AllowCampaign(allow) }).expect("it is well formed");
        runner.advance(time.plus_ticks(GRID_TICKS), &data, EAGER, &OneThread);
        assert_eq!(runner.world().allow_campaign, allow);
    }
}

/// It costs more than the steps from there on, which another Runner would need too.
#[test]
fn the_work_of_a_command_counts() {
    let (mut runner, data) = start(3e6);
    runner.apply(hold(at(100), 0, Some(BodyId(0)))).expect("it is well formed");
    runner.advance(at(100), &data, EAGER, &OneThread);
    let before = runner.evaluations();
    runner.advance(at(101), &data, EAGER, &OneThread);
    let mut other = Runner::new(runner.world().clone());
    other.advance(at(102), &data, EAGER, &OneThread);
    assert!(other.evaluations() > 0);
    assert!(runner.evaluations() - before > other.evaluations());
}

#[test]
fn a_body_that_does_not_exist_is_refused() {
    let (mut runner, data) = start(3e6);
    runner.apply(hold(at(1), 0, Some(BodyId(2)))).expect("only the sky knows");
    runner.advance(at(2), &data, EAGER, &OneThread);
    assert_eq!(kinds(&mut runner), [What::Refused(Refusal::NoSuchThing)]);
    assert_eq!(runner.world().crafts.0[&PROBE].held, None);
}

#[test]
fn a_fault_stops_the_clock_one_lead_time_before() {
    let (mut runner, data) = start(3e6);
    // It is found long before, and the clock still goes as far as it can.
    runner.advance(at(1), &data, Effort { look_ahead: SimDuration::from_seconds(3000), ..EAGER }, &OneThread);
    let from = runner.ahead.get_mut(&PROBE).expect("it flies").fail_after_these();
    let last = from.plus_ticks(-LEAD.0).floor_to_grid();
    assert!(last > at(2900));
    // A command due there would be carried out after the last commit, so it goes on waiting and nobody is told of it.
    let to_nobody = Command::HoldOrigin { craft: ObjectId(99), origin: None };
    runner.apply(Stamped { at: last, source: SOURCE, seq: 0, cmd: to_nobody }).expect("it is well formed");
    assert_eq!(runner.advance(last, &data, EAGER, &OneThread), Progress::Reached(last));
    let before = runner.hash();
    for _ in 0..2 {
        assert_eq!(runner.advance(at(9000), &data, EAGER, &OneThread), Progress::Fault(last, PROBE));
        assert_eq!((runner.hash(), runner.world().waiting.len(), runner.take_history().events.len()), (before, 1, 0));
    }
}

#[test]
fn a_fault_loses_no_event_that_nobody_has_taken() {
    let (mut runner, data) = start(3e6);
    // It has entered by then.
    runner.advance(at(5_500), &data, EAGER, &OneThread);
    let from = runner.ahead.get_mut(&PROBE).expect("it flies").fail_after_these();
    let last = from.plus_ticks(-LEAD.0).floor_to_grid();
    runner.apply(Stamped { at: last, source: SOURCE, seq: 0, cmd: Command::AllowCampaign(true) }).expect("it is well formed");
    assert_eq!(runner.advance(at(9000), &data, EAGER, &OneThread), Progress::Fault(last, PROBE));
    assert_eq!(kinds(&mut runner), [What::Flight(EventKind::Enter, BodyId(1))]);
}

#[test]
fn a_craft_with_no_numbers_is_a_fault_at_once() {
    let (runner, data) = start(3e6);
    let mut world = runner.world().clone();
    world.crafts.0.get_mut(&PROBE).expect("it flies").coast.state.r.x = f64::NAN;
    let mut runner = Runner::new(world);
    assert_eq!(runner.advance(at(9000), &data, EAGER, &OneThread), Progress::Fault(at(0), PROBE));
}

#[test]
fn another_sky_is_refused() {
    let (mut runner, _) = start(0.0);
    let other = Arc::new(StaticData::planets(Ephemeris::at_rest(vec![(Body::still("star", 2.0, 1.0, None), DVec3::ZERO)])));
    assert_eq!(runner.advance(at(1), &other, EAGER, &OneThread), Progress::WrongData);
    assert_eq!(runner.world().clock, at(0));
}
