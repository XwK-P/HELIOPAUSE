//! The primitives and profiles that a shape is made of (docs/tech/06, section 1), and how a part with its expressions becomes one with
//! numbers.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use helio_math::DVec3;
use helio_shape::article::{self, AttachPoint, Primitive, Profile, ShapeDef};
use helio_units::{Dimension, Expression};

use crate::{Attach, Block, Chosen, Content, Family, Piece};

/// How many numbers an argument is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Many {
    One,
    /// A list of so many. In a [`Piece`] each has the name of the argument with its place behind it, counted from 1: `size.2`.
    List(usize),
    /// A list of any length with lists of so many: `path.3.1`.
    Lists(usize),
}

/// What a primitive or a profile is given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Argument {
    pub name: &'static str,
    pub dimension: Dimension,
    pub many: Many,
    /// Without it the thing can't be made. The others are 0.
    pub needed: bool,
}

const fn one(name: &'static str, dimension: Dimension, needed: bool) -> Argument {
    Argument { name, dimension, many: Many::One, needed }
}

const fn length(name: &'static str) -> Argument {
    one(name, Dimension::LENGTH, true)
}

const fn lengths(name: &'static str, many: Many) -> Argument {
    Argument { name, dimension: Dimension::LENGTH, many, needed: true }
}

/// A primitive: whether it has a profile, and whether it is a wall with a thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub id: &'static str,
    pub profiled: bool,
    pub walled: bool,
    pub arguments: &'static [Argument],
}

pub const PRIMITIVES: [Kind; 7] = [
    Kind { id: "shell", profiled: true, walled: true, arguments: &[] },
    Kind { id: "solid", profiled: true, walled: false, arguments: &[] },
    Kind {
        id: "pipe",
        profiled: false,
        walled: true,
        arguments: &[length("diameter"), one("bend", Dimension::LENGTH, false), lengths("path", Many::Lists(3))],
    },
    Kind { id: "flange", profiled: false, walled: true, arguments: &[length("diameter"), one("bolts", Dimension::NUMBER, true)] },
    Kind { id: "plate", profiled: false, walled: false, arguments: &[lengths("size", Many::List(3)), one("bevel", Dimension::LENGTH, false)] },
    Kind { id: "bracket", profiled: false, walled: true, arguments: &[lengths("size", Many::List(3)), one("ribs", Dimension::NUMBER, false)] },
    Kind { id: "opening", profiled: false, walled: false, arguments: &[length("diameter")] },
];

pub const PROFILES: [(&str, &[Argument]); 6] = [
    ("bell", &[length("throat_diameter"), length("exit_diameter"), one("length_percent", Dimension::NUMBER, true)]),
    ("chamber", &[length("throat_diameter"), one("contraction_ratio", Dimension::NUMBER, true), length("length")]),
    ("dome", &[length("diameter"), one("aspect", Dimension::NUMBER, true)]),
    ("cylinder", &[length("diameter"), length("length")]),
    ("cone", &[one("from", Dimension::LENGTH, false), one("to", Dimension::LENGTH, false), length("length")]),
    ("polyline", &[lengths("points", Many::Lists(2))]),
];

/// The kinds of points to attach to. Only points of one kind go together.
pub const POINTS: [&str; 3] = ["thrust", "propellant-line", "tank"];

/// What a point to attach to can have besides its place.
pub const OF_A_POINT: [Argument; 2] =
    [Argument { name: "axis", dimension: Dimension::NUMBER, many: Many::List(3), needed: false }, one("diameter", Dimension::LENGTH, false)];

/// The numbers of one piece.
struct Arguments<'a> {
    numbers: BTreeMap<&'a str, f64>,
}

impl Arguments<'_> {
    fn one(&self, name: &str) -> f64 {
        self.numbers.get(name).copied().unwrap_or(0.0)
    }

    fn list<const N: usize>(&self, name: &str) -> [f64; N] {
        core::array::from_fn(|place| self.one(&format!("{name}.{}", place + 1)))
    }

    fn lists<const N: usize>(&self, name: &str) -> Vec<[f64; N]> {
        let there = |row: &usize| self.numbers.contains_key(&*format!("{name}.{row}.1"));
        (1..).take_while(there).map(|row| self.list(&format!("{name}.{row}"))).collect()
    }

    fn profile(&self, id: &str) -> Option<Profile> {
        Some(match id {
            "bell" => Profile::Bell { throat: self.one("throat_diameter"), exit: self.one("exit_diameter"), length_percent: self.one("length_percent") },
            "chamber" => Profile::Chamber { throat: self.one("throat_diameter"), contraction: self.one("contraction_ratio"), length: self.one("length") },
            "dome" => Profile::Dome { diameter: self.one("diameter"), aspect: self.one("aspect") },
            "cylinder" => Profile::Cylinder { diameter: self.one("diameter"), length: self.one("length") },
            "cone" => Profile::Cone { from: self.one("from"), to: self.one("to"), length: self.one("length") },
            "polyline" => Profile::Points(self.lists("points")),
            _ => return None,
        })
    }

    fn primitive(&self, id: &str, profile: Option<&str>) -> Option<Primitive> {
        Some(match id {
            "shell" => Primitive::Shell(self.profile(profile?)?),
            "solid" => Primitive::Solid(self.profile(profile?)?),
            "pipe" => {
                let path = self.lists("path").into_iter().map(DVec3::from).collect();
                Primitive::Pipe { diameter: self.one("diameter"), bend: self.one("bend"), path }
            }
            "flange" => Primitive::Flange { diameter: self.one("diameter"), bolts: self.one("bolts") as u32 },
            "plate" => Primitive::Plate { size: self.list("size"), bevel: self.one("bevel") },
            "bracket" => Primitive::Bracket { size: self.list("size"), ribs: self.one("ribs") as u32 },
            "opening" => Primitive::Opening { diameter: self.one("diameter") },
            _ => return None,
        })
    }
}

