//! Every function of `helio-math` on 2 million fixed inputs and at the edges of the numbers.

use conformance_ground::Dice;
use helio_math::bernstein::Bernstein;
use helio_math::digest::Digest;
use helio_math::{DVec3, chance, chebyshev};

use crate::compare::NOT_OURS;
use crate::flights::Job;
use crate::machine::repository;
use crate::sheet::Answer;

/// docs/tech/07, section 3.
const INPUTS: u64 = 2_000_000;
/// One line of the sheet covers so many inputs.
pub const BLOCK: u64 = 5_000;
/// No function here takes more, and none gives more.
const MOST: usize = 16;

pub struct Function {
    pub name: &'static str,
    /// The usual range of each input. Every second input is any number at all instead, from 64 random bits.
    pub ranges: &'static [[f64; 2]],
    pub call: fn(&[f64]) -> [f64; 4],
}

const fn of(name: &'static str, ranges: &'static [[f64; 2]], call: fn(&[f64]) -> [f64; 4]) -> Function {
    Function { name, ranges, call }
}

fn one(x: f64) -> [f64; 4] {
    [x, 0.0, 0.0, 0.0]
}

fn whole(x: u64) -> [f64; 4] {
    [(x >> 32) as f64, x as u32 as f64, 0.0, 0.0]
}

fn three(v: DVec3) -> [f64; 4] {
    [v.x, v.y, v.z, 0.0]
}

fn vector(x: &[f64]) -> DVec3 {
    DVec3::new(x[0], x[1], x[2])
}

fn series(x: &[f64]) -> [f64; chebyshev::TERMS] {
    std::array::from_fn(|n| x[n + 1])
}

const TURNS: &[[f64; 2]] = &[[-1000.0, 1000.0]];
const SMALL: [f64; 2] = [-1.0, 1.0];
const SERIES: &[[f64; 2]] = &[SMALL; 1 + chebyshev::TERMS];
const VECTORS: &[[f64; 2]] = &[[-1e12, 1e12]; 6];

/// `lib.rs` of helio-math first, in its order, then its modules.
pub const OURS: [Function; 32] = [
    of("sqrt", &[[0.0, 1e12]], |x| one(helio_math::sqrt(x[0]))),
    of("exp", &[[-50.0, 50.0]], |x| one(helio_math::exp(x[0]))),
    of("log", &[[0.0, 1000.0]], |x| one(helio_math::log(x[0]))),
    of("log10", &[[0.0, 1000.0]], |x| one(helio_math::log10(x[0]))),
    of("sin", TURNS, |x| one(helio_math::sin(x[0]))),
    of("cos", TURNS, |x| one(helio_math::cos(x[0]))),
    of("tan", TURNS, |x| one(helio_math::tan(x[0]))),
    of("atan", &[[-10.0, 10.0]], |x| one(helio_math::atan(x[0]))),
    of("sinh", &[[-20.0, 20.0]], |x| one(helio_math::sinh(x[0]))),
    of("cosh", &[[-20.0, 20.0]], |x| one(helio_math::cosh(x[0]))),
    of("tanh", &[[-20.0, 20.0]], |x| one(helio_math::tanh(x[0]))),
    of("cbrt", &[[-1e6, 1e6]], |x| one(helio_math::cbrt(x[0]))),
    of("floor", &[[-1e6, 1e6]], |x| one(helio_math::floor(x[0]))), // not a limit: a function that is compared
    of("pow", &[[0.0, 100.0], [-20.0, 20.0]], |x| one(helio_math::pow(x[0], x[1]))),
    of("atan2", &[SMALL, SMALL], |x| one(helio_math::atan2(x[0], x[1]))),
    of("min", &[SMALL, SMALL], |x| one(helio_math::min(x[0], x[1]))), // not a limit: a function that is compared
    of("max", &[SMALL, SMALL], |x| one(helio_math::max(x[0], x[1]))), // not a limit: a function that is compared
    of("clamp", &[SMALL, SMALL, SMALL], |x| one(helio_math::clamp(x[0], x[1], x[2]))), // not a limit: a function that is compared
    of("lerp", &[[-1e6, 1e6], [-1e6, 1e6], [0.0, 1.0]], |x| one(helio_math::lerp(x[0], x[1], x[2]))),
    of("vectors: sum, difference and product", VECTORS, |x| three((vector(x) + vector(&x[3..])) * x[0] - vector(&x[3..]))),
    of("vectors: cross product", VECTORS, |x| three(vector(x).cross(vector(&x[3..])))),
    of("vectors: dot product and lengths", VECTORS, |x| {
        let (a, b) = (vector(x), vector(&x[3..]));
        [a.dot(b), a.length(), b.length_squared(), (-a).largest()]
    }),
    of("chance: bits", &[SMALL; 3], |x| whole(chance::bits(x[0].to_bits(), x[1].to_bits(), x[2].to_bits()))),
    of("chance: even", &[SMALL; 3], |x| one(chance::even(x[0].to_bits(), x[1].to_bits(), x[2].to_bits()))),
    of("chance: normal", &[SMALL; 3], |x| one(chance::normal(x[0].to_bits(), x[1].to_bits(), x[2].to_bits() >> 1))),
    of("chance: wander", &[SMALL, SMALL, [0.0, 1e6], [0.01, 100.0]], |x| one(chance::wander(x[0].to_bits(), x[1].to_bits(), x[2], x[3]))),
    of("chebyshev: value", SERIES, |x| one(chebyshev::value(&series(x), x[0]))),
    of("chebyshev: derivatives", SERIES, |x| {
        let [value, first, second] = chebyshev::derivatives(&series(x), x[0]);
        [value, first, second, 0.0]
    }),
    of("bernstein: from a series", SERIES, |x| {
        let p = Bernstein::from_chebyshev(&series(x));
        let (low, high) = p.bounds();
        [p.at(x[0]), low, high, p.sign_changes() as f64]
    }),
    of("bernstein: through values", SERIES, |x| {
        let (p, q) = (Bernstein::through(&x[1..6]), Bernstein::through(&x[6..10]));
        let (before, after) = p.times(&q).minus(&p.slope().scaled(x[10])).split(x[0]);
        [before.at(x[11]), after.at(x[12]), p.part(x[13], x[14]).plus_constant(x[1]).at(x[0]), q.times_from_start().plus(&p.times_to_end()).at(x[2])]
    }),
    of("bernstein: signs", SERIES, |x| {
        let p = Bernstein::from_chebyshev(&series(x));
        // not a limit: a yes, a no and neither as three numbers to compare
        let told = |is: Option<bool>| is.map_or(2.0, |is| f64::from(u8::from(is)));
        [told(p.starts_above()), told(p.ends_above()), f64::from(u8::from(p.starts_rising())), Bernstein::constant(x[0]).at(x[1])]
    }),
    of("digest", &[SMALL; 4], |x| {
        let mut digest = Digest::default();
        digest.numbers(&x[..3]);
        digest.text(&format!("{:x}", x[3].to_bits()));
        whole(digest.finish())
    }),
];

