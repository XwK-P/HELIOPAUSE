//! RUN-09: events whose times are known. The craft flies so fast past such small masses that its path is a straight line,
//! and the times follow from Pythagoras.

use conformance_ground::kepler::State;
use conformance_ground::probe::{Body, Event, Probe, Scenario};
use conformance_ground::vector::{Vector, cross, dot, minus, plus, times, unit};
use conformance_ground::{DAY, Dice, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

const SPEED: f64 = 1.0e5;
const RADIUS: f64 = 5.0e6;
const SPHERE: f64 = 3.0e7;
/// Between one rock and the next, m. Flying through a sphere takes up to 10 minutes, and the rocks are 83 minutes apart.
const APART: f64 = 5.0e8;
const NAMES: [&str; 12] = ["rock 0", "rock 1", "rock 2", "rock 3", "rock 4", "rock 5", "rock 6", "rock 7", "rock 8", "rock 9", "rock 10", "rock 11"];
/// The rocks that are no targets, so that their closest approach is no event.
const BYSTANDERS: [usize; 4] = [3, 4, 7, 11];

/// How far from its center the craft passes each rock.
const PASSES: [f64; 12] = [
    // Through the sphere, deep and near its edge.
    0.7 * SPHERE,
    0.98 * SPHERE,
    // Through it by a hair, and past it by a hair. The distance falls through the edge and rises again within 0.15 seconds.
    SPHERE - 1.0,
    SPHERE + 1.0,
    SPHERE - 1.0,
    SPHERE + 1.0,
    // Past the ground by a hair, past the sphere where only its outer edge is crossed, far from everything, and well inside.
    RADIUS + 1.0,
    1.09 * SPHERE,
    3.0 * SPHERE,
    0.5 * SPHERE,
    // These two hit, by a hair and squarely, so a flight ends there.
    RADIUS - 1.0,
    0.5 * RADIUS,
];

/// Seconds after the start, kind and body.
type Known = (f64, &'static str, &'static str);

struct Course {
    scenario: Scenario,
    known: Vec<Known>,
    end: Ticks,
    /// Whether the numbers are kept about the star, whatever the spheres say.
    held: bool,
}

/// A flight past these rocks along a straight line. Chance picks its direction and on which side of it each rock lies.
fn course(dice: &mut Dice, rocks: &[usize], held: bool) -> Course {
    let ahead = dice.direction();
    let start = times(2.0e9, dice.direction());
    let any = unit(cross(ahead, dice.direction()));
    let (mut known, mut bodies) = (Vec::new(), vec![Body { name: "star", gm: 1.0, radius: 1.0, sphere: None, at: [0.0; 3] }]);
    for (place, &rock) in rocks.iter().enumerate() {
        let (sin, cos) = dice.between(0.0, std::f64::consts::TAU).sin_cos();
        let aside = plus(times(cos, any), times(sin, cross(ahead, any)));
        let (along, pass) = ((place + 1) as f64 * APART, PASSES[rock]);
        // From the rock to the nearest point of the path.
        let nearest = times(-pass, aside);
        bodies.push(Body { name: NAMES[rock], gm: 1.0, radius: RADIUS, sphere: Some(SPHERE), at: minus(plus(start, times(along, ahead)), nearest) });
        let wanted = |kind: &str| match kind {
            "closest" => !BYSTANDERS.contains(&rock),
            "enter" | "leave" | "impact" => true,
            _ => !held,
        };
        known.extend(events_at(NAMES[rock], along / SPEED, pass, nearest, ahead).into_iter().filter(|(_, kind, _)| wanted(kind)));
    }
    // The star is the origin wherever no rock is.
    let hit = known.iter().find(|(_, kind, _)| *kind == "impact").map_or(f64::INFINITY, |(at, _, _)| *at); // not a limit: the end of the flight
    let away = |t: f64| held || !rocks.iter().enumerate().any(|(place, &rock)| about((place + 1) as f64 * APART / SPEED, PASSES[rock], t));
    let at_star = [(-dot(start, ahead) / SPEED, "periapsis", "star"), (-start[2] / ahead[2] / SPEED, node(ahead), "star")];
    known.extend(at_star.into_iter().filter(|&(t, _, _)| 0.0 < t && t < hit && away(t))); // not a limit: what happens during the flight
    let first = State { r: start, v: times(SPEED, ahead) };
    let targets = rocks.iter().filter(|rock| !BYSTANDERS.contains(rock)).map(|&rock| NAMES[rock]).collect();
    let scenario = Scenario { targets, ..Scenario::new(-DAY, "barycenter", first).among(bodies) };
    let end = -DAY + ((rocks.len() + 1) as f64 * APART / SPEED) as Ticks * SECOND;
    Course { scenario, known, end, held }
}

/// Seconds from the nearest point of the path to a sphere around a rock. Not a number if the path misses it.
fn reach(radius: f64, pass: f64) -> f64 {
    ((radius - pass) * (radius + pass)).sqrt() / SPEED
}

/// Whether the numbers are kept about a rock at a time: from the grid time after its sphere is entered to the one after it is left.
fn about(middle: f64, pass: f64, time: f64) -> bool {
    let grid = GRID as f64 / SECOND as f64;
    let after = |t: f64| (t / grid).ceil() * grid; // not a limit: the time at which the origin changes
    after(middle - reach(SPHERE, pass)) < time && time < after(middle + reach(1.1 * SPHERE, pass)) // not a limit: false also if the sphere is missed
}

/// Which way the path crosses the plane of the first two axes.
fn node(ahead: Vector) -> &'static str {
    if ahead[2].is_sign_positive() { "ascending node" } else { "descending node" } // not a limit: the name of the event
}

