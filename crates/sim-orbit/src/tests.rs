use alloc::vec::Vec;

use helio_ephemeris::{Body, Ephemeris, FIRST, LAST};
use helio_frames::{BodyId, FrameId, State};
use helio_math::{DVec3, sqrt};
use helio_time::{GRID_TICKS, SimDuration, SimTime, TICKS_PER_DAY};

use crate::field::Field;
use crate::{Bulk, Coast, Event, EventKind, Flight, Leg};

const PLANETS: &[u8] = include_bytes!("../../helio-ephemeris/tables/planets.bin");
/// 26 November 2022.
const START: SimTime = SimTime(7_226_928_000_000_000);
const CRAFT: Bulk = Bulk { mass: 1000.0, sunlit_area: 10.0 };
const DAY: i64 = TICKS_PER_DAY;

fn real_sky() -> Ephemeris {
    Ephemeris::from_file(PLANETS).expect("the table can be read")
}

fn body(sky: &Ephemeris, name: &str) -> BodyId {
    sky.find(name).expect("the body exists")
}

fn flight(sky: &Ephemeris) -> Flight<'_> {
    Flight { sky, bulk: CRAFT, targets: &[], held: None }
}

fn state(r: [f64; 3], v: [f64; 3]) -> State {
    State { r: r.into(), v: v.into() }
}

/// Every step from a start on, each with the craft at its anchor, up to a time or an impact.
fn legs(flight: &Flight, first: Coast, until: SimTime) -> Vec<(Coast, Leg)> {
    let (mut craft, mut all) = (first, Vec::new());
    while craft.at < until
        && let Some(leg) = flight.leg(&craft, &mut 0)
    {
        let after = leg.after.clone();
        all.push((craft.clone(), leg));
        let Some(after) = after else { break };
        craft = after;
    }
    all
}

fn events(legs: &[(Coast, Leg)]) -> Vec<Event> {
    legs.iter().flat_map(|(_, leg)| leg.events.clone()).collect()
}

/// Around the Moon outside its sphere of influence, from the Earth.
const FAR_LUNAR_ORBIT: State = State {
    r: DVec3::new(1.003724939475734e8, -3.332745911178341e8, -1.789587298379947e8),
    v: DVec3::new(992.2304018289555, -34.83983008331119, -87.6603113203955),
};

#[test]
fn a_step_ends_at_every_joint_of_its_origin() {
    let sky = real_sky();
    let moon = body(&sky, "moon");
    let flight = Flight { held: Some(moon), ..flight(&sky) };
    let first = flight.begin(START, FrameId::Body(body(&sky, "earth")), FAR_LUNAR_ORBIT);
    let all = legs(&flight, first, START.plus_ticks(20 * DAY));
    let mut joints = 0;
    for (craft, leg) in &all {
        let joint = sky.next_joint(moon, FrameId::Barycentric, craft.at).expect("the Moon moves");
        assert!(leg.until <= joint);
        if leg.until < joint {
            continue;
        }
        joints += 1;
        // The body jumps, and the craft's numbers with it the other way. So the craft stays where it was.
        let after = leg.after.as_ref().expect("the flight goes on");
        let before = leg.path.at(joint) + sky.state(moon, FrameId::Barycentric, joint.plus_ticks(-1).into());
        let on = after.state + sky.state(moon, FrameId::Barycentric, joint.into());
        let moved = on - before;
        let in_a_tick = before.v * 1e-7;
        assert!((moved.r - in_a_tick).length() < 1e-3, "the craft jumped by {} m", (moved.r - in_a_tick).length());
        // That jump is smaller than what is left of a place from the barycenter, so it is compared by itself.
        let (change, jump) = (after.state - leg.path.at(joint), sky.jump(moon, craft.at, joint).by);
        assert!(jump != State::default() && (change - jump).r.length() < 1e-6 && (change - jump).v.length() < 1e-12, "{change:?} {jump:?}");
        // Asked at the joint, the leg says the same as the craft after it.
        let asked = leg.seen_from(&sky, FrameId::Body(moon), joint) - after.state;
        assert!(asked.r.length() < 1e-6 && asked.v.length() < 1e-12, "{asked:?}");
        let pace = Field::new(&sky, moon, joint, CRAFT).pace(joint, after.state);
        assert!((after.step.seconds() * pace - 0.01).abs() < 1e-6);
    }
    // The Moon's own segments and those of the Earth and Moon together.
    assert!(joints >= 5, "{joints} joints in 20 days");
}