/// The same with the library of the system. They show that other machines do differ, and that we would see it.
const SYSTEMS: [Function; 9] = [
    of("exp", &[[-50.0, 50.0]], |x| one(x[0].exp())),
    of("log", &[[0.0, 1000.0]], |x| one(x[0].ln())),
    of("sin", TURNS, |x| one(x[0].sin())),
    of("cos", TURNS, |x| one(x[0].cos())),
    of("tan", TURNS, |x| one(x[0].tan())),
    of("tanh", &[[-20.0, 20.0]], |x| one(x[0].tanh())),
    of("pow", &[[0.0, 100.0], [-20.0, 20.0]], |x| one(x[0].powf(x[1]))),
    of("atan2", &[SMALL, SMALL], |x| one(x[0].atan2(x[1]))),
    of("hypot", &[SMALL, SMALL], |x| one(x[0].hypot(x[1]))),
];

/// Where a function may do something else than in between: zeros, the smallest and largest numbers, infinities, what is no
/// number, the ends of the range of `exp`, and angles that are hard to reduce.
const EDGES: [f64; 40] = [
    0.0,
    -0.0,
    5e-324,
    -5e-324,
    2.225_073_858_507_201e-308,
    f64::MIN_POSITIVE,
    -f64::MIN_POSITIVE,
    1e-300,
    1e-20,
    7.450_580_596_923_828e-9,
    0.5,
    -0.5,
    std::f64::consts::FRAC_PI_4,
    0.999_999_999_999_999_9,
    1.0,
    1.000_000_000_000_000_2,
    -1.0,
    std::f64::consts::FRAC_PI_2,
    2.0,
    -2.0,
    3.0,
    std::f64::consts::E,
    std::f64::consts::PI,
    std::f64::consts::TAU,
    10.0,
    88.0,
    709.782_712_893_384,
    709.782_712_893_384_1,
    -708.396_418_532_264_1,
    -745.133_219_101_941_2,
    1024.0,
    4_503_599_627_370_495.5,
    9_007_199_254_740_991.0,
    1e22,
    5.319_372_648_326_541e255,
    f64::MAX,
    f64::MIN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
];

/// The bits of a number. What is not a number has the same ones here on every machine: Intel's processors set the sign of a
/// new one and ARM's don't, and no rule of arithmetic says which.
fn bits(x: f64) -> u64 {
    if x.is_nan() { f64::NAN.to_bits() } else { x.to_bits() }
}

