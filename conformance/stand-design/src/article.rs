//! Drafts of an engine, a tank and the three together, made from the supplied ones, and the firing on the first stand.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, OnceLock};

use helio_belief::Known;
use helio_content::{Block, Chosen, Content, Draft, DraftPart, Family, Offered, OpenPart, Range, Site, Solve, Values};
use helio_design::{Design, Firing, Life};
use helio_record::{Counter, ObjectId, Value};

pub const ENGINE: &str = "base.liquid-engine";
pub const TANK: &str = "base.tank";
/// The parts of the article on the stand (docs/design/articles/05, section 5.1).
pub const PARTS: [&str; 3] = ["engine", "oxygen", "alcohol"];

/// What a designer does with a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Set {
    /// SI.
    To(f64),
    Name(&'static str),
    /// So many whole steps, counted from zero.
    Steps(i64),
    Auto,
    /// The value is to be found that gives this figure, SI.
    Holds(&'static str, f64),
}

pub type Change = (&'static str, Set);

/// The two supplied tanks (docs/design/articles/04, section 4.11). Whatever isn't named stands at its default.
pub const OXYGEN: [Change; 3] = [("contents", Set::Name("lox")), ("barrel_length", Set::To(1.12)), ("relief_pressure", Set::To(2.9e5))];
pub const ALCOHOL: [Change; 3] = [("contents", Set::Name("ethanol75")), ("barrel_length", Set::To(1.17)), ("relief_pressure", Set::To(2.7e5))];

/// The pack of the base game.
///
/// # Panics
/// If it can't be read.
pub fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/base");
        helio_content_load::load(&[&base]).unwrap_or_else(|problems| panic!("packs/base can't be read: {problems:#?}"))
    })
}

/// # Panics
/// If the pack has no such family.
pub fn family(id: &str) -> &'static Family {
    content().families.get(id).unwrap_or_else(|| panic!("packs/base has no family {id}"))
}

/// The names in force: those that are set, and the default of every other choice.
pub fn names(family: &Family, set: &BTreeMap<String, Chosen>) -> BTreeMap<String, Chosen> {
    let mut all: BTreeMap<String, Chosen> = set.iter().filter(|(_, value)| matches!(value, Chosen::Name(_))).map(|(n, v)| (n.clone(), v.clone())).collect();
    // Twice, because a choice may depend on one that stands behind it in the file.
    for _ in 0..2 {
        for parameter in &family.parameters {
            if let Some(Offered::OneOf { default, .. }) = family.offers(&parameter.name, &all) {
                let default = Chosen::Name(default.clone());
                all.entry(parameter.name.clone()).or_insert(default);
            }
        }
    }
    all
}

/// The range that a number has beside the names in force.
///
/// # Panics
/// If the family has no such number.
pub fn range<'f>(family: &'f Family, set: &BTreeMap<String, Chosen>, name: &str) -> &'f Range {
    match family.offers(name, &names(family, set)) {
        Some(Offered::Range(range)) => range,
        other => panic!("{} has no number {name}, but {other:?}", family.id),
    }
}

/// A part with these changes from its defaults. A later change of a value replaces an earlier one. Names come before the numbers whose
/// ranges hang on them.
pub fn part(id: &str, changes: &[Change]) -> OpenPart {
    let mut part = OpenPart { family: id.into(), ..OpenPart::default() };
    changes.iter().for_each(|change| set(&mut part, *change));
    part
}

/// One more thing that the designer does.
pub fn set(part: &mut OpenPart, (name, set): Change) {
    let family = family(&part.family);
    part.solve.remove(name);
    let chosen = match set {
        Set::Name(chosen) => Chosen::Name(chosen.into()),
        Set::Steps(steps) => Chosen::Steps(steps),
        Set::To(si) => Chosen::Steps(range(family, &part.values, name).step.nearest(si)),
        Set::Auto | Set::Holds(..) => {
            part.values.remove(name);
            let solve = if let Set::Holds(figure, value) = set { Solve::Holds { figure: figure.into(), value } } else { Solve::Auto };
            part.solve.insert(name.into(), solve);
            return;
        }
    };
    part.values.insert(name.into(), chosen);
}