/// Everything that can happen at one rock, which the craft is nearest to after `middle` seconds.
fn events_at(rock: &'static str, middle: f64, pass: f64, nearest: Vector, ahead: Vector) -> Vec<Known> {
    let (enter, leave, ground) = (middle - reach(SPHERE, pass), middle + reach(1.1 * SPHERE, pass), middle - reach(RADIUS, pass));
    let crossing = middle - nearest[2] / ahead[2] / SPEED;
    let alive = |t: f64| ground.is_nan() || t <= ground; // not a limit: what happens before it hits the ground, if it does
    let mut all =
        vec![(middle, "closest", true), (enter, "enter", enter.is_finite()), (leave, "leave", enter.is_finite()), (ground, "impact", ground.is_finite())];
    all.extend([(middle, "periapsis", about(middle, pass, middle)), (crossing, node(ahead), about(middle, pass, crossing))]);
    all.into_iter().filter(|&(t, _, happens)| happens && alive(t)).map(|(t, kind, _)| (t, kind, rock)).collect()
}

/// The error of each known event in microseconds, and how many are missing, doubled, invented or out of order.
fn compare(known: &[Known], start: Ticks, found: &[Event]) -> (Vec<f64>, usize) {
    let disordered = found.windows(2).filter(|pair| pair[1].at < pair[0].at).count(); // not a limit: whether a later event comes first
    let (mut errors, mut wrong) = (Vec::new(), disordered + found.len().abs_diff(known.len()));
    for &(at, kind, body) in known {
        let same: Vec<_> = found.iter().filter(|e| e.kind == kind && e.body == body).collect();
        if let [event] = same[..] {
            errors.push(((event.at - start) as f64 / SECOND as f64 - at).abs() * 1e6);
        } else {
            println!("{} times {kind} at {body}", same.len());
            wrong += 1;
        }
    }
    (errors, wrong)
}

fn fly(course: &Course) -> (Vec<f64>, usize) {
    let mut probe = Probe::fly(&course.scenario);
    if course.held {
        probe.hold(Some("star"));
    }
    // Halfway there it may have looked ahead, but must not tell.
    let middle = (course.scenario.start + course.end) / 2 / GRID * GRID;
    probe.advance_looking_ahead(middle, 30 * DAY);
    let told = probe.events().iter().filter(|e| e.at > middle).count(); // not a limit: which events lie ahead of the clock
    probe.advance(course.end);
    let (errors, wrong) = compare(&course.known, course.scenario.start, &probe.events());
    let hits = course.known.iter().any(|&(_, kind, _)| kind == "impact");
    (errors, wrong + told + usize::from(hits != probe.is_gone()))
}

#[test]
fn finds_known_events() {
    let mut dice = Dice(9);
    // Past six rocks to one that it hits, by a hair or squarely. Four directions each, and one more with the origin held.
    let lines = [[0, 1, 2, 3, 6, 8, 10], [4, 5, 6, 7, 8, 9, 11]];
    let courses: Vec<Course> = (0..10).map(|n| course(&mut dice, &lines[n % 2], n / 8 == 1)).collect();
    let flown: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = courses.iter().map(|c| s.spawn(|| fly(c))).collect();
        runs.into_iter().map(|run| run.join().expect("every flight ends")).collect()
    });
    let wrong: usize = flown.iter().map(|(_, wrong)| wrong).sum();
    report("RUN-09", "largest error of a known event", largest(flown.into_iter().flat_map(|(errors, _)| errors)));
    report("RUN-09", "known events missed, found twice, out of order, told too early or invented", wrong as f64);
}
