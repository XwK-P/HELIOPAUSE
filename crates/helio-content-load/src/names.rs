//! What an expression of a content file may name, and what it may be made of (docs/tech/06, sections 2 and 7.1).

use helio_content::schema::{From, Schema};
use helio_content::{Constant, Offered, Parameter};
use helio_units::{Address, Dimension, Expression, Sign};

use crate::tree::Item;

/// Where an expression stands.
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// In a part of the shape, with its subsystem.
    Shape(Option<&'a str>),
    /// At the end of a gauge.
    Scale,
    /// At an end of a setting, or at its default.
    Setting,
    /// In an `if`.
    If,
    /// In a table of work, by its name.
    Work(&'a str),
}

/// Of one family file.
pub struct Names<'a> {
    pub schema: &'static Schema,
    pub parameters: &'a [Parameter],
    pub constants: &'a [(Constant, Dimension)],
    /// The entries of `[work.build]`.
    pub built: &'a [String],
}

/// All the names that a choice offers, whatever it hangs on. Nothing for a number.
pub fn choices(offers: &Offered) -> Option<Vec<&str>> {
    match offers {
        Offered::Range(_) => None,
        Offered::OneOf { names, .. } => Some(names.iter().map(String::as_str).collect()),
        Offered::By { lines, .. } => {
            let mut all: Vec<&str> = lines.iter().map(|(_, offers)| choices(offers)).collect::<Option<Vec<_>>>()?.concat();
            all.sort_unstable();
            all.dedup();
            Some(all)
        }
    }
}

/// Which kind of quantity a number is. Nothing for a choice.
pub fn dimension(offers: &Offered) -> Option<Dimension> {
    match offers {
        Offered::Range(range) => Some(range.step.dimension),
        Offered::OneOf { .. } => None,
        Offered::By { lines, .. } => dimension(&lines.first()?.1),
    }
}

/// The names in an expression, or what a content file can't have in one.
fn named<'e>(expression: &'e Expression, names: &mut Vec<&'e str>) -> Result<(), String> {
    match expression {
        Expression::Measure(_) | Expression::Negative(_) | Expression::Power(..) => {}
        Expression::Two(_, Sign::Plus | Sign::Minus | Sign::Times | Sign::Over, _) => {}
        Expression::Call(name, _) if ["sqrt", "min", "max"].contains(&name.as_str()) => {}
        Expression::Call(name, _) => return Err(format!("`{name}` is no function of a content file. It has `sqrt`, `min` and `max`")),
        Expression::Address(Address(segments)) => match &segments[..] {
            [segment] if segment.index.is_none() => names.push(&segment.name),
            _ => return Err(format!("{} belongs to a Procedure. A content file names only what stands in itself", expression.written())),
        },
        _ => return Err(format!("a content file has no place for {}. It has numbers, names, + - * / ^ and brackets", expression.written())),
    }
    expression.inner().into_iter().try_for_each(|inner| named(inner, names))
}

impl Names<'_> {
    /// Refuses an expression that names what it may not or that gives another kind of quantity.
    pub fn check(&self, item: &Item, expression: &Expression, wanted: Dimension, place: Place) -> Option<()> {
        let is = item.or_wrong(self.dimension(expression, place))?;
        item.is_a(is, wanted)
    }

    fn dimension(&self, expression: &Expression, place: Place) -> Result<Dimension, String> {
        let mut names = Vec::new();
        named(expression, &mut names)?;
        let kinds: Vec<Dimension> = names.iter().map(|name| self.kind(name, place)).collect::<Result<_, _>>()?;
        let of = |address: &Address| names.iter().position(|name| address.0[0].name == *name).map(|place| kinds[place]);
        expression.dimension(&of)
    }

    /// Whether an `if` is one comparison of values of the design.
    pub fn check_if(&self, item: &Item, expression: &Expression) -> Option<()> {
        let Expression::Two(left, Sign::Less | Sign::AtMost | Sign::More | Sign::AtLeast, right) = expression else {
            item.wrong("an `if` is one comparison, such as \"fin_count > 3\"");
            return None;
        };
        let (left, right) = (item.or_wrong(self.dimension(left, Place::If))?, item.or_wrong(self.dimension(right, Place::If))?);
        if left != right {
            item.wrong(format!("this compares {} with {}", left.words(), right.words()));
        }
        Some(())
    }

    /// Which kind of quantity stands behind a name, if this place may use it.
    fn kind(&self, name: &str, place: Place) -> Result<Dimension, String> {
        if let Some(parameter) = self.parameters.iter().find(|parameter| parameter.name == name) {
            let number = dimension(&parameter.offers);
            touches(parameter, place, name)?;
            return number.ok_or_else(|| format!("`{name}` is a choice and no number. A table under [constants] can give a number for each of its names"));
        }
        if let Some((constant, dimension)) = self.constants.iter().find(|(constant, _)| constant.name == name) {
            if matches!(place, Place::If) {
                return Err(format!("`{name}` hangs on the choice `{}`, and an `if` compares numbers of the design alone", constant.by));
            }
            if let Some(parameter) = self.parameters.iter().find(|parameter| parameter.name == constant.by) {
                touches(parameter, place, name)?;
            }
            return Ok(*dimension);
        }
        self.figure(name, place)
    }

    fn figure(&self, name: &str, place: Place) -> Result<Dimension, String> {
        let hours_of_the_unit = name == "build_hours" || name.strip_prefix("build_").is_some_and(|entry| self.built.iter().any(|built| built == entry));
        match (self.schema.figure(name), place) {
            (None, Place::Work("turnaround" | "teardown" | "overhaul")) if hours_of_the_unit => Ok(Dimension::TIME),
            (None, _) => Err(format!("nothing here is called `{name}`")),
            (Some((dimension, From::Design)), Place::Scale | Place::Work(_)) | (Some((dimension, From::Plan)), Place::Work("firing" | "turnaround")) => {
                Ok(dimension)
            }
            (Some((_, From::Plan)), Place::Work(_) | Place::Scale) => {
                Err(format!("`{name}` comes from the plan of a firing, so only [work.firing] and [work.turnaround] can name it"))
            }
            (Some(_), _) => Err(format!("`{name}` is a calculated figure. Only hours of work and the end of a gauge can name one")),
        }
    }
}

/// Refuses a value in a part of the shape whose subsystem doesn't lose its Heritage when that value changes.
pub fn touches(parameter: &Parameter, place: Place, name: &str) -> Result<(), String> {
    let (Place::Shape(Some(subsystem)), Some(touched)) = (place, &parameter.touches) else { return Ok(()) };
    if touched.iter().any(|touched| touched == subsystem) {
        return Ok(());
    }
    let by = if name == parameter.name { String::new() } else { format!(", which hangs on `{}`,", parameter.name) };
    Err(format!("`{name}`{by} doesn't touch the subsystem `{subsystem}`, and this part belongs to it"))
}
