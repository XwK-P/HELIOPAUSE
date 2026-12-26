//! Flights around one body, whose answer is known in closed form.

use conformance_ground::kepler::{Ellipse, State, at_periapsis};
use conformance_ground::probe::{Body, EARTH, Probe, SUN, Scenario};
use conformance_ground::vector::{cross, distance, dot, length, unit};
use conformance_ground::{DAY, GRID, SECOND, Ticks};
use conformance_register::{largest, report};

/// J2000, and 54,000 days later, in 2147. The answer may not depend on the date.
const STARTS: [Ticks; 2] = [0, 54_000 * DAY];
/// The Sun's gravity at one speed of light squared, m, and a Julian century, s.
const SUN_LENGTH: f64 = SUN.gm / (299_792_458.0 * 299_792_458.0);
const CENTURY: f64 = 36_525.0 * 86_400.0;

/// The largest distance from the closed form at six moments of a flight around `body`.
fn worst_distance(body: &Body, start: Ticks, first: State, span: Ticks) -> f64 {
    let orbit = Ellipse::through(first, body.gm);
    let mut probe = Probe::fly(&Scenario::new(start, body.name, first).among(vec![body.clone()]));
    largest((1..=6).map(|part| {
        let passed = span / 6 * part;
        probe.advance(start + passed);
        distance(probe.truth(body.name).r, orbit.after(passed as f64 / SECOND as f64).r)
    }))
}

#[test]
fn coasts_in_low_earth_orbit() {
    let low = EARTH.radius + 400e3;
    let round = at_periapsis(low, low, 0.9, 0.3, 0.0, EARTH.gm);
    let oval = at_periapsis(EARTH.radius + 200e3, EARTH.radius + 900e3, 1.7, 4.0, 2.0, EARTH.gm);
    let worst = largest(STARTS.into_iter().flat_map(|start| [round, oval].map(|first| worst_distance(&EARTH, start, first, DAY))));
    report("ORB-V1a", "largest distance from the closed form in a day of low Earth orbit", worst);
}

/// From 250 km to the height of a geostationary satellite, as in the design script.
fn transfer(node: f64, along: f64) -> State {
    at_periapsis(EARTH.radius + 250e3, 42_164e3, 0.5, node, along, EARTH.gm)
}

#[test]
fn coasts_on_a_transfer_orbit() {
    let worst = largest([(0.0, 0.0), (2.0, 5.0)].map(|(node, along)| worst_distance(&EARTH, 0, transfer(node, along), 3 * DAY)));
    report("ORB-V1b", "largest distance from the closed form in three days on a transfer orbit", worst);
}

#[test]
fn finds_the_highest_and_lowest_points() {
    let first = Ellipse::through(transfer(2.0, 5.0), EARTH.gm).after(3000.0);
    let orbit = Ellipse::through(first, EARTH.gm);
    let mut probe = Probe::fly(&Scenario::new(0, "earth", first).among(vec![EARTH]));
    probe.advance(3 * DAY);
    let found: Vec<_> = probe.events().into_iter().filter(|e| e.kind.ends_with("apsis")).collect();
    // The orbit passes these points alternately, first the highest one.
    let (half, before) = (orbit.period() / 2.0, orbit.since_periapsis());
    let passed = ((3.0 * 86_400.0 + before) / half) as usize;
    let late = |n: usize| {
        let event = found.get(n).filter(|e| e.kind == ["apoapsis", "periapsis"][n % 2] && e.body == "earth");
        event.map_or(f64::NAN, |e| (e.at as f64 / SECOND as f64 - ((n + 1) as f64 * half - before)).abs() * 1e3)
    };
    let worst = if found.len() == passed { largest((0..passed).map(late)) } else { f64::NAN };
    report("ORB-V3", "largest error of an apsis time on a transfer orbit", worst);
}

#[test]
fn turns_mercurys_orbit_as_the_sun_does() {
    // Mercury's orbit without the other planets, as a flight of the probe from perihelion.
    let (a, e) = (0.387_099_27 * 149_597_870_700.0, 0.205_635_93);
    let first = at_periapsis(a * (1.0 - e), a * (1.0 + e), 0.12, 0.8, 0.5, SUN.gm);
    let orbit = Ellipse::through(first, SUN.gm);
    let turns = 20.0;
    let mut probe = Probe::fly(&Scenario::new(0, "sun", first).among(vec![SUN]));
    let until = (turns * orbit.period() * SECOND as f64) as Ticks / GRID * GRID;
    probe.advance(until);
    // From there a two-body orbit leads to the perihelion, which is only seconds away.
    let mut last = probe.truth("sun");
    for _ in 0..6 {
        let wait = -dot(last.r, last.v) / (dot(last.v, last.v) - SUN.gm / length(last.r));
        last = Ellipse::through(last, SUN.gm).after(wait);
    }
    let pole = unit(cross(first.r, first.v));
    let turned = dot(pole, cross(first.r, last.r)).atan2(dot(first.r, last.r));
    let arcseconds = turned / turns * (CENTURY / orbit.period()) * (180.0 * 3600.0 / std::f64::consts::PI);
    println!(
        "the closed form gives {} arc seconds",
        6.0 * std::f64::consts::PI * SUN_LENGTH / (a * (1.0 - e * e)) * CENTURY / orbit.period() * (648_000.0 / std::f64::consts::PI)
    );
    report("ORB-V18", "advance of Mercury's perihelion in a century", arcseconds);
}
