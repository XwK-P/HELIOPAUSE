//! BEN-04: that the game keeps what stands in the files. The tables of the documents say what the shipped files hold, and many of their
//! cells are what a field is when nobody writes it. So a reader that skips a field would look right on the shipped files alone.

use conformance_register::report;
use conformance_stand::anew::{from_z, names, put};
use conformance_stand::found::Found;
use conformance_stand::pack::{base, file, listed};
use helio_content::{Family, Offered, Status};
use helio_units::Expression;
use toml::{Table, Value};

/// A family file, a value and a channel and a point of it, and a comparison in which only values of a design stand.
struct Shipped {
    path: &'static str,
    id: &'static str,
    channel: &'static str,
    point: &'static str,
    only_if: &'static str,
    /// A choice, for a constant that hangs on it.
    choice: &'static str,
}

const SHIPPED: [Shipped; 2] = [
    Shipped {
        path: "families/engine/liquid-engine.family.toml",
        id: "base.liquid-engine",
        channel: "nozzle_wall_temp",
        point: "mount",
        only_if: "chamber_pressure > 20 bar",
        choice: "build",
    },
    Shipped {
        path: "families/tank/tank.family.toml",
        id: "base.tank",
        channel: "shell_strain",
        point: "saddle",
        only_if: "barrel_length > 2 m",
        choice: "material",
    },
];

impl Shipped {
    fn table(&self) -> Table {
        file(self.path).parse().unwrap_or_else(|e| panic!("{}: {e}", self.path))
    }

    fn family(&self) -> &'static Family {
        base().families.get(self.id).unwrap_or_else(|| panic!("the pack has no family {}", self.id))
    }

    /// What the game reads from the file with these changes.
    fn changed(&self, change: impl FnOnce(&mut Table)) -> Family {
        let mut table = self.table();
        change(&mut table);
        let text = from_z(&table);
        helio_content_load::family(&text, self.path, base())
            .unwrap_or_else(|problems| panic!("{} with a change doesn't load:\n{}", self.path, listed(&problems)))
    }

    fn names_of_the_choice(&self) -> Vec<String> {
        match self.family().parameter(self.choice).map(|parameter| &parameter.offers) {
            Some(Offered::OneOf { names, .. }) => names.clone(),
            other => panic!("{} should be a choice and is {other:?}", self.choice),
        }
    }
}

fn expression(text: &str) -> Expression {
    Expression::read(text).unwrap_or_else(|wrong| panic!("\"{text}\" is an expression, and the game says: {wrong:?}"))
}

/// The tree of an expression as a file writes it: `"= a * b"`, or a number with its unit, or a bare one.
fn tree(value: &Value) -> Expression {
    value.as_str().map_or_else(|| expression(&value.to_string()), |text| expression(text.trim_start_matches('=').trim()))
}

#[test]
fn a_change_of_a_field_reaches_the_game() {
    let mut found = Found::about("fields");
    for shipped in SHIPPED {
        let path = shipped.path;
        let names = shipped.names_of_the_choice();
        let lines: Vec<(String, f64)> = names.iter().enumerate().map(|(index, name)| (name.clone(), 1.25 + index as f64)).collect();
        let read = shipped.changed(|table| {
            put(table, "status", "speculative");
            put(table, &format!("channels.{}.if", shipped.channel), shipped.only_if);
            put(table, &format!("attach.{}.if", shipped.point), shipped.only_if);
            put(table, "constants.tried.by", shipped.choice);
            lines.iter().for_each(|(name, value)| put(table, &format!("constants.tried.{name}"), *value));
            put(table, "work.build.tried", "= 10 h * tried");
            put(table, "detail.pitch", 7);
        });
        let only_if = Some(expression(shipped.only_if));
        found.same(&format!("{path}: the status"), &read.status, &Status::Speculative);
        found.same(&format!("{path}: the pitch"), &read.detail.pitch, &7.0);
        found.same(&format!("{path}: when it has the channel"), &read.channel(shipped.channel).and_then(|channel| channel.only_if.clone()), &only_if);
        let point = read.attach.iter().find(|point| point.id == shipped.point);
        found.same(&format!("{path}: when it has the point"), &point.and_then(|point| point.only_if.clone()), &only_if);
        let constant = read.constants.iter().find(|constant| constant.name == "tried");
        found.same(&format!("{path}: on what a constant hangs"), &constant.map(|constant| constant.by.as_str()), &Some(shipped.choice));
        let sorted = |mut lines: Vec<(String, f64)>| {
            lines.sort_by(|a, b| a.0.cmp(&b.0));
            lines
        };
        found.same(&format!("{path}: a constant"), &constant.map(|constant| sorted(constant.lines.clone())), &Some(sorted(lines)));
        let build = read.work.iter().find(|table| table.name == "build");
        let entry = build.and_then(|table| table.entries.iter().find(|(name, _)| name == "tried")).map(|(_, hours)| hours.clone());
        found.same(&format!("{path}: an entry of work"), &entry, &Some(expression("10 h * tried")));
    }
    report("BEN-04", "family files: fields whose change doesn't reach the game", found.count());
}

