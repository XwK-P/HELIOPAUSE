//! `[shape]`, `[attach]` and `[detail]` of a family file.

use helio_content::geometry::{Argument, Many, OF_A_POINT, POINTS, PRIMITIVES, PROFILES};
use helio_content::{Attach, Content, Detail, Piece, Shape};
use helio_units::{Dimension, Expression};

use crate::names::{Names, Place, choices, touches};
use crate::tree::{Fields, Item};

/// The fields of one piece. What it doesn't say itself it takes from its part.
struct Own<'a, 'f> {
    piece: &'a Fields<'f>,
    part: &'a Fields<'f>,
}

impl<'f> Own<'_, 'f> {
    fn get(&self, key: &str) -> Option<&Item<'f>> {
        self.piece.get(key).or_else(|| self.part.get(key))
    }

    fn must(&self, key: &str) -> Option<&Item<'f>> {
        let item = self.get(key);
        if item.is_none() {
            self.piece.missing(key);
        }
        item
    }
}

/// Reads the expressions of one part of the shape.
struct Reader<'a> {
    names: &'a Names<'a>,
    place: Place<'a>,
    among: &'a Content,
    /// The other parts of the shape, on which a piece can end.
    others: Vec<&'a str>,
}

pub fn shape(file: &Fields, names: &Names, among: &Content) -> Vec<Shape> {
    let Some(table) = file.table("shape") else { return Vec::new() };
    let parts: Vec<&Item> = table.all().collect();
    parts.iter().filter_map(|item| part(item, &parts, names, among)).collect()
}

fn part(item: &Item, all: &[&Item], names: &Names, among: &Content) -> Option<Shape> {
    let table = item.table()?;
    let subsystem = if names.schema.is_work() { None } else { Some(subsystem(table.must("subsystem")?, names)?) };
    let others = all.iter().map(|part| part.key.as_str()).filter(|part| *part != item.key).collect();
    let read = Reader { names, place: Place::Shape(subsystem.as_deref()), among, others };
    let pieces = match table.get("pieces") {
        Some(list) => {
            let one = |item: &Item| {
                let own = item.table()?;
                let piece = read.piece(&Own { piece: &own, part: &table });
                own.unknown();
                piece
            };
            list.list()?.iter().map(one).collect::<Vec<_>>().into_iter().collect::<Option<_>>()
        }
        None => read.piece(&Own { piece: &table, part: &table }).map(|piece| vec![piece]),
    };
    table.unknown();
    Some(Shape { name: item.key.clone(), subsystem, pieces: pieces? })
}

fn subsystem(item: &Item, names: &Names) -> Option<String> {
    let name = item.text()?;
    if !names.schema.subsystems.contains(&name) {
        item.wrong(format!("{} has no subsystem `{name}`. It has {}", names.schema.id, names.schema.subsystems.join(", ")));
        return None;
    }
    Some(name.into())
}

impl Reader<'_> {
    fn piece(&self, own: &Own) -> Option<Piece> {
        let item = own.must("primitive")?;
        let primitive = item.text()?;
        let Some(kind) = PRIMITIVES.iter().find(|kind| kind.id == primitive) else {
            item.wrong(format!("nothing is known of the primitive `{primitive}`. There are {}", PRIMITIVES.map(|kind| kind.id).join(", ")));
            return None;
        };
        let profile = if kind.profiled { Some(profile(own)?) } else { None };
        let arguments = kind.arguments.iter().chain(profile.iter().flat_map(|(_, arguments)| arguments.iter()));
        let thickness = if kind.walled { Some(self.number(own.must("thickness")?, Dimension::LENGTH)) } else { None };
        Some(Piece {
            primitive: primitive.into(),
            profile: profile.map(|(id, _)| id.into()),
            material: self.material(own.must("material")?)?,
            thickness: transposed(thickness)?,
            offset: transposed(own.get("offset").filter(|_| kind.profiled).map(|item| self.number(item, Dimension::LENGTH)))?,
            at: self.three(own.get("at"), Dimension::LENGTH)?,
            axis: self.three(own.get("axis"), Dimension::NUMBER)?,
            joint: transposed(own.get("joint").map(|item| self.joint(item)))?,
            only_if: only_if(own.get("if"), self.names)?,
            with: self.with(arguments, &|name| own.get(name).cloned(), &|name| own.piece.missing(name))?,
        })
    }

    fn number(&self, item: &Item, wanted: Dimension) -> Option<Expression> {
        let expression = item.expression()?;
        self.names.check(item, &expression, wanted, self.place)?;
        Some(expression)
    }

    /// So many numbers in brackets.
    fn numbers(&self, item: &Item, count: usize, wanted: Dimension) -> Option<Vec<Expression>> {
        let list = item.list()?;
        if list.len() != count {
            item.wrong(format!("here {count} numbers are wanted, and these are {}", list.len()));
            return None;
        }
        list.iter().map(|item| self.number(item, wanted)).collect::<Vec<_>>().into_iter().collect()
    }

    /// Nothing if nobody writes it.
    fn three(&self, item: Option<&Item>, wanted: Dimension) -> Option<Vec<Expression>> {
        item.map_or(Some(Vec::new()), |item| self.numbers(item, 3, wanted))
    }

    /// The arguments of a primitive, of its profile or of a point, each number under a name of its own.
    fn with<'a, 'f>(
        &self,
        arguments: impl Iterator<Item = &'a Argument>,
        get: &dyn Fn(&str) -> Option<Item<'f>>,
        missing: &dyn Fn(&str),
    ) -> Option<Vec<(String, Expression)>> {
        let mut with = Vec::new();
        let mut whole = true;
        for Argument { name, dimension, many, needed } in arguments {
            let Some(item) = get(name) else {
                if *needed {
                    missing(name);
                    whole = false;
                }
                continue;
            };
            let read = match many {
                Many::One => self.number(&item, *dimension).map(|expression| vec![((*name).into(), expression)]),
                Many::List(count) => self.numbers(&item, *count, *dimension).map(|list| numbered(name, list)),
                Many::Lists(count) => self.rows(&item, name, *count, *dimension),
            };
            whole &= read.is_some();
            with.extend(read.into_iter().flatten());
        }
        whole.then_some(with)
    }

    fn rows(&self, item: &Item, name: &str, count: usize, wanted: Dimension) -> Option<Vec<(String, Expression)>> {
        let rows = item.list()?;
        if rows.len() < 2 {
            item.wrong("this needs two points or more");
            return None;
        }
        let row = |(place, row): (usize, &Item)| Some(numbered(&format!("{name}.{}", place + 1), self.numbers(row, count, wanted)?));
        rows.iter().enumerate().map(row).collect::<Vec<_>>().into_iter().collect::<Option<Vec<_>>>().map(|rows| rows.concat())
    }

    /// `part.face`.
    fn joint(&self, item: &Item) -> Option<String> {
        let text = item.text()?;
        if !text.split_once('.').is_some_and(|(part, face)| self.others.contains(&part) && !face.is_empty()) {
            item.wrong("a joint is another part of this shape and one of its faces, such as \"chamber.end\"");
            return None;
        }
        Some(text.into())
    }

    /// The metal, or `"= wall_material"` for a choice that names it.
    fn material(&self, item: &Item) -> Option<String> {
        let text = item.text()?;
        let Some(choice) = text.trim_start().strip_prefix('=').map(str::trim) else {
            if !self.among.materials.contains_key(text) {
                item.wrong(format!("the library of materials has no `{text}`"));
                return None;
            }
            return Some(text.into());
        };
        let parameter = self.names.parameters.iter().find(|parameter| parameter.name == choice);
        let Some((parameter, names)) = parameter.and_then(|parameter| Some((parameter, choices(&parameter.offers)?))) else {
            item.wrong(format!("`{choice}` is no choice of this file"));
            return None;
        };
        item.or_wrong(touches(parameter, self.place, choice))?;
        for name in names.iter().filter(|name| !self.among.materials.contains_key(**name)) {
            item.wrong(format!("`{choice}` can be `{name}`, and the library of materials has no such entry"));
        }
        Some(text.into())
    }
}

