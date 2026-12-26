//! RUN-09: events whose times are known. The craft flies so fast past such small masses that its path is a straight line,
//! and the times follow from Pythagoras.

use conformance_ground::kepler::State;
use conformance_ground::probe::{Body, Event, Probe, Scenario};
use conformance_ground::vector::{Vector, cross, minus, plus, times, unit};
use conformance_ground::{DAY, Dice, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

const SPEED: f64 = 1.0e5;
const RADIUS: f64 = 1.0e7;
const SPHERE: f64 = 3.0e7;
/// Between one rock and the next, m. Flying through a sphere takes up to 10 minutes, and the rocks are 83 minutes apart.
const APART: f64 = 5.0e8;
const NAMES: [&str; 12] = ["rock 0", "rock 1", "rock 2", "rock 3", "rock 4", "rock 5", "rock 6", "rock 7", "rock 8", "rock 9", "rock 10", "rock 11"];

/// How far from its center the craft passes each rock.
const PASSES: [f64; 12] = [
    // Through the sphere, at several depths. It is entered and left within one step.
    0.7 * SPHERE,
    0.98 * SPHERE,
    // Through it by a hair, and past it by a hair. Between the two crossings lie 0.09 seconds.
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

struct Course {
    scenario: Scenario,
    known: Vec<(f64, &'static str, &'static str)>,
    end: Ticks,
}

/// A flight past these rocks along a straight line. Chance picks its direction and on which side of it each rock lies.
fn course(dice: &mut Dice, rocks: &[usize]) -> Course {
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
        known.extend(events_at(NAMES[rock], along / SPEED, pass, nearest, ahead));
    }
    let first = State { r: start, v: times(SPEED, ahead) };
    let scenario = Scenario { targets: rocks.iter().map(|&r| NAMES[r]).collect(), ..Scenario::new(-DAY, "barycenter", first).among(bodies) };
    let end = -DAY + ((rocks.len() + 1) as f64 * APART / SPEED) as Ticks * SECOND;
    Course { scenario, known, end }
}

/// Seconds, kinds and body of everything that happens at one rock, which the craft is nearest to after `middle` seconds.
fn events_at(rock: &'static str, middle: f64, pass: f64, nearest: Vector, ahead: Vector) -> Vec<(f64, &'static str, &'static str)> {
    // Seconds from the nearest point to a sphere around the rock, or nothing if the path misses it.
    let reach = |radius: f64| ((radius - pass) * (radius + pass)).sqrt() / SPEED;
    let (enter, leave, ground) = (middle - reach(SPHERE), middle + reach(1.1 * SPHERE), middle - reach(RADIUS));
    // The numbers are kept about the rock from the grid time after it is entered to the one after it is left.
    let grid = GRID as f64 / SECOND as f64;
    let after = |t: f64| (t / grid).ceil() * grid; // not a limit: the time at which the origin changes
    let node = middle - nearest[2] / ahead[2] / SPEED;
    let about = |t: f64| after(enter) < t && t < after(leave); // not a limit: false also if the sphere is missed
    let alive = |t: f64| ground.is_nan() || t <= ground; // not a limit: what happens before it hits the ground, if it does
    let mut all =
        vec![(middle, "closest", true), (enter, "enter", enter.is_finite()), (leave, "leave", enter.is_finite()), (ground, "impact", ground.is_finite())];
    all.push((middle, "periapsis", about(middle)));
    all.push((node, if ahead[2].is_sign_positive() { "ascending node" } else { "descending node" }, about(node))); // not a limit: which way it crosses
    all.into_iter().filter(|&(t, _, happens)| happens && alive(t)).map(|(t, kind, _)| (t, kind, rock)).collect()
}

/// The error of each known event in microseconds, and how many are missing, doubled or invented.
fn compare(known: &[(f64, &str, &str)], start: Ticks, found: &[Event]) -> (Vec<f64>, usize) {
    // The star is far away. What happens around it is not part of this.
    let found: Vec<&Event> = found.iter().filter(|e| e.body != "star").collect();
    let (mut errors, mut wrong) = (Vec::new(), found.len().abs_diff(known.len()));
    for &(at, kind, body) in known {
        let same: Vec<_> = found.iter().filter(|e| e.kind == kind && e.body == body).collect();
        if let [event] = same[..] {
            errors.push(((event.at - start) as f64 / SECOND as f64 - at).abs() * 1e6);
        } else {
            wrong += 1;
        }
    }
    (errors, wrong)
}

fn fly(course: &Course) -> (Vec<f64>, usize) {
    let mut probe = Probe::fly(&course.scenario);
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
    // Past ten rocks to one that it hits, by a hair or squarely. Four directions each.
    let lines = [[0, 1, 2, 3, 6, 8, 10], [4, 5, 6, 7, 8, 9, 11]];
    let courses: Vec<Course> = (0..8).map(|n| course(&mut dice, &lines[n % 2])).collect();
    let flown: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = courses.iter().map(|c| s.spawn(|| fly(c))).collect();
        runs.into_iter().map(|run| run.join().expect("every flight ends")).collect()
    });
    let wrong: usize = flown.iter().map(|(_, wrong)| wrong).sum();
    report("RUN-09", "largest error of a known event", largest(flown.into_iter().flat_map(|(errors, _)| errors)));
    report("RUN-09", "known events missed, found twice, told too early or invented", wrong as f64);
}
