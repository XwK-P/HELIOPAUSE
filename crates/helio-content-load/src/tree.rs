//! A TOML file while it is read. Each value knows its line and its field, and whatever is wrong with it is written down with both.
//! What nobody has asked for by the end is a key that we don't know.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use helio_content::Problem;
use helio_record::Value;
use helio_units::{Dimension, Expression, Written};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// The text of a file, and what is wrong with it so far.
struct File<'t> {
    name: &'t str,
    text: &'t str,
    problems: RefCell<Vec<Problem>>,
}

impl File<'_> {
    fn wrong(&self, at: usize, field: &str, why: String) {
        let line = self.text.as_bytes()[..at.min(self.text.len())].iter().filter(|byte| **byte == b'\n').count() + 1;
        let problem = Problem { file: self.name.into(), line: u32::try_from(line).unwrap_or(u32::MAX), field: field.into(), why };
        self.problems.borrow_mut().push(problem);
    }
}

/// Reads a file with the function that knows its kind.
///
/// # Errors
/// Everything that is wrong with it, by line.
pub fn read<T>(name: &str, text: &str, build: impl FnOnce(&Fields) -> Option<T>) -> Result<T, Vec<Problem>> {
    let file = File { name, text, problems: RefCell::default() };
    let (table, errors) = DeTable::parse_recoverable(text);
    for error in &errors {
        file.wrong(error.span().map_or(0, |span| span.start), "", format!("this isn't TOML: {}", error.message()));
    }
    let mut read = None;
    if errors.is_empty() {
        let fields = Fields::new(&file, String::new(), 0, table.get_ref());
        read = build(&fields);
        fields.unknown();
    }
    let mut problems = file.problems.into_inner();
    problems.sort_by_key(|problem| problem.line);
    match read {
        Some(read) if problems.is_empty() => Ok(read),
        _ if problems.is_empty() => Err(vec![Problem { file: name.into(), line: 1, field: String::new(), why: "it can't be read".into() }]),
        _ => Err(problems),
    }
}

/// A table: its keys in the order of the file.
pub struct Fields<'f> {
    file: &'f File<'f>,
    path: String,
    at: usize,
    items: Vec<(Item<'f>, Cell<bool>)>,
}

impl<'f> Fields<'f> {
    fn new(file: &'f File<'f>, path: String, at: usize, table: &'f DeTable<'f>) -> Fields<'f> {
        let mut items: Vec<_> = table.iter().map(|(key, value)| (Item::new(file, &path, key, value), Cell::new(false))).collect();
        items.sort_by_key(|(item, _)| item.key_at);
        Fields { file, path, at, items }
    }

    /// The value under a key, if the file has it.
    pub fn get(&self, key: &str) -> Option<&Item<'f>> {
        let (item, used) = self.items.iter().find(|(item, _)| item.key == key)?;
        used.set(true);
        Some(item)
    }

    /// The same, and its absence is a problem.
    pub fn must(&self, key: &str) -> Option<&Item<'f>> {
        let item = self.get(key);
        if item.is_none() {
            self.missing(key);
        }
        item
    }

    pub fn missing(&self, key: &str) {
        self.file.wrong(self.at, &below(&self.path, key), format!("`{key}` is missing"));
    }

    /// Whatever stands here, in the order of the file.
    pub fn all(&self) -> impl Iterator<Item = &Item<'f>> {
        self.items.iter().map(|(item, used)| {
            used.set(true);
            item
        })
    }

    /// What nobody has asked for yet.
    pub fn others(&self) -> impl Iterator<Item = &Item<'f>> {
        self.items.iter().filter(|(_, used)| !used.replace(true)).map(|(item, _)| item)
    }

    /// Refuses the keys that nobody has asked for.
    pub fn unknown(&self) {
        self.others().for_each(|item| item.wrong_key(format!("nothing here is called `{}`", item.key)));
    }

    /// The text under a key that has to be there.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.must(key)?.text()
    }

    /// The text under a key that may be missing.
    pub fn maybe_text(&self, key: &str) -> Option<String> {
        self.get(key)?.text().map(String::from)
    }

    /// `true` or `false`, or what it is when nobody writes it.
    pub fn yes(&self, key: &str, otherwise: bool) -> bool {
        self.get(key).and_then(Item::yes).unwrap_or(otherwise)
    }

    /// The number under a key in SI units, or 0 if it is missing.
    pub fn number_or_0(&self, key: &str, dimension: Dimension) -> f64 {
        self.get(key).and_then(|item| item.si(dimension)).unwrap_or(0.0)
    }

    /// The number under a key that has to be there, in SI units.
    pub fn number(&self, key: &str, dimension: Dimension) -> Option<f64> {
        self.must(key)?.si(dimension)
    }

    /// The table under a key that may be missing. Its keys in the order of the file, and none if it is missing.
    pub fn table(&self, key: &str) -> Option<Fields<'f>> {
        self.get(key)?.table()
    }

    /// The whole file, to the letter.
    pub fn whole(&self) -> &'f str {
        self.file.text
    }

    /// Something is wrong with the whole of it.
    pub fn wrong(&self, why: String) {
        self.file.wrong(self.at, &self.path, why);
    }
}

