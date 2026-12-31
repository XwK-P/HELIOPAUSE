//! What CON-03 asks of a design at the ends of its ranges.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use conformance_register::largest;
use helio_content::{Draft, DraftPart, Family, OpenPart};
use helio_shape::article::{Level, Physical, build_mesh, build_physical};

use crate::contour::least_length;
use crate::dice::Dice;
use crate::pack::{self, Values, number};
use crate::skin::{NOT_BUILT, Skin};

pub const LEVELS: [Level; 5] = [Level::Touch, Level::Near, Level::Middle, Level::Far, Level::Farthest];

/// Every pair of extremes, and 1,000 designs by chance.
pub fn designs(family: &Family, seed: u64) -> Vec<Values> {
    let mut dice = Dice::new(seed);
    let mut all = pack::pairs_of_extremes(family);
    all.extend((0..1000).map(|_| pack::by_chance(family, &mut dice)));
    all
}

/// Why this design can't exist, by the formulas of docs/design/articles/03, section 3.11, and 04, section 4.6.
pub fn impossible(family: &Family, values: &Values) -> Option<&'static str> {
    let of = |name: &str| number(family, values, name);
    let (id, room) = match family.id.as_str() {
        pack::ENGINE => ("chamber-too-short", of("characteristic_length") - least_length(of("throat_diameter"), of("contraction_ratio"))),
        pack::TANK => ("outlet-too-wide", of("diameter") / 2.0 - of("outlet_diameter")),
        other => panic!("nothing is known of {other}"),
    };
    // Exactly half as wide isn't wider, and rounding mustn't say otherwise.
    (room < -1e-9).then_some(id) // not a limit: which designs the documents call impossible
}

/// What was found at one design, or at many.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// It is refused, and the documents give no reason, or it isn't, and they give one.
    pub against_the_rule: usize,
    /// Levels that are drawn all the same.
    pub drawn: usize,
    /// By level.
    pub open_edges: [f64; 5],
    /// How far seams and the number lie before what they are on, and how far behind, m.
    pub seams: [f64; 2],
    pub points: usize,
    /// Fields of what physics gets that are no number.
    pub no_numbers: usize,
    pub impossible: usize,
}

impl Found {
    fn add(&mut self, other: &Found) {
        self.against_the_rule += other.against_the_rule;
        self.drawn += other.drawn;
        self.open_edges.iter_mut().zip(other.open_edges).for_each(|(all, more)| *all += more);
        self.seams = [0, 1].map(|i| largest([self.seams[i], other.seams[i]]));
        self.points += other.points;
        self.no_numbers += other.no_numbers;
        self.impossible += other.impossible;
    }
}

/// With this painted on it.
pub fn look_at(family: &Family, values: &Values, painted: Option<&str>, points: &[&str]) -> Found {
    let mut shape = pack::shape_of(family, values, pack::base());
    shape.painted = painted.map(String::from).into_iter().collect();
    let physical = build_physical(&shape);
    let meshes = LEVELS.map(|level| build_mesh(&shape, level));
    let why = impossible(family, values);
    let mut found = Found { impossible: usize::from(why.is_some()), ..Found::default() };
    found.against_the_rule = usize::from(physical.as_ref().err().map(|error| error.id.as_str()) != why);
    if why.is_some() {
        found.drawn = meshes.iter().filter(|mesh| mesh.is_ok()).count(); // not a limit: counts what must not be there
        return found;
    }
    let closed = meshes.map(|mesh| mesh.map_or(NOT_BUILT, |mesh| Skin::of(&mesh).closed()));
    found.open_edges = closed.map(|closed| closed.open_edges);
    found.seams = [largest(closed.map(|closed| closed.before)), largest(closed.map(|closed| closed.behind))];
    found.no_numbers = physical.as_ref().map_or(1, no_numbers); // not a limit: what isn't built counts as one
    let there: Vec<String> = physical.map_or(Vec::new(), |physical| physical.attach.into_iter().map(|point| point.id).collect());
    found.points = differ(there, points.iter().map(ToString::to_string).collect());
    found
}

/// How many fields are no number or have no end. A barrel of no length has no volume, and dividing by that gives one.
fn no_numbers(physical: &Physical) -> usize {
    let mut all: Vec<f64> = Vec::new();
    for element in &physical.elements {
        all.extend([element.mass, element.wall_volume, element.outer_area, element.inner_area]);
        all.extend(element.center.to_array().into_iter().chain(element.second_moments));
        all.extend(element.fill.iter().flat_map(|(height, volume, middle)| [*height, *volume].into_iter().chain(middle.to_array())));
    }
    all.extend(physical.stations.iter().flat_map(|station| [station.along, station.section, station.thickness].into_iter().chain(station.second_moments)));
    all.extend(physical.collision.iter().flat_map(|piece| piece.iter().flat_map(|corner| corner.to_array())));
    all.extend(physical.attach.iter().flat_map(|point| point.at.to_array().into_iter().chain(point.axis.to_array()).chain([point.diameter])));
    all.iter().filter(|number| !number.is_finite()).count() // not a limit: counts what is no number
}

/// How many names stand in only one of two lists. A name that one of them has twice is one more.
pub fn differ(mut one: Vec<String>, mut other: Vec<String>) -> usize {
    one.sort();
    other.sort();
    let missing = |from: &[String], of: &[String]| of.iter().filter(|name| !from.contains(name)).count();
    let all = missing(&one, &other) + missing(&other, &one);
    if all == 0 { one.len().abs_diff(other.len()) } else { all }
}

/// One design in so many has a number painted on it, because that takes longer than all the rest.
const NUMBERED: usize = 20;

/// The same for all of them, on as many threads as the machine has.
pub fn look_at_all(family: &Family, designs: &[Values], points: &[&str]) -> Found {
    let all = Mutex::new(Found::default());
    let designs: Vec<(usize, &Values)> = designs.iter().enumerate().collect();
    each(&designs, |(i, values)| {
        let found = look_at(family, values, (i % NUMBERED == 0).then_some("7"), points);
        all.lock().expect("no other thread has failed").add(&found);
    });
    all.into_inner().expect("no thread has failed")
}

/// Does something with every design, on as many threads as the machine has.
pub fn each<T: Sync>(all: &[T], act: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        // not a limit: how many threads
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                while let Some(one) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
                    act(one);
                }
            });
        }
    });
}

/// Whether `settle` or `design` gives this reason for the design as a draft.
pub fn is_refused(family: &Family, values: &Values, why: &str) -> bool {
    let part = OpenPart { family: family.id.clone(), values: values.clone(), ..OpenPart::default() };
    let draft = Draft { parts: vec![(String::new(), DraftPart::Open(part))], ..Draft::default() };
    let reasons = match helio_design::settle(pack::base(), &draft) {
        Ok(settled) => helio_design::design(pack::base(), &settled, None, &helio_belief::Known::default()).reasons,
        Err(reasons) => reasons,
    };
    reasons.iter().any(|reason| reason.id == why)
}
