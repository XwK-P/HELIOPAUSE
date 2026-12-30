//! ART-31 and ART-34: a serial number that can be read, and no mark of a real maker.

use conformance_register::{report, smallest};
use conformance_stand_console::articles::{DESIGNS, Engine, TANKS, Tank, X};
use conformance_stand_console::dice::Dice;
use conformance_stand_console::look::{Letter, letter, level};
use conformance_stand_console::pack;
use conformance_stand_console::skin::Skin;
use helio_shape::article::{Level, ShapeDef, build_mesh, build_physical, is_real_mark};

/// A quarter of 1080 rows.
const HIGH: f64 = 1080.0 / 4.0;

/// Each digit as it is seen on this part, which stands upright and fills a quarter of the picture's height.
fn digits(shape: &ShapeDef) -> Vec<Option<Letter>> {
    let look = |digit: u32| {
        let painted = ShapeDef { painted: vec![digit.to_string()], ..shape.clone() };
        let build = |level| Skin::of(&build_mesh(&painted, level).expect("this part can exist"));
        // How high it stands doesn't change with the level by more than a hair.
        let pixel = build(Level::Near).size().dot(X) / HIGH;
        letter(&build(level(pixel)), X, pixel)
    };
    (0..10).map(look).collect()
}

/// The height of the lowest digit in pixels, and by how much the two digits differ that are most alike.
fn seen(shapes: &[ShapeDef]) -> [f64; 2] {
    let (mut heights, mut differ) = (Vec::new(), Vec::new());
    for shape in shapes {
        let digits = digits(shape);
        heights.extend(digits.iter().map(|digit| digit.as_ref().map_or(0.0, |digit| digit.height))); // not a limit: a digit that nobody sees has no height
        for (i, one) in digits.iter().enumerate() {
            differ.extend(digits[i + 1..].iter().map(|other| one.as_ref().zip(other.as_ref()).map_or(0.0, |(one, other)| one.differs(other)))); // not a limit: and is like any other
        }
    }
    [smallest(heights), smallest(differ)]
}

#[test]
fn serial_numbers_on_parts_by_hand() {
    let engines = DESIGNS.iter().map(Engine::hot_wall);
    let [height, differ] = seen(&engines.chain(TANKS.iter().map(Tank::skin)).collect::<Vec<_>>());
    report("ART-31", "parts by hand: height of the lowest digit", height);
    report("ART-31", "parts by hand: how much the two digits differ that are most alike", differ);
}

/// The supplied engine and tank, and twenty of each by chance.
#[test]
fn serial_numbers_on_parts_from_the_pack() {
    let mut dice = Dice::new(31);
    let mut shapes = Vec::new();
    for id in [pack::ENGINE, pack::TANK] {
        let family = pack::family(id);
        let any = std::iter::repeat_with(|| pack::by_chance(family, &mut dice)).map(|values| pack::shape_of(family, &values, pack::base()));
        shapes.push(pack::shape_of(family, &pack::design(family, &[]).expect("a family offers its own defaults"), pack::base()));
        shapes.extend(any.filter(|shape| build_physical(shape).is_ok()).take(20)); // not a limit: only what can exist has a number on it
    }
    let [height, differ] = seen(&shapes);
    report("ART-31", "parts from the pack: height of the lowest digit", height);
    report("ART-31", "parts from the pack: how much the two digits differ that are most alike", differ);
}

/// Names of agencies, companies, programs and what they built. A sample: whoever writes the blocklist has a longer one.
const REAL: &str = include_str!("../../data/real-marks.txt");

fn real_marks() -> impl Iterator<Item = &'static str> {
    REAL.lines().filter(|line| !line.starts_with('#') && !line.is_empty())
}

/// How somebody might write a name.
fn ways_to_write(name: &str) -> Vec<String> {
    let mut all = vec![name.to_string(), name.to_uppercase(), name.to_lowercase(), name.replace(' ', "-"), name.replace(' ', "")];
    all.extend([format!("{name} 12"), format!("Property of {name}"), format!("{name}, number 7"), format!(" {name} ")]);
    all
}

#[test]
fn a_real_mark_is_known() {
    let missed: Vec<String> = real_marks().flat_map(ways_to_write).filter(|name| !is_real_mark(name)).collect();
    println!("taken for ours: {missed:?}");
    report("ART-34", "real marks that aren't known, each written in nine ways", missed.len() as f64);
}

/// What the game writes on its parts, and words that only have the letters of a real mark in them.
const OURS: [&str; 36] = [
    "1",
    "7",
    "11",
    "128",
    "2027",
    "10467",
    "Oxygen",
    "OXYGEN",
    "Alcohol",
    "Peroxide",
    "Nitrogen",
    "Fill",
    "Drain",
    "Vent",
    "No step",
    "Liquid engine, block 3, number 11",
    "Tank, block 1, number 2",
    "base.liquid-engine",
    "base.tank",
    "liquid-engine",
    "lox",
    "ethanol75",
    "Dry side",
    "Danger",
    "Heliopause",
    "Mesa",
    "Nasal",
    "Bonasa",
    "Jaxartes",
    "Desaturated",
    "Pulaski",
    "Avionics",
    "Disrobe",
    "Presage",
    "Cassava",
    "Fesan",
];

#[test]
fn a_name_of_ours_is_no_real_mark() {
    let refused: Vec<&str> = OURS.into_iter().filter(|name| is_real_mark(name)).collect();
    println!("taken for real: {refused:?}");
    report("ART-34", "names of ours that are taken for real marks", refused.len() as f64);
}

/// The names, and what stands on the part.
#[test]
fn a_thousand_articles() {
    let mut dice = Dice::new(34);
    let families = [pack::ENGINE, pack::TANK].map(pack::family);
    let known: Vec<String> = real_marks().map(str::to_lowercase).collect();
    let mut marked = 0;
    for number in 1..=1000 {
        let family = *dice.one_of(&families);
        let shape = pack::shape_of(family, &pack::by_chance(family, &mut dice), pack::base());
        let words = shape.painted.into_iter().chain([number.to_string(), family.id.clone()]);
        marked += words.filter(|words| is_real_mark(words) || known.contains(&words.to_lowercase())).count();
    }
    report("ART-34", "names and markings of 1,000 articles by chance that are real marks", marked as f64);
}