/// What is there has to be right, and what isn't there is no problem.
fn transposed<T>(read: Option<Option<T>>) -> Option<Option<T>> {
    read.map_or(Some(None), |read| read.map(Some))
}

fn numbered(name: &str, list: Vec<Expression>) -> Vec<(String, Expression)> {
    list.into_iter().enumerate().map(|(place, expression)| (format!("{name}.{}", place + 1), expression)).collect()
}

fn profile<'a>(own: &'a Own) -> Option<(&'a str, &'static [Argument])> {
    let item = own.must("profile")?;
    let asked = item.text()?;
    let known = PROFILES.iter().find(|(id, _)| *id == asked);
    if known.is_none() {
        item.wrong(format!("nothing is known of the profile `{asked}`. There are {}", PROFILES.map(|(id, _)| id).join(", ")));
    }
    known.copied()
}

/// `if = "fin_count > 3"`.
pub fn only_if(item: Option<&Item>, names: &Names) -> Option<Option<Expression>> {
    let Some(item) = item else { return Some(None) };
    let expression = item.or_wrong(Expression::read(item.text()?).map_err(|wrong| wrong.why))?;
    names.check_if(item, &expression)?;
    Some(Some(expression))
}

pub fn attach(file: &Fields, names: &Names, shape: &[Shape], among: &Content) -> Vec<Attach> {
    let Some(table) = file.table("attach") else { return Vec::new() };
    table.all().filter_map(|item| point(item, names, shape, among)).collect()
}

fn point(item: &Item, names: &Names, shape: &[Shape], among: &Content) -> Option<Attach> {
    let table = item.table()?;
    let read = Reader { names, place: Place::Shape(None), among, others: Vec::new() };
    let kind = table.must("kind")?;
    let is = kind.text()?;
    if !POINTS.contains(&is) {
        kind.wrong(format!("nothing is known of points of the kind `{is}`. There are {}", POINTS.join(", ")));
    }
    let on = table.must("on")?;
    if !shape.iter().any(|part| Some(part.name.as_str()) == on.text()) {
        on.wrong("this isn't a part of the shape");
    }
    let point = Attach {
        id: item.key.clone(),
        kind: is.into(),
        on: on.text()?.into(),
        at: read.three(table.must("at"), Dimension::LENGTH)?,
        only_if: only_if(table.get("if"), names)?,
        with: read.with(OF_A_POINT.iter(), &|name| table.get(name).cloned(), &|_| ())?,
    };
    table.unknown();
    Some(point)
}

pub fn detail(file: &Fields) -> Detail {
    let Some(table) = file.table("detail") else { return Detail::default() };
    let detail = Detail {
        fastener: table.number_or_0("fastener", Dimension::LENGTH),
        pitch: table.number_or_0("pitch", Dimension::NUMBER),
        plate_width: table.number_or_0("plate_width", Dimension::LENGTH),
    };
    table.unknown();
    detail
}
