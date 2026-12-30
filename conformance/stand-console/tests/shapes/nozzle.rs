//! CON-07: the exit of two nozzles, each from its family file at the defaults.

use conformance_register::report;
use conformance_stand_console::pack;
use conformance_stand_console::skin::Skin;
use helio_content::Family;
use helio_shape::article::{Level, build_mesh};

use crate::drawing::{corners, end};

/// How wide the opening at the lower end is, inside the wall. Meters.
fn exit(family: &Family, part: &str) -> f64 {
    let values = pack::design(family, &[]).expect("a family offers its own defaults");
    let nozzle = pack::only(pack::shape_of(family, &values, pack::base()), &[part]);
    let skin = Skin::of(&build_mesh(&nozzle, Level::Touch).expect("the design at the defaults can exist"));
    let [_, inside, _] = end(&corners(&skin), 1.0);
    2.0 * inside
}

#[test]
fn of_the_file_of_the_tests() {
    report("CON-07", "exit of finch.family.toml at its defaults", exit(pack::finch(), "nozzle"));
}

#[test]
fn of_the_first_engine() {
    report("CON-07", "exit of the first engine at its defaults", exit(pack::family(pack::ENGINE), "bell_wall"));
}