/// The parts of the files that no table gives, or gives in words alone.
#[test]
fn the_game_holds_what_the_files_say() {
    let mut found = Found::about("fields");
    for shipped in SHIPPED {
        let (path, table, family) = (shipped.path, shipped.table(), shipped.family());
        rows(&mut found, path, &table, family);
        for name in names(&table, "constants") {
            found.holds(family.constants.iter().any(|constant| constant.name == name), || format!("{path}: the constant {name} is lost"));
        }
        for work in names(&table, "work") {
            let of = family.work.iter().find(|table| table.name == work);
            for (entry, hours) in table["work"][&work].as_table().expect("the entries of work are a table") {
                let is = of.and_then(|table| table.entries.iter().find(|(name, _)| name == entry)).map(|(_, hours)| hours.clone());
                found.same(&format!("{path}: work.{work}.{entry}"), &is, &Some(tree(hours)));
            }
        }
        shape(&mut found, path, &table, family);
    }
    report("BEN-04", "family files: fields that the game holds otherwise than the file", found.count());
}

fn rows(found: &mut Found, path: &str, table: &Table, family: &Family) {
    let rows = table.get("console").and_then(|console| console.get("rows")).and_then(Value::as_array).unwrap_or_else(|| panic!("{path} has no rows"));
    let name = |name: &Value| name.as_str().unwrap_or_else(|| panic!("{path} has {name} in a row")).to_owned();
    let should: Vec<Vec<String>> = rows.iter().map(|row| row.as_array().expect("a row is a list").iter().map(name).collect()).collect();
    found.same(&format!("{path}: the rows on the Console"), &family.rows, &should);
}

/// The pieces of each part, and what each point is on.
fn shape(found: &mut Found, path: &str, table: &Table, family: &Family) {
    let text = |table: &Value, key: &str| table.get(key).and_then(Value::as_str).map(String::from);
    for part in names(table, "shape") {
        let of = &table["shape"][&part];
        let pieces = of.get("pieces").and_then(Value::as_array).cloned().unwrap_or_else(|| vec![of.clone()]);
        // A piece takes from its part what it doesn't say itself.
        let should: Vec<_> = pieces.iter().map(|piece| ["primitive", "profile", "material"].map(|key| text(piece, key).or(text(of, key)))).collect();
        let part_of = family.shape.iter().find(|shape| shape.name == part);
        let is = part_of
            .map(|shape| shape.pieces.iter().map(|piece| [Some(piece.primitive.clone()), piece.profile.clone(), Some(piece.material.clone())]).collect());
        found.same(&format!("{path}: the pieces of {part}"), &is, &Some(should));
    }
    for id in names(table, "attach") {
        let of = &table["attach"][&id];
        let point = family.attach.iter().find(|point| point.id == id);
        found.same(&format!("{path}: what {id} is on"), &point.map(|point| point.on.clone()), &text(of, "on"));
        let at: Option<Vec<Expression>> = of.get("at").and_then(Value::as_array).map(|at| at.iter().map(tree).collect());
        found.same(&format!("{path}: where {id} is"), &point.map(|point| point.at.clone()), &at);
    }
}

#[test]
fn lists_stand_in_the_order_of_the_file() {
    let mut found = Found::about("lists");
    for shipped in SHIPPED {
        let (path, table) = (shipped.path, shipped.table());
        let read = shipped.changed(|_| {});
        let mut order = |what: &str, is: Vec<String>, at: &str| {
            let mut should = names(&table, at);
            should.sort();
            should.reverse();
            found.same(&format!("{path}, from Z to A: {what}"), &is, &should);
        };
        order("the values", read.parameters.iter().map(|parameter| parameter.name.clone()).collect(), "parameters");
        order("the channels", read.channels.iter().map(|channel| channel.name.clone()).collect(), "channels");
        order("the parts of the shape", read.shape.iter().map(|part| part.name.clone()).collect(), "shape");
        order("the points", read.attach.iter().map(|point| point.id.clone()).collect(), "attach");
        order("the constants", read.constants.iter().map(|constant| constant.name.clone()).collect(), "constants");
        order("the tables of work", read.work.iter().map(|table| table.name.clone()).collect(), "work");
        for of in &read.work {
            order("the entries of work", of.entries.iter().map(|(name, _)| name.clone()).collect(), &format!("work.{}", of.name));
        }
    }
    report("BEN-04", "family files: lists in another order than the file's", found.count());
}
