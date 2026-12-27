//! RUN-09: events whose times are known. The craft flies so fast past such small masses that its path is a straight line,
//! and the times follow from Pythagoras.

use conformance_ground::kepler::State;
use conformance_ground::known::{Known, compare, is_hit, mistimed};
use conformance_ground::probe::{Body, Probe, Scenario};
use conformance_ground::vector::{Vector, cross, dot, minus, plus, times, unit};
use conformance_ground::{DAY, Dice, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

const SPEED: f64 = 1.0e5;
/// Between one rock and the next, m. Flying through a sphere takes up to 15 minutes, and the rocks are 83 minutes apart.
const APART: f64 = 5.0e8;
const NAMES: [&str; 13] = ["rock 0", "rock 1", "rock 2", "rock 3", "rock 4", "rock 5", "rock 6", "rock 7", "rock 8", "rock 9", "rock 10", "rock 11", "rock 12"];

struct Rock {
    name: &'static str,
    /// Each rock has its own, so that a program which takes those of another one is found.
    radius: f64,
    sphere: f64,
    /// How far from its center the craft passes.
    pass: f64,
    /// Whether its closest approach is an event.
    is_target: bool,
    /// Whether the craft passes it one second before the rock that stands before it in the file, on the other side.
    is_twin: bool,
}

fn rock(number: usize) -> Rock {
    let radius = 5.0e6 * (1.0 + 0.04 * number as f64);
    let sphere = 3.0e7 * (1.0 + 0.03 * number as f64);
    let pass = match number {
        // Through the sphere, deep, near its edge and well inside.
        0 => 0.7 * sphere,
        1 => 0.98 * sphere,
        9 => 0.5 * sphere,
        // Through it by a hair, and past it by a hair. The distance falls through the edge and rises again within 0.2 seconds.
        2 | 4 => sphere - 1.0,
        3 | 5 => sphere + 1.0,
        // Past the ground by a hair, past the sphere where only its outer edge is crossed, and far from everything.
        6 => radius + 1.0,
        7 => 1.09 * sphere,
        8 | 12 => 3.0 * sphere,
        // These two hit, by a hair and squarely, so a flight ends there.
        10 => radius - 1.0,
        _ => 0.5 * radius,
    };
    Rock { name: NAMES[number], radius, sphere, pass, is_target: ![3, 4, 7, 11].contains(&number), is_twin: number == 12 }
}

struct Course {
    scenario: Scenario,
    known: Vec<Known>,
    end: Ticks,
    /// Whether the numbers are kept about the star, whatever the spheres say.
    held: bool,
}

/// A flight past these rocks along a straight line. Chance picks its direction and on which side of it each rock lies.
fn course(dice: &mut Dice, rocks: &[Rock], held: bool) -> Course {
    let ahead = dice.direction();
    let start = times(2.0e9, dice.direction());
    let any = unit(cross(ahead, dice.direction()));
    let (mut known, mut bodies) = (Vec::new(), vec![Body { name: "star", gm: 1.0, radius: 1.0, sphere: None, at: [0.0; 3] }]);
    // When the craft is nearest to a rock, and the side on which it lies.
    let (mut middles, mut aside): (Vec<f64>, Vector) = (Vec::new(), any);
    for (place, rock) in rocks.iter().enumerate() {
        middles.push(if rock.is_twin { middles[place - 1] - 1.0 } else { (place + 1) as f64 * APART / SPEED });
        let (sin, cos) = dice.between(0.0, std::f64::consts::TAU).sin_cos();
        aside = if rock.is_twin { times(-1.0, aside) } else { plus(times(cos, any), times(sin, cross(ahead, any))) };
        // From the rock to the nearest point of the path.
        let nearest = times(-rock.pass, aside);
        let at = minus(plus(start, times(middles[place] * SPEED, ahead)), nearest);
        bodies.push(Body { name: rock.name, gm: 1.0, radius: rock.radius, sphere: Some(rock.sphere), at });
        let wanted = |kind: &str| match kind {
            "closest" => rock.is_target,
            "enter" | "leave" | "impact" => true,
            _ => !held,
        };
        known.extend(rock.events(middles[place], nearest, ahead).into_iter().filter(|k| wanted(&k.kind)));
    }
    // The star is the origin wherever no rock is.
    let hit = known.iter().find(|k| k.kind == "impact").map_or(f64::INFINITY, |k| k.at); // not a limit: the end of the flight
    let away = |t: f64| held || !rocks.iter().enumerate().any(|(place, rock)| rock.is_origin(middles[place], t));
    let at_star = [(-dot(start, ahead) / SPEED, "periapsis"), (-start[2] / ahead[2] / SPEED, node(ahead))];
    let happens = at_star.into_iter().filter(|&(t, _)| 0.0 < t && t < hit && away(t)); // not a limit: what happens during the flight
    known.extend(happens.map(|(at, kind)| Known { at, kind: kind.into(), body: "star".into() }));
    let first = State { r: start, v: times(SPEED, ahead) };
    let targets = rocks.iter().filter(|rock| rock.is_target).map(|rock| rock.name.into()).collect();
    let scenario = Scenario { targets, ..Scenario::new(-DAY, "barycenter", first).among(bodies) };
    let end = -DAY + ((rocks.len() + 1) as f64 * APART / SPEED) as Ticks * SECOND;
    Course { scenario, known, end, held }
}

/// Which way the path crosses the plane of the first two axes.
fn node(ahead: Vector) -> &'static str {
    if ahead[2].is_sign_positive() { "ascending node" } else { "descending node" } // not a limit: the name of the event
}

