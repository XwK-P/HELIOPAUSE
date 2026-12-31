//! ART-31 and ART-34: a serial number that can be read, and no mark of a real maker.

use std::sync::Mutex;

use conformance_register::{largest, report, smallest};
use conformance_stand_console::articles::{DESIGNS, TANKS, X};
use conformance_stand_console::dice::Dice;
use conformance_stand_console::extremes::{LEVELS, each};
use conformance_stand_console::look::{Letter, letter, level};
use conformance_stand_console::pack;
use conformance_stand_console::prints::by_hand;
use conformance_stand_console::skin::{Skin, painted};
use helio_math::DVec3;
use helio_shape::article::{Level, ShapeDef, build_mesh, is_real_mark};

/// A quarter of 1080 rows.
const HIGH: f64 = 1080.0 / 4.0;

/// A part, and what is up where it stands: an engine hangs with its exit down, and a tank's x axis goes up.
type Standing = (ShapeDef, DVec3);

/// How high and how wide this part is, m.
fn size(shape: &ShapeDef) -> [f64; 2] {
    let size = Skin::of(&build_mesh(shape, Level::Near).expect("this part can exist")).size();
    [size.x, largest([size.y, size.z])]
}

/// Up to so many times as high as wide, a part has room for digits of 9 pixels. On a thinner one a third of its width is asked for,
/// which is the same here (docs/direction/10-art).
const SLENDER: f64 = 10.0;

fn is_thin(shape: &ShapeDef) -> bool {
    let [high, wide] = size(shape);
    high > SLENDER * wide // not a limit: which of the check's two sizes is less
}

/// Each digit as it is seen on this part, which stands upright and fills a quarter of the picture's height. One that is thinner is
/// seen from nearer, so that it is as wide in the picture as one that is just wide enough.
fn digits(part: &Standing, at: Option<Level>) -> Vec<Option<Letter>> {
    (0..10).map(|digit| painted_with(part, &digit.to_string(), at)).collect()
}

/// A number on this part, at the level that the renderer shows from there or at another one.
fn painted_with((shape, up): &Standing, number: &str, at: Option<Level>) -> Option<Letter> {
    // Its size doesn't change with the level or the number by more than a hair.
    let [high, wide] = size(shape);
    let pixel = high.min(SLENDER * wide) / HIGH; // not a limit: from how near one looks at it
    let shape = ShapeDef { painted: vec![number.into()], ..shape.clone() };
    letter(&Skin::of(&build_mesh(&shape, at.unwrap_or(level(pixel))).expect("this part can exist")), *up, pixel) // not a limit: the level that is shown there
}

#[derive(Default)]
struct Seen {
    /// In pixels. A digit that nobody sees has none.
    heights: Vec<f64>,
    /// By how much each two digits differ. One that nobody sees is like any other.
    differ: Vec<f64>,
    /// How far the ink of a 7 lies above the middle, and that of a 3 to the right of it.
    above: Vec<f64>,
    right: Vec<f64>,
    /// How much farther to the right a 9 has the ink of its upper half than a 6, and a 2 than a 5.
    nine: Vec<f64>,
    two: Vec<f64>,
}

fn seen(shapes: &[Standing], at: Option<Level>) -> Seen {
    let all = Mutex::new(Seen::default());
    each(shapes, |shape| {
        let digits = digits(shape, at);
        let mut seen = all.lock().expect("no other thread has failed");
        seen.heights.extend(digits.iter().map(|digit| digit.as_ref().map_or(0.0, |digit| digit.height))); // not a limit: see above
        for (i, one) in digits.iter().enumerate() {
            seen.differ.extend(digits[i + 1..].iter().map(|other| one.as_ref().zip(other.as_ref()).map_or(0.0, |(one, other)| one.differs(other)))); // not a limit: see above
        }
        let off_middle = |digit: usize| digits[digit].as_ref().map_or([f64::NAN; 2], |digit| digit.off_middle);
        seen.above.push(off_middle(7)[0]);
        seen.right.push(off_middle(3)[1]);
        let upper = |digit: usize| digits[digit].as_ref().map_or(f64::NAN, |digit| digit.upper_right);
        seen.nine.push(upper(9) - upper(6));
        seen.two.push(upper(2) - upper(5));
    });
    all.into_inner().expect("no thread has failed")
}

/// The ten engines without pumps and the two tanks without lines.
fn parts_by_hand() -> Vec<Standing> {
    let engines = DESIGNS.iter().map(|engine| (engine.hot_wall(), -X));
    engines.chain(TANKS.iter().map(|tank| (tank.skin(), X))).collect()
}

#[test]
fn serial_numbers_on_parts_by_hand() {
    let seen = seen(&parts_by_hand(), None);
    report("ART-31", "parts by hand: height of the lowest digit", smallest(seen.heights));
    report("ART-31", "parts by hand: how much the two digits differ that are most alike", smallest(seen.differ));
    report("ART-31", "parts by hand: how far above the middle a 7 has its ink, as a share of its height", smallest(seen.above));
    report("ART-31", "parts by hand: how far to the right a 3 has its ink, as a share of its height", smallest(seen.right));
    report("ART-31", "parts by hand: how much farther to the right a 9 has the ink of its upper half than a 6", smallest(seen.nine));
    report("ART-31", "parts by hand: how much farther to the right a 2 has the ink of its upper half than a 5", smallest(seen.two));
}