fn below(path: &str, key: &str) -> String {
    if path.is_empty() { key.into() } else { format!("{path}.{key}") }
}

/// A value and where it stands.
#[derive(Clone)]
pub struct Item<'f> {
    file: &'f File<'f>,
    /// Its own name, or nothing in a list.
    pub key: String,
    /// Such as `parameters.throat_diameter.step`.
    pub path: String,
    key_at: usize,
    span: Range<usize>,
    value: &'f DeValue<'f>,
}

/// A number as a file writes it, without its sign.
pub struct Number {
    pub negative: bool,
    pub written: Written,
}

impl<'f> Item<'f> {
    fn new(file: &'f File<'f>, path: &str, key: &'f Spanned<toml::de::DeString<'f>>, value: &'f Spanned<DeValue<'f>>) -> Item<'f> {
        let name = key.get_ref().to_string();
        Item { file, path: below(path, &name), key: name, key_at: key.span().start, span: value.span(), value: value.get_ref() }
    }

    pub fn wrong(&self, why: impl Into<String>) {
        self.file.wrong(self.span.start, &self.path, why.into());
    }

    /// The same for its name, which can stand on another line.
    pub fn wrong_key(&self, why: impl Into<String>) {
        self.file.wrong(self.key_at, &self.path, why.into());
    }

    /// Writes down what is wrong and goes on without the value.
    pub fn or_wrong<T>(&self, read: Result<T, String>) -> Option<T> {
        read.map_err(|why| self.wrong(why)).ok()
    }

    pub fn text(&self) -> Option<&'f str> {
        let text = self.value.as_str();
        if text.is_none() {
            self.wrong("here a text in quotes is wanted");
        }
        text
    }

    pub fn is_text(&self) -> bool {
        self.value.is_str()
    }

    /// A number in SI units whatever it measures, or a name, as a plan has them.
    pub fn number_or_name(&self) -> Option<Value> {
        if let Some(name) = self.value.as_str().filter(|text| text.starts_with(|c: char| c.is_ascii_lowercase())) {
            return Some(Value::Name(name.into()));
        }
        let Number { negative, written } = self.number()?;
        let (size, _) = self.or_wrong(written.si().map_err(|wrong| wrong.why))?;
        Some(Value::Number(if negative { -size } else { size }))
    }

    pub fn yes(&self) -> Option<bool> {
        let yes = self.value.as_bool();
        if yes.is_none() {
            self.wrong("here `true` or `false` is wanted");
        }
        yes
    }

    pub fn is_table(&self) -> bool {
        self.value.is_table()
    }

    pub fn is_list(&self) -> bool {
        self.value.is_array()
    }

    pub fn table(&self) -> Option<Fields<'f>> {
        let table = self.value.as_table();
        if table.is_none() {
            self.wrong("here a table is wanted");
        }
        // A table begins at its first own line, and that is where somebody looks for what is missing in it.
        Some(Fields::new(self.file, self.path.clone(), self.key_at, table?))
    }

    /// The entries of a list, each with its number, counted from 0.
    pub fn list(&self) -> Option<Vec<Item<'f>>> {
        let Some(list) = self.value.as_array() else {
            self.wrong("here a list in brackets is wanted");
            return None;
        };
        let entry = |(index, value): (usize, &'f Spanned<DeValue<'f>>)| Item {
            file: self.file,
            key: String::new(),
            path: format!("{}[{index}]", self.path),
            key_at: value.span().start,
            span: value.span(),
            value: value.get_ref(),
        };
        Some(list.iter().enumerate().map(entry).collect())
    }

    /// A list of texts.
    pub fn texts(&self) -> Option<Vec<String>> {
        self.list()?.iter().map(|item| item.text().map(String::from)).collect()
    }

    /// A number without quotes has no unit, and one in quotes has one.
    pub fn number(&self) -> Option<Number> {
        let read = match self.value {
            DeValue::Integer(whole) => i64::from_str_radix(whole.as_str(), whole.radix()).map(|number| (number < 0, number.unsigned_abs().to_string())).ok(),
            DeValue::Float(float) => float.as_str().parse::<f64>().ok().filter(|number| number.is_finite()).map(|number| {
                let digits = format!("{}", number.abs());
                (number < 0.0, if digits.contains('.') { digits } else { digits + ".0" })
            }),
            DeValue::String(text) => return self.or_wrong(measure(text)),
            _ => None,
        };
        let number = read.map(|(negative, number)| Number { negative, written: Written { number, unit: None } });
        if number.is_none() {
            self.wrong("here a number is wanted");
        }
        number
    }

    /// A number in SI units. It has to be of this kind.
    pub fn si(&self, wanted: Dimension) -> Option<f64> {
        let number = self.number()?;
        let (size, is) = self.or_wrong(number.written.si().map_err(|wrong| wrong.why))?;
        self.is_a(is, wanted)?;
        Some(if number.negative { -size } else { size })
    }

    pub fn whole<T: TryFrom<i64>>(&self) -> Option<T> {
        let whole = self.value.as_integer().and_then(|whole| i64::from_str_radix(whole.as_str(), whole.radix()).ok()).and_then(|whole| T::try_from(whole).ok());
        if whole.is_none() {
            self.wrong("here a whole number is wanted, and no more than fits");
        }
        whole
    }

    /// `"= a * b"`, or a number.
    pub fn expression(&self) -> Option<Expression> {
        let Some(text) = self.value.as_str().and_then(|text| text.trim_start().strip_prefix('=')) else {
            let Number { negative, written } = self.number()?;
            let measure = Expression::Measure(written);
            return Some(if negative { Expression::Negative(Box::new(measure)) } else { measure });
        };
        self.or_wrong(Expression::read(text).map_err(|wrong| format!("{}, at character {} behind the \"=\"", wrong.why, text[..wrong.at].chars().count() + 1)))
    }

    /// Refuses another kind of quantity than the wanted one.
    pub fn is_a(&self, is: Dimension, wanted: Dimension) -> Option<()> {
        if is == wanted {
            return Some(());
        }
        let plain = |of: Dimension| of == Dimension::NUMBER;
        self.wrong(match (plain(is), plain(wanted)) {
            (true, _) => format!("a number with a unit is wanted here, {}, in quotes", wanted.words()),
            (_, true) => format!("a plain number is wanted here, without quotes, and this is {}", is.words()),
            _ => format!("this is {}, and {} is wanted here", is.words(), wanted.words()),
        });
        None
    }
}

/// `0.10 m` or `-0.20 s`.
fn measure(text: &str) -> Result<Number, String> {
    let (negative, digits) = text.strip_prefix('-').map_or((false, text), |digits| (true, digits));
    match Expression::read(digits) {
        Ok(Expression::Measure(written)) if written.unit.is_some() => Ok(Number { negative, written }),
        Ok(Expression::Measure(_)) => Err(format!("a number without a unit stands without quotes, and this is \"{text}\"")),
        _ => Err(format!("\"{text}\" is no number with a unit, such as \"0.10 m\". An expression begins with \"=\"")),
    }
}
