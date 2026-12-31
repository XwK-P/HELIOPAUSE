//! A fixed list of shapes and what each comes out as, for CON-01. `conformance/same-bits` puts the answers of every machine
//! side by side, and the test `prints` asks one machine again and again.

use std::panic::{AssertUnwindSafe, catch_unwind};

use helio_math::DVec3;
use helio_shape::Mesh;
use helio_shape::article::{Piece, Primitive, Profile, ShapeDef, build_mesh, build_physical};

use crate::articles::{DESIGNS, TANKS, part, piece, pipe, solid, wall};
use crate::dice::Dice;
use crate::extremes::LEVELS;
use crate::pack;

/// One word that differs always gives another end, because every step can be undone (after FNV-1a).
struct Print(u64);

impl Print {
    fn new() -> Print {
        Print(0xcbf2_9ce4_8422_2325)
    }

    fn word(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23);
    }

    fn text(&mut self, text: &str) {
        self.word(text.len() as u64);
        text.bytes().for_each(|byte| self.word(byte.into()));
    }

    fn told(&self) -> String {
        format!("{:016x}", self.0)
    }
}

fn of_text(text: &str) -> String {
    let mut print = Print::new();
    print.text(text);
    print.told()
}

/// To the last bit. What is not a number is one thing, because no rule of arithmetic sets its bits.
fn of_mesh(mesh: &Mesh) -> String {
    let mut print = Print::new();
    let bits = |x: f32| u64::from(if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() });
    print.word(mesh.vertices.len() as u64);
    for vertex in &mesh.vertices {
        vertex.position.into_iter().chain(vertex.normal).chain(vertex.uv).chain([vertex.wire]).for_each(|x| print.word(bits(x)));
        print.word(u64::from(vertex.material) << 32 | u64::from(vertex.seed));
    }
    mesh.indices.iter().for_each(|&index| print.word(index.into()));
    print.word(mesh.reflected.into());
    print.told()
}

/// The answer where nothing was built.
pub const NOT_BUILT: &str = "not built";

/// What is built of a shape, in the order of [`PARTS`].
pub type Prints = [String; 6];
pub const PARTS: [&str; 6] = ["physical", "touch", "near", "middle", "far", "farthest"];

/// One of the parts of a shape, which all can exist, so an error is no answer. `Debug` writes every digit that a number needs.
pub fn print(shape: &ShapeDef, part: usize) -> String {
    match part.checked_sub(1) {
        None => build_physical(shape).map_or(NOT_BUILT.into(), |physical| of_text(&format!("{physical:?}"))),
        Some(level) => build_mesh(shape, LEVELS[level]).map_or(NOT_BUILT.into(), |mesh| of_mesh(&mesh)),
    }
}

/// The shapes that no file describes. Their sizes are sums and products, which every machine rounds alike. The mathematics of
/// the system would give the machines different questions.
pub fn by_hand() -> Vec<(String, ShapeDef)> {
    let mut dice = Dice::new(1);
    let mut all = Vec::new();
    let steps = DVec3::new(0.25, -0.5, 0.125);
    let axes = [DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 0.0, -1.0), DVec3::new(0.6, 0.0, 0.8), DVec3::new(-0.48, 0.6, 0.64)];
    for (i, axis) in (1..).zip([axes, axes].concat()) {
        let mut size = |low: f64, high: f64| dice.between(low, high);
        let at = steps * size(-2.0, 2.0);
        let throat = size(0.02, 0.5);
        let profiles = [
            ("cylinder", Profile::Cylinder { diameter: size(0.05, 4.0), length: size(0.05, 6.0) }),
            ("cone", Profile::Cone { from: size(0.05, 4.0), to: size(0.05, 4.0), length: size(0.1, 5.0) }),
            ("dome", Profile::Dome { diameter: size(0.1, 5.0), aspect: size(0.3, 1.0) }),
            ("bell", Profile::Bell { throat, exit: throat * size(1.5, 12.0), length_percent: size(60.0, 100.0) }),
            ("chamber", Profile::Chamber { throat, contraction: size(1.5, 5.0), length: throat * size(1.5, 5.0) }),
            ("points", Profile::Points([0.0, 0.2, 0.5, 0.9].map(|along| [along, size(0.1, 0.6)]).to_vec())),
        ];
        for (name, profile) in profiles {
            all.push((format!("{name} {i}: wall"), part(vec![Piece { offset: size(0.0, 0.01), ..wall(name, profile.clone(), size(0.001, 0.01), at, axis) }])));
            all.push((format!("{name} {i}: solid"), part(vec![solid(name, profile, at, axis)])));
        }
        let diameter = size(0.01, 0.2);
        let mut on = DVec3::ZERO;
        let path: Vec<DVec3> = [DVec3::ZERO, DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 0.75, 0.5), DVec3::new(0.5, -0.25, 1.0)]
            .into_iter()
            .map(|way| {
                on += way * (diameter * size(12.0, 40.0));
                on
            })
            .collect();
        all.push((format!("pipe {i}: wall"), part(vec![pipe("pipe", diameter, Some(diameter * 0.1), diameter * 2.0, path.clone())])));
        all.push((format!("pipe {i}: rod"), part(vec![pipe("pipe", diameter, None, diameter * 2.0, path)])));
        let block = [size(0.1, 2.0), size(0.1, 1.0), size(0.02, 0.05)];
        let blocks = [
            ("flange", Primitive::Flange { diameter: size(0.1, 1.0), bolts: 4 * i }),
            ("plate", Primitive::Plate { size: block, bevel: size(0.0, 0.005) }),
            ("bracket", Primitive::Bracket { size: block, ribs: i }),
        ];
        for (name, primitive) in blocks {
            all.push((format!("{name} {i}"), part(vec![Piece { primitive, thickness: Some(0.01), ..piece(name, at, axis) }])));
        }
    }
    all.extend(assemblies());
    all
}