/// A number of several digits, and a number beside a word. How large each of several is isn't asked.
#[test]
fn more_than_one_digit() {
    let ink = |shape: &ShapeDef, words: &[&str]| {
        let shape = ShapeDef { painted: words.iter().map(ToString::to_string).collect(), ..shape.clone() };
        let paint = painted(&Skin::of(&build_mesh(&shape, Level::Near).expect("this part can exist")));
        paint.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0).sum::<f64>()
    };
    let (mut two, mut beside, mut differ) = (Vec::new(), Vec::new(), Vec::new());
    for part in parts_by_hand() {
        two.push(ink(&part.0, &["11"]) / ink(&part.0, &["1"]));
        beside.push(ink(&part.0, &["7", "OXYGEN"]) / ink(&part.0, &["7"]));
        let [one, other] = ["12", "13"].map(|number| painted_with(&part, number, None));
        differ.push(one.zip(other).map_or(0.0, |(one, other)| one.differs(&other))); // not a limit: one that nobody sees is like any other
    }
    report("ART-31", "parts by hand: how many times the ink of a 1 an 11 has", smallest(two));
    report("ART-31", "parts by hand: how many times the ink of a 7 a 7 and a word have", smallest(beside));
    report("ART-31", "parts by hand: how much a 12 and a 13 differ", smallest(differ));
}

/// The two finest levels leave nothing out, so a number that can be seen from afar doesn't go away when somebody comes nearer.
#[test]
fn serial_numbers_from_near() {
    let numbered: Vec<ShapeDef> = by_hand().into_iter().map(|(_, shape)| shape).filter(|shape| !shape.painted.is_empty()).collect();
    let is_missing = |shape: &&ShapeDef| LEVELS[..2].iter().any(|level| build_mesh(shape, *level).map_or(true, |mesh| painted(&Skin::of(&mesh)).is_empty()));
    report("ART-31", "parts by hand whose number is missing at one of the two finest levels", numbered.iter().filter(is_missing).count() as f64);
    let parts = [(DESIGNS[0].hot_wall(), -X), (TANKS[0].skin(), X)];
    let seen = LEVELS[..2].iter().map(|level| seen(&parts, Some(*level)));
    let (heights, differ): (Vec<_>, Vec<_>) = seen.map(|seen| (smallest(seen.heights), smallest(seen.differ))).unzip();
    report("ART-31", "an engine and a tank by hand at the two finest levels: height of the lowest digit", smallest(heights));
    report("ART-31", "an engine and a tank by hand at the two finest levels: how much the two digits differ that are most alike", smallest(differ));
}

/// So many designs by chance are looked through for the next part. As a rule two or three are enough.
const TRIES: usize = 1000;

/// The supplied engine and tank, ten of each by chance that have room for a digit of 9 pixels, and five of each that are thinner.
#[test]
fn serial_numbers_on_parts_from_the_pack() {
    let mut dice = Dice::new(31);
    let (mut wide, mut thin) = (Vec::new(), Vec::new());
    for (id, up) in [(pack::ENGINE, -X), (pack::TANK, X)] {
        let family = pack::family(id);
        let own = pack::shape_of(family, &pack::design(family, &[]).expect("a family offers its own defaults"), pack::base());
        wide.push((own, up));
        let mut by_chance = |thin: bool| {
            let mut designs = std::iter::repeat_with(|| pack::shape_of(family, &pack::by_chance(family, &mut dice), pack::base())).take(TRIES);
            // not a limit: some designs can't exist, which CON-03 judges
            let found = designs.find(|shape| build_mesh(shape, Level::Near).is_ok() && is_thin(shape) == thin);
            (found.expect("among so many designs is one that can be built and is as slender as that"), up)
        };
        wide.extend((0..10).map(|_| by_chance(false)));
        thin.extend((0..5).map(|_| by_chance(true)));
    }
    let thin = seen(&thin, None);
    // A third of the width takes 9 pixels there, so all of it takes 27.
    let share = smallest(thin.heights) * SLENDER / HIGH;
    report("ART-31", "thinner parts from the pack: height of the lowest digit, as a share of the part's width", share);
    let mut seen = seen(&wide, None);
    report("ART-31", "parts from the pack up to ten times as high as wide: height of the lowest digit", smallest(seen.heights));
    seen.differ.extend(thin.differ);
    seen.above.extend(thin.above);
    seen.right.extend(thin.right);
    report("ART-31", "parts from the pack: how much the two digits differ that are most alike", smallest(seen.differ));
    report("ART-31", "parts from the pack: how far above the middle a 7 has its ink, as a share of its height", smallest(seen.above));
    report("ART-31", "parts from the pack: how far to the right a 3 has its ink, as a share of its height", smallest(seen.right));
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