fn hex(numbers: &[f64]) -> String {
    numbers.iter().map(|x| format!("{:016x}", bits(*x))).collect::<Vec<_>>().join(" ")
}

/// A fingerprint that shares no code with the one of the game, which is compared here itself (after FNV-1a).
/// One word that differs always gives another end, because every step can be undone.
struct Print(u64);

impl Print {
    fn new() -> Print {
        Print(0xcbf2_9ce4_8422_2325)
    }

    fn word(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(23);
    }

    fn told(&self) -> String {
        format!("{:016x}", self.0)
    }
}

/// The same for text.
pub fn fingerprint(texts: &[String]) -> String {
    let mut print = Print::new();
    for text in texts {
        print.word(text.len() as u64);
        text.bytes().for_each(|byte| print.word(byte.into()));
    }
    print.told()
}

/// The inputs with this number. Only whole numbers, sums, products and quotients make them, which every machine rounds alike.
fn inputs(ranges: &[[f64; 2]], number: u64) -> [f64; MOST] {
    let mut dice = Dice(number.wrapping_mul(0xd134_2543_de82_ef95));
    let mut all = [0.0; MOST];
    for (input, [low, high]) in all.iter_mut().zip(ranges) {
        *input = if number.is_multiple_of(2) { f64::from_bits(dice.bits()) } else { dice.between(*low, *high) };
    }
    all
}

/// The inputs and results of one block, for a look at what differs in it.
pub fn values(function: &Function, block: u64) -> Vec<String> {
    let count = function.ranges.len();
    let line = |number| {
        let given = inputs(function.ranges, number);
        format!("{number}\t{}\t{}", hex(&given[..count]), hex(&(function.call)(&given[..count])))
    };
    (block * BLOCK..(block + 1) * BLOCK).map(line).collect()
}

pub fn block(function: &Function, block: u64) -> String {
    let mut print = Print::new();
    let count = function.ranges.len();
    for number in block * BLOCK..(block + 1) * BLOCK {
        (function.call)(&inputs(function.ranges, number)[..count]).iter().for_each(|x| print.word(bits(*x)));
    }
    print.told()
}

/// The results at the edges: every edge for one input, every pair of them for two, and so on for the first three inputs.
fn edges(function: &Function, first: f64) -> Vec<f64> {
    let count = function.ranges.len();
    let others = |input: usize| if input + 1 > count { &EDGES[..1] } else { &EDGES[..] }; // not a limit: whether there is such an input
    let mut all = Vec::new();
    for second in others(1) {
        for third in others(2) {
            // Inputs after the third get the first three again.
            let given: [f64; MOST] = std::array::from_fn(|n| [first, *second, *third][n % 3]);
            all.extend((function.call)(&given[..count]));
        }
    }
    all
}

fn compared(name: String, function: &Function) -> Vec<Answer> {
    let of_block = |n: u64| Answer::new(&name, &format!("block {n}"), &format!("{BLOCK} inputs from {}", n * BLOCK), block(function, n));
    let at_edge = |edge: &f64| {
        let results = edges(function, *edge);
        let mut print = Print::new();
        results.iter().for_each(|x| print.word(bits(*x)));
        let is = if function.ranges.len() == 1 { hex(&results[..1]) } else { print.told() };
        Answer::new(&name, "edges", &format!("from {edge:?}"), is)
    };
    EDGES.iter().map(at_edge).chain((0..INPUTS / BLOCK).map(of_block)).collect()
}

/// The functions in `lib.rs` of helio-math that `OURS` leaves out. A change that adds one must not wait for this list, so they
/// are only named.
pub fn untried() -> Result<Vec<String>, String> {
    let file = "crates/helio-math/src/lib.rs";
    let text = std::fs::read_to_string(repository().join(file)).map_err(|e| format!("{file}: {e}"))?;
    let listed = text.lines().filter_map(|line| line.strip_prefix("unary!(")?.strip_suffix(");")).flat_map(|names| names.split(", "));
    let written = text.lines().filter_map(|line| line.strip_prefix("pub fn ")?.split_once('(')).map(|(name, _)| name);
    let all = listed.chain(written).filter(|name| OURS.iter().all(|function| function.name != *name));
    Ok(all.map(String::from).collect())
}

/// The name of a function of ours in a sheet.
pub fn name(function: &Function) -> String {
    format!("helio-math {}", function.name)
}

pub fn jobs() -> impl Iterator<Item = Job> {
    let ours = OURS.into_iter().map(|function| -> Job { Box::new(move || Ok(compared(name(&function), &function))) });
    let systems = SYSTEMS.into_iter().map(|function| -> Job { Box::new(move || Ok(compared(format!("{NOT_OURS}{}", function.name), &function))) });
    ours.chain(systems)
}