/// Of a bolt, between two of them, and the width of a plate.
const DETAIL: [f64; 3] = [0.012, 5.0, 1.2];

/// Three hot walls and two tanks, each with its number and its seams.
fn assemblies() -> Vec<(String, ShapeDef)> {
    let x = DVec3::new(1.0, 0.0, 0.0);
    let number = |mut shape: ShapeDef, painted: &str| {
        shape.painted = vec![painted.into()];
        shape.detail = DETAIL;
        shape
    };
    let engine = |throat: f64, exit: f64, contraction: f64, length: f64, thickness: f64| {
        let chamber = wall("chamber_wall", Profile::Chamber { throat, contraction, length }, thickness, DVec3::new(-length, 0.0, 0.0), x);
        part(vec![chamber, wall("bell_wall", Profile::Bell { throat, exit, length_percent: 80.0 }, thickness, DVec3::ZERO, x)])
    };
    let tank = |diameter: f64, length: f64, skin: f64| {
        let dome = Profile::Dome { diameter, aspect: 0.7 };
        let lower = wall("domes", dome.clone(), skin, DVec3::ZERO, -x);
        let barrel = wall("barrel", Profile::Cylinder { diameter, length }, skin, DVec3::ZERO, x);
        part(vec![barrel, lower, wall("domes", dome, skin, DVec3::new(length, 0.0, 0.0), x)])
    };
    vec![
        ("engine 1".into(), number(engine(0.24, 0.48, 3.0, 0.389, 0.0025), "7")),
        ("engine 2".into(), number(engine(0.12, 0.24, 3.0, 0.361, 0.0025), "128")),
        ("engine 3".into(), number(engine(0.3, 0.735, 3.0, 0.406, 0.0031), "31")),
        ("tank 1".into(), number(tank(1.1, 1.12, 0.0016), "1")),
        ("tank 2".into(), number(tank(3.6, 11.0, 0.004), "24")),
    ]
}

/// The ten designs of docs/design/articles/03, section 3.12, and the two supplied tanks, out of the family files that ship.
pub fn from_the_pack() -> Vec<(String, ShapeDef)> {
    let [engine, tank] = [pack::ENGINE, pack::TANK].map(pack::family);
    let engines = DESIGNS.iter().map(|design| (engine, format!("design {}", design.name), design.picks()));
    let tanks = TANKS.iter().map(|design| (tank, format!("tank for {}", design.contents), design.picks()));
    let shape = |(family, name, picks): (_, String, Vec<_>)| {
        let values = pack::design(family, &picks).expect("the family has these values");
        let mut shape = pack::shape_of(family, &values, pack::base());
        shape.painted = vec!["7".into()];
        (name, shape)
    };
    engines.chain(tanks).map(shape).collect()
}

/// What this machine makes of the whole list: the name of a shape, what was asked and the answer. What can't be built yet, or
/// breaks off, is an answer too, so a machine that has less than the others stands out.
pub fn answers() -> Vec<(String, &'static str, String)> {
    let by_hand = by_hand();
    // With another list the same names mean something else.
    let content = of_text(&format!("{by_hand:?}"));
    let mut answers = vec![("the list".into(), "content", content)];
    // One broken piece breaks them all as long as nothing is built, and once is enough to say so.
    let is_built = catch(|| print(&by_hand[0].1, 0)).is_some();
    let from_the_pack = catch(from_the_pack).unwrap_or_default(); // not a limit: without the pack its answer says so
    answers.push(("the pack".into(), "shapes", if from_the_pack.is_empty() { NOT_BUILT.into() } else { from_the_pack.len().to_string() }));
    for (name, shape) in by_hand.iter().chain(&from_the_pack) {
        for (part, what) in PARTS.iter().enumerate() {
            let answer = if is_built { catch(|| print(shape, part)) } else { None };
            answers.push((name.clone(), what, answer.unwrap_or_else(|| NOT_BUILT.into())));
        }
    }
    answers
}

fn catch<T>(act: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(act)).ok()
}