/// A place, or an axis. Without any number it is what stands behind.
fn vector(design: &Design, of: &[Expression], otherwise: DVec3) -> Result<DVec3, String> {
    let numbers: Vec<f64> = of.iter().map(|one| design.number(one)).collect::<Result<_, _>>()?;
    Ok(<[f64; 3]>::try_from(numbers).map_or(otherwise, DVec3::from))
}

/// One design of a family, for the expressions of its file.
pub(crate) struct Design<'a> {
    pub family: &'a Family,
    pub block: &'a Block,
}

const UP: DVec3 = DVec3::new(0.0, 0.0, 1.0);

impl Design<'_> {
    /// A value, or a constant of the name that was chosen.
    fn named(&self, name: &str) -> Option<f64> {
        if let Some(value) = self.family.value(name, &self.block.values) {
            return value.number();
        }
        if let Some(constant) = self.family.constants.iter().find(|constant| constant.name == name) {
            let Some(Chosen::Name(chosen)) = self.block.values.get(&constant.by) else { return None };
            return constant.lines.iter().find(|(line, _)| line == chosen).map(|(_, value)| *value);
        }
        self.block.given.get(name).copied()
    }

    /// # Errors
    /// A sentence that names what has no value.
    pub fn number(&self, expression: &Expression) -> Result<f64, String> {
        expression.value(&|address| match &address.0[..] {
            [segment] => self.named(&segment.name),
            _ => None,
        })
    }

    /// Whether an `if` holds. A thing without one is always there.
    pub fn has(&self, only_if: Option<&Expression>) -> Result<bool, String> {
        use helio_units::Sign;
        let Some(expression) = only_if else { return Ok(true) };
        let Expression::Two(left, sign, right) = expression else { return Err(format!("{} is no comparison", expression.written())) };
        let (left, right) = (self.number(left)?, self.number(right)?);
        Ok(match sign {
            Sign::Less => left < right,
            Sign::AtMost => left <= right,
            Sign::More => left > right,
            Sign::AtLeast => left >= right,
            _ => return Err(format!("{} compares nothing", expression.written())),
        })
    }

    /// The metal itself. A file may name the choice that it is, as `"= wall_material"`.
    fn material(&self, named: &str) -> Result<String, String> {
        let Some(choice) = named.trim_start().strip_prefix('=').map(str::trim) else { return Ok(named.into()) };
        match self.block.values.get(choice) {
            Some(Chosen::Name(material)) => Ok(material.clone()),
            _ => Err(format!("nobody has chosen `{choice}`")),
        }
    }

    fn arguments<'a>(&self, with: &'a [(String, Expression)]) -> Result<Arguments<'a>, String> {
        let numbers = with.iter().map(|(name, expression)| Ok((name.as_str(), self.number(expression)?))).collect::<Result<_, String>>()?;
        Ok(Arguments { numbers })
    }

    /// Nothing if this design doesn't have the piece.
    fn piece(&self, name: &str, piece: &Piece, content: &Content) -> Result<Option<article::Piece>, String> {
        let thickness = piece.thickness.as_ref().map(|thickness| self.number(thickness)).transpose()?;
        // A layer of 0 mm isn't drawn (docs/design/articles/04, section 4.10).
        if thickness == Some(0.0) || !self.has(piece.only_if.as_ref())? {
            return Ok(None);
        }
        let material = self.material(&piece.material)?;
        let density = content.materials.get(&material).ok_or_else(|| format!("the library of materials has no `{material}`"))?.density;
        let primitive = self.arguments(&piece.with)?.primitive(&piece.primitive, piece.profile.as_deref());
        Ok(Some(article::Piece {
            name: name.into(),
            primitive: primitive.ok_or_else(|| format!("nothing is known of the primitive `{}`", piece.primitive))?,
            material,
            density,
            thickness,
            offset: piece.offset.as_ref().map_or(Ok(0.0), |offset| self.number(offset))?,
            at: vector(self, &piece.at, DVec3::ZERO)?,
            axis: vector(self, &piece.axis, UP)?,
            joint: piece.joint.clone(),
        }))
    }

    fn point(&self, point: &Attach) -> Result<Option<AttachPoint>, String> {
        if !self.has(point.only_if.as_ref())? {
            return Ok(None);
        }
        let with = self.arguments(&point.with)?;
        let axis = if with.numbers.contains_key("axis.1") { DVec3::from(with.list("axis")) } else { UP };
        let at = vector(self, &point.at, DVec3::ZERO)?;
        Ok(Some(AttachPoint { id: point.id.clone(), kind: point.kind.clone(), at, axis, diameter: with.one("diameter") }))
    }

    pub fn shape(&self, figures: &BTreeMap<String, f64>, content: &Content) -> Result<ShapeDef, String> {
        let detail = self.family.detail;
        let pieces = self.family.shape.iter().flat_map(|part| part.pieces.iter().map(|piece| self.piece(&part.name, piece, content)));
        Ok(ShapeDef {
            pieces: pieces.filter_map(Result::transpose).collect::<Result<_, _>>()?,
            attach: self.family.attach.iter().map(|point| self.point(point)).filter_map(Result::transpose).collect::<Result<_, _>>()?,
            detail: [detail.fastener, detail.pitch, detail.plate_width],
            mass: figures.get("dry_mass").copied(),
            painted: Vec::new(),
        })
    }
}
