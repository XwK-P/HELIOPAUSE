//! The families of the pack that ships with the game, and designs of them: at their defaults, at the ends of their ranges, by
//! chance.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use helio_content::{Block, Chosen, Content, Family, Offered};
use helio_shape::article::ShapeDef;

use crate::dice::Dice;

pub type Values = BTreeMap<String, Chosen>;

pub const ENGINE: &str = "base.liquid-engine";
pub const TANK: &str = "base.tank";
/// A shape may ask for the calculated mass of the part. It changes nothing of what is measured here.
const DRY_MASS: f64 = 500.0;

/// Everything in `packs/base`.
pub fn base() -> &'static Content {
    static BASE: OnceLock<Content> = OnceLock::new();
    BASE.get_or_init(|| {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/base");
        helio_content_load::load(&[&folder]).unwrap_or_else(|problems| panic!("packs/base can't be read: {problems:?}"))
    })
}

pub fn family(id: &str) -> &'static Family {
    base().families.get(id).unwrap_or_else(|| panic!("packs/base has no family {id}"))
}

/// What a value is set to.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Least,
    Greatest,
    Name(String),
    /// The step nearest to a number in SI units.
    Near(f64),
}

/// A design with these values, and with the defaults for the rest. A wall that the simulation would size is as thin as it can
/// be. Nothing if one of the names isn't offered beside the others.
pub fn design(family: &Family, picks: &[(&str, Pick)]) -> Option<Values> {
    let picked = |name: &str| picks.iter().find(|(of, _)| *of == name).map(|(_, pick)| pick);
    fill(family, |name, offered| match (offered, picked(name)) {
        (Offered::Range(range), pick) => Some(Chosen::Steps(match pick {
            Some(Pick::Least) => range.min,
            Some(Pick::Greatest) => range.max,
            Some(Pick::Near(si)) => range.step.nearest(*si),
            Some(Pick::Name(_)) => return None,
            None => range.default.unwrap_or(range.min), // not a limit: a wall that is sized by nobody here
        })),
        (Offered::OneOf { names, .. }, Some(Pick::Name(name))) => names.contains(name).then(|| Chosen::Name(name.clone())),
        (Offered::OneOf { default, .. }, None) => Some(Chosen::Name(default.clone())),
        _ => None,
    })
}

pub fn by_chance(family: &Family, dice: &mut Dice) -> Values {
    let any = |_: &str, offered: &Offered| match offered {
        Offered::Range(range) => Some(Chosen::Steps(dice.whole(range.min, range.max))),
        Offered::OneOf { names, .. } => Some(Chosen::Name(dice.one_of(names).clone())),
        Offered::By { .. } => None,
    };
    fill(family, any).expect("every name is one that is offered")
}

/// Every value in turn, those that depend on another choice after that choice.
fn fill(family: &Family, mut chosen: impl FnMut(&str, &Offered) -> Option<Chosen>) -> Option<Values> {
    let mut values = Values::new();
    while values.len() != family.parameters.len() {
        let before = values.len();
        for parameter in &family.parameters {
            if values.contains_key(&parameter.name) {
                continue;
            }
            if let Some(offered) = family.offers(&parameter.name, &values) {
                let value = chosen(&parameter.name, offered)?;
                values.insert(parameter.name.clone(), value);
            }
        }
        if values.len() == before {
            panic!("the choices of {} depend on each other in a circle", family.id);
        }
    }
    Some(values)
}

/// Both ends of a range, or every name.
fn extremes(offered: &Offered) -> Vec<Pick> {
    match offered {
        Offered::Range(_) => vec![Pick::Least, Pick::Greatest],
        Offered::OneOf { names, .. } => names.iter().cloned().map(Pick::Name).collect(),
        Offered::By { lines, .. } => {
            let mut all = Vec::new();
            for pick in lines.iter().flat_map(|(_, offered)| extremes(offered)) {
                if !all.contains(&pick) {
                    all.push(pick);
                }
            }
            all
        }
    }
}

/// For each two parameters every extreme of the one with every extreme of the other, and the rest at their defaults.
pub fn pairs_of_extremes(family: &Family) -> Vec<Values> {
    let mut all = Vec::new();
    for (i, one) in family.parameters.iter().enumerate() {
        for other in &family.parameters[i + 1..] {
            for a in extremes(&one.offers) {
                for b in extremes(&other.offers) {
                    let design = design(family, &[(&one.name, a.clone()), (&other.name, b)]);
                    all.extend(design.filter(|design| !all.contains(design)));
                }
            }
        }
    }
    all
}

pub fn block(family: &Family, values: Values) -> Block {
    Block { family: family.id.clone(), values, sensors: BTreeMap::new(), given: BTreeMap::new(), id: None }
}

pub fn shape_of(family: &Family, values: &Values, among: &Content) -> ShapeDef {
    let figures = BTreeMap::from([("dry_mass".to_owned(), DRY_MASS)]);
    family.shape_of(&block(family, values.clone()), &figures, among).unwrap_or_else(|why| panic!("no shape of {} for {values:?}: {why}", family.id))
}

/// The file of the tests, which isn't in the pack.
pub fn finch() -> &'static Family {
    static FINCH: OnceLock<Family> = OnceLock::new();
    let read = || helio_content_load::family(include_str!("../data/finch.family.toml"), "finch.family.toml", base());
    FINCH.get_or_init(|| read().unwrap_or_else(|problems| panic!("finch.family.toml can't be read: {problems:?}")))
}

/// Only these parts of a shape, in the order in which it has them, and nothing that lies on their surface.
pub fn only(mut shape: ShapeDef, parts: &[&str]) -> ShapeDef {
    shape.pieces.retain(|piece| parts.contains(&piece.name.as_str()));
    if shape.pieces.is_empty() {
        panic!("the shape has none of the parts {parts:?}");
    }
    shape.mass = None;
    shape.detail = [0.0; 3];
    shape.painted.clear();
    shape
}

/// A value in SI units.
pub fn number(family: &Family, values: &Values, name: &str) -> f64 {
    match family.value(name, values) {
        Some(helio_record::Value::Number(si)) => si,
        other => panic!("{name} of {} is no number but {other:?}", family.id),
    }
}