#[test]
fn a_new_origin_begins_at_a_grid_time_and_with_a_small_step() {
    let sky = real_sky();
    // From the Moon outward, so out of its sphere and then out of the Earth's.
    let first = state([2.0e6, 0.0, 1.0e5], [2600.0, 400.0, 0.0]);
    let flight = flight(&sky);
    let first = flight.begin(START, FrameId::Body(body(&sky, "moon")), first);
    let all = legs(&flight, first, START.plus_ticks(40 * DAY));
    let changes: Vec<_> = all.iter().filter_map(|(_, leg)| leg.after.as_ref().filter(|after| after.origin != leg.origin).map(|after| (leg, after))).collect();
    let names: Vec<&str> = changes.iter().map(|(_, after)| sky.body(after.origin).name.as_str()).collect();
    assert_eq!(names, ["earth", "sun"]);
    for (leg, after) in changes {
        let left = leg.events.iter().find(|e| e.kind == EventKind::Leave).expect("it leaves what it was about");
        assert_eq!(after.at, left.at.ceil_to_grid());
        assert_eq!(left.body, leg.origin);
        // The path about the old origin says the same about the new one.
        let known = leg.seen_from(&sky, FrameId::Body(after.origin), after.at);
        assert!((after.state.r - known.r).length() < 2e-3 && (after.state.v - known.v).length() < 1e-6);
        let pace = Field::new(&sky, after.origin, after.at, CRAFT).pace(after.at, after.state);
        assert!((after.step.seconds() * pace - 0.01).abs() < 1e-6);
    }
}

/// Straight at each body and past it, from outside its sphere of influence.
#[test]
fn meets_every_body_of_the_real_sky() {
    let sky = real_sky();
    let flight = flight(&sky);
    for (id, target) in sky.bodies().skip(1) {
        let sphere = target.sphere.expect("only the Sun has none");
        let speed = 40_000.0;
        let last = START.plus(SimDuration((3.0 * sphere / speed * 1e7) as i64));
        let fly = |miss: f64| {
            let first = flight.begin(START, FrameId::Body(id), state([1.05 * sphere, miss, 0.0], [-speed, 0.0, 0.0]));
            let all = legs(&flight, first, last);
            let told: Vec<_> =
                events(&all).into_iter().filter(|e| e.body == id && !matches!(e.kind, EventKind::AscendingNode | EventKind::DescendingNode)).collect();
            (told, all)
        };
        let (told, all) = fly(0.0);
        assert_eq!(told.iter().map(|e| e.kind).collect::<Vec<_>>(), [EventKind::Enter, EventKind::Impact], "{}", target.name);
        let (_, end) = all.last().expect("there are steps");
        assert!(end.after.is_none() && end.until == told[1].at);
        let (past, by) = fly(4.0 * target.radius);
        assert_eq!(past.iter().map(|e| e.kind).collect::<Vec<_>>(), [EventKind::Enter, EventKind::Periapsis, EventKind::Leave], "{}", target.name);
        let from_there = |all: &[(Coast, Leg)], event: Event| {
            let (_, leg) = all.iter().find(|(_, leg)| event.at <= leg.until).expect("it happens during a step");
            leg.seen_from(&sky, FrameId::Body(id), event.at).r.length()
        };
        // An event has the first tick after it, in which the craft gets 4 mm further.
        for (distance, known) in [(from_there(&all, told[0]), sphere), (from_there(&all, told[1]), target.radius), (from_there(&by, past[2]), 1.1 * sphere)] {
            assert!((distance - known).abs() < 0.02, "{} m from {} and not {known} m", distance, target.name);
        }
    }
}

/// The craft hardly moves, and the Earth runs over it.
#[test]
fn finds_a_body_that_comes_to_the_craft() {
    let sky = real_sky();
    let (flight, sun, earth) = (flight(&sky), FrameId::Body(BodyId(0)), body(&sky, "earth"));
    let there = sky.state(earth, sun, START.into());
    let ahead = State { r: there.r + there.v * 50_000.0, v: DVec3::ZERO };
    let all = legs(&flight, flight.begin(START, sun, ahead), START.plus_ticks(DAY));
    let told: Vec<_> = events(&all).into_iter().filter(|e| e.body == earth).collect();
    assert_eq!(told.first().map(|e| e.kind), Some(EventKind::Enter), "{told:?}");
}