impl Rock {
    /// Seconds from the nearest point of the path to a sphere around the rock. Not a number if the path misses it.
    fn reach(&self, radius: f64) -> f64 {
        ((radius - self.pass) * (radius + self.pass)).sqrt() / SPEED
    }

    /// Whether the numbers are kept about it at a time: from the grid time after its sphere is entered to the one after it is left.
    fn is_origin(&self, middle: f64, time: f64) -> bool {
        let grid = GRID as f64 / SECOND as f64;
        let after = |t: f64| (t / grid).ceil() * grid; // not a limit: the time at which the origin changes
        after(middle - self.reach(self.sphere)) < time && time < after(middle + self.reach(1.1 * self.sphere)) // not a limit: false also if the sphere is missed
    }

    /// Everything that can happen at it, if the craft is nearest to it after `middle` seconds.
    fn events(&self, middle: f64, nearest: Vector, ahead: Vector) -> Vec<Known> {
        let (enter, leave) = (middle - self.reach(self.sphere), middle + self.reach(1.1 * self.sphere));
        let ground = middle - self.reach(self.radius);
        let crossing = middle - nearest[2] / ahead[2] / SPEED;
        let alive = |t: f64| ground.is_nan() || t <= ground; // not a limit: what happens before it hits the ground, if it does
        let all = [
            (middle, "closest", true),
            (enter, "enter", enter.is_finite()),
            (leave, "leave", enter.is_finite()),
            (ground, "impact", ground.is_finite()),
            (middle, "periapsis", self.is_origin(middle, middle)),
            (crossing, node(ahead), self.is_origin(middle, crossing)),
        ];
        let known = |(at, kind, _): (f64, &str, bool)| Known { at, kind: kind.into(), body: self.name.into() };
        all.into_iter().filter(|&(at, _, happens)| happens && alive(at)).map(known).collect()
    }
}

/// The largest error of an event in microseconds, and how many are wrong.
fn fly(course: &Course) -> (f64, usize) {
    let start = course.scenario.start;
    let take_off = || {
        let mut probe = Probe::fly(&course.scenario);
        if course.held {
            probe.hold(Some("star"));
        }
        probe
    };
    // One flight goes all the way in one call.
    let mut whole = take_off();
    whole.advance(course.end);
    // The other looks far ahead, but may not tell. It stops within 20 ms after each event, and by then it must have told. The
    // craft is there until it hits.
    let grid_time_after = |at: f64| (at * SECOND as f64 / GRID as f64).ceil() as Ticks * GRID; // not a limit: when to stop
    let mut stops: Vec<Ticks> = course.known.iter().map(|k| start + grid_time_after(k.at) + GRID).collect();
    stops.sort_unstable();
    let mut probe = take_off();
    let told_when = |stop: Ticks| {
        probe.advance_looking_ahead(stop, 30 * DAY);
        mistimed(&course.known, start, stop, &probe.events()) + usize::from(is_hit(&course.known, start, stop) != probe.is_gone())
    };
    let mistimed: usize = stops.into_iter().map(told_when).sum();
    probe.advance(course.end);
    let (mut worst, mut wrong) = (Vec::new(), mistimed);
    for mut probe in [whole, probe] {
        let (errors, missed) = compare(&course.known, start, &probe.events());
        worst.extend(errors.into_iter().map(|(_, error)| error));
        wrong += missed + usize::from(is_hit(&course.known, start, course.end) != probe.is_gone());
    }
    (largest(worst), wrong)
}

#[test]
fn finds_known_events() {
    let mut dice = Dice(9);
    // Past seven rocks to one that it hits, by a hair or squarely. Four directions each, and one more with the origin held.
    let lines = [[0, 1, 2, 3, 6, 8, 12, 10], [4, 5, 6, 7, 8, 12, 9, 11]].map(|line| line.map(rock));
    let courses: Vec<Course> = (0..10).map(|n| course(&mut dice, &lines[n % 2], n / 8 == 1)).collect();
    let flown: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = courses.iter().map(|c| s.spawn(|| fly(c))).collect();
        runs.into_iter().map(|run| run.join().expect("every flight ends")).collect()
    });
    report("RUN-09", "largest error of a known event", largest(flown.iter().map(|(worst, _)| *worst)));
    let wrong: usize = flown.iter().map(|(_, wrong)| wrong).sum();
    report("RUN-09", "known events missed, found twice, out of order, told too early or too late, or invented", wrong as f64);
}
