//! CON-03: the parts at the ends of their ranges, and anywhere between them.

use std::sync::atomic::{AtomicUsize, Ordering};

use conformance_register::report;
use conformance_stand_console::dice::Dice;
use conformance_stand_console::extremes::{designs, differ, each, is_refused, look_at_all};
use conformance_stand_console::pack::{self, Pick};
use helio_shape::article::build_physical;

#[test]
fn engines() {
    let family = pack::family(pack::ENGINE);
    let found = look_at_all(family, &designs(family, 3), &["fuel_inlet", "mount", "oxygen_inlet"]);
    report("CON-03", "engine: designs tried that can't exist", found.impossible as f64);
    report("CON-03", "engine: designs that are refused or built against the rule", found.against_the_rule as f64);
    report("CON-03", "engine: levels that are drawn of designs that can't exist", found.drawn as f64);
    let [touch, near, middle, far, farthest] = found.open_edges;
    report("CON-03", "engine, touch: open edges", touch);
    report("CON-03", "engine, near: open edges", near);
    report("CON-03", "engine, middle: open edges", middle);
    report("CON-03", "engine, far: open edges", far);
    report("CON-03", "engine, farthest: open edges", farthest);
    report("CON-03", "engine: how far a seam or a number lies before the triangles that it is on", found.seams[0]);
    report("CON-03", "engine: how far a seam or a number lies behind the triangles that it is on", found.seams[1]);
    report("CON-03", "engine: points to attach to that are missing or too many", found.points as f64);
    report("CON-03", "engine: fields of what physics gets that are no number", found.no_numbers as f64);
}

#[test]
fn tanks() {
    let family = pack::family(pack::TANK);
    let found = look_at_all(family, &designs(family, 4), &["outlet", "saddle"]);
    report("CON-03", "tank: designs tried that can't exist", found.impossible as f64);
    report("CON-03", "tank: designs that are refused or built against the rule", found.against_the_rule as f64);
    report("CON-03", "tank: levels that are drawn of designs that can't exist", found.drawn as f64);
    let [touch, near, middle, far, farthest] = found.open_edges;
    report("CON-03", "tank, touch: open edges", touch);
    report("CON-03", "tank, near: open edges", near);
    report("CON-03", "tank, middle: open edges", middle);
    report("CON-03", "tank, far: open edges", far);
    report("CON-03", "tank, farthest: open edges", farthest);
    report("CON-03", "tank: how far a seam or a number lies before the triangles that it is on", found.seams[0]);
    report("CON-03", "tank: how far a seam or a number lies behind the triangles that it is on", found.seams[1]);
    report("CON-03", "tank: points to attach to that are missing or too many", found.points as f64);
    report("CON-03", "tank: fields of what physics gets that are no number", found.no_numbers as f64);
}

/// No part of the Stand has a point with an `if`, so the file of the tests has one, and a piece with the same condition.
#[test]
fn only_if() {
    let family = pack::finch();
    let mut dice = Dice::new(5);
    let near_the_border =
        [0.24, 0.2401, 0.2399].map(|throat| pack::design(family, &[("throat_diameter", Pick::Near(throat))]).expect("the family has this value"));
    let mut wrong = 0;
    for values in near_the_border.into_iter().chain((0..200).map(|_| pack::by_chance(family, &mut dice))) {
        let is_large = pack::number(family, &values, "throat_diameter") > 0.24005; // not a limit: the condition that stands in the file, between two steps
        let physical = build_physical(&pack::shape_of(family, &values, pack::base())).expect("every such nozzle can exist");
        let names = |all: &[&str]| all.iter().map(ToString::to_string).collect::<Vec<_>>();
        let wanted = names(if is_large { &["mount", "second_mount"] } else { &["mount"] });
        wrong += differ(physical.attach.iter().map(|point| point.id.clone()).collect(), wanted);
        let collars = physical.elements.iter().filter(|element| element.name == "collar").count();
        wrong += collars.abs_diff(if is_large { 2 } else { 1 });
    }
    report("CON-03", "points and pieces with an if that are there or missing against it", wrong as f64);
}

/// The same designs through the calculation that the Bench shows.
#[test]
fn the_design_says_the_same() {
    let disagree = |id: &str, seed: u64, why: &str| {
        let family = pack::family(id);
        let wrong = AtomicUsize::new(0);
        each(&designs(family, seed), |values| {
            let shape = build_physical(&pack::shape_of(family, values, pack::base())).err().map(|error| error.id);
            if is_refused(family, values, why) != (shape.as_deref() == Some(why)) {
                wrong.fetch_add(1, Ordering::Relaxed);
            }
        });
        wrong.into_inner() as f64
    };
    report("CON-03", "engines on which the calculation and the shape disagree", disagree(pack::ENGINE, 3, "chamber-too-short"));
    report("CON-03", "tanks on which the calculation and the shape disagree", disagree(pack::TANK, 4, "outlet-too-wide"));
}