#[test]
fn the_sun_adds_what_relativity_says() {
    let alone = |name| Ephemeris::at_rest([(Body::still(name, 1.32712440041279e20, 1.0, None), DVec3::ZERO)].into());
    let craft = state([5e10, 1e10, 0.0], [1e4, 4e4, 5e3]);
    let rate = |sky: &Ephemeris| Field::new(sky, BodyId(0), START, Bulk { sunlit_area: 0.0, ..CRAFT }).rate(START.into(), craft).v;
    let change = rate(&alone("sun")) - rate(&alone("star"));
    // GM/(c² r³) ((4 GM/r − v²) r + 4 (r · v) v), worked out with 40 digits.
    assert!((change - DVec3::new(5.238137438580291e-9, 2.571316387646099e-9, 2.004853815697422e-10)).length() < 1e-16, "{change:?}");
    // The speed that counts is that from the Sun, whatever body the craft's numbers are kept about.
    let sky = real_sky();
    let from_sun = state([1.2e11, 1.1e11, 4.0e10], [-2.2e4, 2.3e4, 1.0e4]);
    let all_told = |id: BodyId| {
        let mut field = Field::new(&sky, id, START, CRAFT);
        let own = from_sun - sky.state(id, FrameId::Body(BodyId(0)), START.into());
        field.rate(START.into(), own).v + sky.around(id, START).motion(START.into()).a
    };
    let [from_sun, from_earth] = [BodyId(0), body(&sky, "earth")].map(all_told);
    assert!((from_sun - from_earth).length() < 1e-14, "{:?}", from_sun - from_earth);
}

#[test]
fn every_body_pulls() {
    let sky = real_sky();
    for (id, target) in sky.bodies() {
        // Near a body its own pull outweighs all others.
        let d = 2.0 * target.radius;
        let mut field = Field::new(&sky, id, START, Bulk { sunlit_area: 0.0, ..CRAFT });
        let pull = field.rate(START.into(), state([0.0, d, 0.0], [0.0; 3])).v.length();
        let own = target.gm / (d * d);
        assert!((pull / own - 1.0).abs() < 2e-3, "{} pulls with {pull} and not {own}", target.name);
    }
}

#[test]
fn sunlight_pushes_as_a_sphere() {
    let sky = real_sky();
    let at = START.into();
    let craft = state([1.495978707e11, 0.0, 0.0], [0.0; 3]);
    let push = |sunlit_area| Field::new(&sky, BodyId(0), START, Bulk { sunlit_area, ..CRAFT }).rate(at, craft).v;
    let change = push(10.0) - push(0.0);
    // 1361 W/m² over the speed of light, times 1.3 · 10 m² / 1000 kg.
    let known = 1361.0 / 299_792_458.0 * 1.3 * 0.01;
    assert!((change.x - known).abs() < 1e-3 * known && change.y.abs() < 1e-15, "{change:?}");
}

#[test]
fn the_flight_ends_where_the_sky_does() {
    let sky = real_sky();
    let flight = flight(&sky);
    let first = state([1.5e11, 0.0, 0.0], [0.0, 3.0e4, 0.0]);
    let from = FrameId::Body(BodyId(0));
    let all = legs(&flight, flight.begin(LAST.plus_ticks(-DAY), from, first), SimTime(i64::MAX));
    let (_, end) = all.last().expect("there are steps");
    assert_eq!(end.until, LAST);
    assert!(flight.leg(end.after.as_ref().expect("nothing is hit"), &mut 0).is_none());
    // And it starts where the sky begins.
    assert!(flight.leg(&flight.begin(FIRST, from, first), &mut 0).is_some());
}

#[test]
fn a_cut_leaves_the_path_as_it_was() {
    let sky = real_sky();
    let flight = flight(&sky);
    let craft = flight.begin(START, FrameId::Body(body(&sky, "earth")), FAR_LUNAR_ORBIT);
    let all = legs(&flight, craft, START.plus_ticks(10 * DAY));
    let (craft, leg) = all.iter().find(|(craft, leg)| leg.until.since(craft.at).0 > 100 * GRID_TICKS).expect("one of them is long");
    let middle = craft.at.plus_ticks(leg.until.since(craft.at).0 / 2).ceil_to_grid();
    let cut = flight.cut(craft, leg, middle, &mut 0);
    let known = leg.path.at(middle);
    assert_eq!((cut.at, cut.origin), (middle, craft.origin));
    assert!((cut.state.r - known.r).length() < 2e-3, "{}", (cut.state.r - known.r).length());
    assert_eq!(flight.cut(craft, leg, craft.at, &mut 0), *craft);
}

/// In a round orbit the step settles, so its error doesn't pile up.
#[test]
fn closes_a_round_orbit() {
    let (gm, r) = (4.0e14, 7.0e6);
    let sky = Ephemeris::at_rest([(Body::still("world", gm, 6.0e6, None), DVec3::ZERO)].into());
    let speed = sqrt(gm / r);
    let turn = 2.0 * helio_math::PI * r / speed;
    let flight = flight(&sky);
    let until = SimTime(0).plus(SimDuration((turn * 1e7) as i64));
    let first = flight.begin(SimTime(0), FrameId::Barycentric, state([r, 0.0, 0.0], [0.0, speed, 0.0]));
    let all = legs(&flight, first, until);
    let (_, last) = all.last().expect("there are steps");
    let place = last.path.at(until).r;
    assert!((place - DVec3::new(r, 0.0, 0.0)).length() < 5e-3, "{place:?}");
    assert!(all.len() < 40, "{} steps", all.len());
}