/// A part that is alone on the Bench.
pub fn alone(part: OpenPart) -> Draft {
    Draft { parts: vec![(String::new(), DraftPart::Open(part))], ..Draft::default() }
}

pub fn engine(changes: &[Change]) -> Draft {
    alone(part(ENGINE, changes))
}

/// A supplied tank, `OXYGEN` or `ALCOHOL`, with these changes.
pub fn tank(supplied: &[Change], changes: &[Change]) -> Draft {
    alone(part(TANK, &[supplied, changes].concat()))
}

/// An engine and two tanks, each with changes from the supplied one, joined as the supplied article is.
pub fn article(engine: &[Change], oxygen: &[Change], alcohol: &[Change]) -> Draft {
    joined([part(ENGINE, engine), part(TANK, &[&OXYGEN, oxygen].concat()), part(TANK, &[&ALCOHOL, alcohol].concat())])
}

/// These three, in the order of `PARTS`.
pub fn joined(open: [OpenPart; 3]) -> Draft {
    let parts = PARTS.iter().zip(open).map(|(name, part)| ((*name).to_owned(), DraftPart::Open(part))).collect();
    Draft { parts, joints: supplied().joints, ..Draft::default() }
}

/// The article that comes with the game, of three finished blocks.
///
/// # Panics
/// If the pack doesn't have it.
pub fn supplied() -> Draft {
    let vehicle = content().vehicles.get("base.stand-article").expect("packs/base has the vehicle base.stand-article");
    let block = |id: &String| Block::clone(content().blocks.get(id).unwrap_or_else(|| panic!("packs/base has no block {id}")));
    let parts = vehicle.parts.iter().map(|(name, id)| (name.clone(), DraftPart::Built(block(id)))).collect();
    Draft { parts, joints: vehicle.joints.clone(), values: vehicle.values.clone(), ..Draft::default() }
}

/// # Panics
/// If the pack has no such Site.
pub fn site(id: &str) -> Arc<Site> {
    content().sites.get(id).unwrap_or_else(|| panic!("packs/base has no Site {id}")).clone()
}

/// The supplied plan (docs/design/articles/05, section 5.4) with these changes, on the first stand, with the units of the first day: an
/// engine that never fired, and two tanks that were filled six times.
pub fn firing(changes: &[(&str, f64)]) -> Firing {
    let supplied = [
        ("duration", 30.0),
        ("throttle", 1.0),
        ("mixture_trim", 0.0),
        ("igniter_delay", -0.20),
        ("oxygen_load", 1560.0),
        ("alcohol_load", 1200.0),
        ("oxygen_pressure", 2.4e5),
        ("alcohol_pressure", 2.2e5),
    ];
    let plan = supplied.iter().chain(changes).map(|(name, value)| ((*name).to_owned(), Value::Number(*value))).collect();
    let life = |unit, used: &[(Counter, f64)]| Life { unit: ObjectId(unit), mounted: true, level: 3, used: used.to_vec() };
    let units = [("engine", life(7, &[])), ("oxygen", life(1, &[(Counter::Fillings, 6.0)])), ("alcohol", life(2, &[(Counter::Fillings, 6.0)]))];
    Firing { plan, site: site("base.stand"), work: "stand".into(), stores: BTreeMap::new(), units: units.map(|(name, life)| (name.to_owned(), life)).into() }
}

/// What a draft comes to.
#[derive(Clone, Debug)]
pub struct Worked {
    pub values: Values,
    pub design: Design,
}

/// Settles a draft and works it out. The bands aren't read by the tests of this folder, so nothing is known.
///
/// # Errors
/// The ids of the reasons why nothing closes.
pub fn work_out(draft: &Draft, firing: Option<&Firing>) -> Result<Worked, Vec<String>> {
    let ids = |reasons: &[helio_design::Reason]| reasons.iter().map(|reason| reason.id.clone()).collect::<Vec<_>>();
    let values = helio_design::settle(content(), draft).map_err(|reasons| ids(&reasons))?;
    let design = helio_design::design(content(), &values, firing, &Known::default());
    if design.reasons.is_empty() { Ok(Worked { values, design }) } else { Err(ids(&design.reasons)) }
}
