//! Sites, bodies and materials (docs/tech/06, sections 3 and 7.2).

use std::collections::BTreeMap;

use helio_content::schema::{ATMOSPHERES, FIRING, PROPERTIES};
use helio_content::{Body, Content, Crew, Job, Material, Position, Site, Store, WorkAt};
use helio_units::Dimension;

use crate::designs::{all_values, schema};
use crate::family::{id, is_id};
use crate::tree::{Fields, Item};

pub fn site(file: &Fields, among: &Content) -> Option<Site> {
    schema(file, "site/1")?;
    let id = id(file.must("id")?);
    let position = file.must("position").and_then(Item::table).and_then(|table| position(&table, among));
    let works = each(file, "works", |item| work(item, among));
    let stores = each(file, "stores", store);
    let crews = each(file, "crews", crew);
    let jobs = each(file, "jobs", |item| job(item));
    if let Some(table) = file.table("jobs") {
        table.all().filter(|item| item.is_table()).filter_map(Item::table).for_each(|job| follows(&job, &jobs, &crews));
    }
    Some(Site { id: id?, position: position?, works, stores, crews, jobs })
}

/// What a table of tables holds, in the order of the file.
fn each<T>(file: &Fields, key: &str, read: impl Fn(&Item) -> Option<T>) -> Vec<T> {
    file.table(key).iter().flat_map(|table| table.all().filter_map(&read).collect::<Vec<_>>()).collect()
}

fn position(table: &Fields, among: &Content) -> Option<Position> {
    let body = table.must("body")?;
    if !body.text().is_some_and(|id| among.bodies.contains_key(id)) {
        body.wrong("there is no such body");
    }
    let angle = |key: &str, most: f64| {
        let item = table.must(key)?;
        let angle = item.si(Dimension::ANGLE)?;
        if angle.abs() > helio_units::degrees(most) {
            item.wrong(format!("this is over {most} deg"));
        }
        Some(angle)
    };
    let (latitude, longitude) = (angle("latitude", 90.0), angle("longitude", 180.0));
    let position = Position { body: body.text()?.into(), latitude: latitude?, longitude: longitude?, height: table.number("height", Dimension::LENGTH)? };
    table.unknown();
    Some(position)
}

fn work(item: &Item, among: &Content) -> Option<WorkAt> {
    let table = item.table()?;
    let of = table.must("type")?;
    let Some(family) = among.works.get(of.text()?) else {
        of.wrong("there is no such type of work");
        return None;
    };
    let places: u32 = table.must("places")?.whole()?;
    if places == 0 {
        table.must("places")?.wrong("a work takes one test at least");
    }
    let values = table.must("values").and_then(Item::table).map(|values| all_values(&values, family))?;
    table.unknown();
    Some(WorkAt { name: item.key.clone(), of: family.id.clone(), places, values })
}

fn store(item: &Item) -> Option<Store> {
    let table = item.table()?;
    let store = Store { name: item.key.clone(), holds: above(&table, "holds", Dimension::MASS)?, refilled: above(&table, "refilled", Dimension::TIME)? };
    table.unknown();
    Some(store)
}

fn crew(item: &Item) -> Option<Crew> {
    let table = item.table()?;
    let crew = Crew { name: item.key.clone(), people: above(&table, "people", Dimension::NUMBER)?, each: above(&table, "each", Dimension::TIME)? };
    table.unknown();
    Some(crew)
}

/// A number that has to be there, and above 0.
fn above(table: &Fields, key: &str, dimension: Dimension) -> Option<f64> {
    let item = table.must(key)?;
    let number = item.si(dimension)?;
    if number <= 0.0 {
        item.wrong("this has to be more than 0");
    }
    Some(number)
}

fn job(item: &Item) -> Option<Job> {
    let table = item.table()?;
    let job = Job {
        name: item.key.clone(),
        crew: table.text("crew")?.into(),
        after: table.maybe_text("after"),
        hours: table.number_or_0("hours", Dimension::TIME),
        shortest: table.number_or_0("shortest", Dimension::TIME),
    };
    table.unknown();
    Some(job)
}

/// Whether the crew of a job is there, and the job that it follows.
fn follows(job: &Fields, jobs: &[Job], crews: &[Crew]) {
    let named = |key: &str, known: &dyn Fn(&str) -> bool, why: &str| {
        let item = job.get(key);
        item.filter(|item| item.is_text() && !item.text().is_some_and(known)).into_iter().for_each(|item| item.wrong(why));
    };
    named("crew", &|name| crews.iter().any(|crew| crew.name == name), "this Site has no such crew");
    named("after", &|name| name == FIRING || jobs.iter().any(|job| job.name == name), "a job follows another one of this Site, or `firing`");
    // The first jobs in a chain follow nothing or the firing. Otherwise none of them would ever begin.
    let mut at = job.get("after").filter(|item| item.is_text()).and_then(Item::text);
    for _ in 0..=jobs.len() {
        let Some(next) = at.and_then(|name| jobs.iter().find(|job| job.name == name)) else { return };
        at = next.after.as_deref();
    }
    job.wrong("this job waits for itself".into());
}

pub fn body(file: &Fields, ephemeris: &[&str]) -> Option<Body> {
    schema(file, "body/1")?;
    let known = |item: &Item, names: &[&str]| {
        let name = item.text()?;
        if !names.contains(&name) {
            item.wrong(format!("`{name}` isn't one of {}", names.join(", ")));
        }
        Some(name.to_owned())
    };
    Some(Body {
        id: id(file.must("id")?)?,
        ephemeris: known(file.must("ephemeris")?, ephemeris)?,
        atmosphere: file.get("atmosphere").and_then(|item| known(item, &ATMOSPHERES)),
        landable: file.must("landable")?.yes()?,
    })
}

/// An entry of the material library. Its id stands in choices, so it has no dot and no pack before it.
pub fn material(file: &Fields) -> Option<Material> {
    schema(file, "material/1")?;
    let id = file.must("id")?;
    if !id.text().is_some_and(is_id) {
        id.wrong("the id of a material has lower-case letters, digits and \"-\", and begins with a letter");
    }
    let density = above(file, "density", Dimension::DENSITY);
    let mut properties = BTreeMap::new();
    for item in file.table("properties").iter().flat_map(Fields::all) {
        let Some((_, dimension)) = PROPERTIES.iter().find(|(name, _)| *name == item.key) else {
            item.wrong_key(format!("no model asks for `{}`. There are {}", item.key, PROPERTIES.map(|(name, _)| name).join(", ")));
            continue;
        };
        properties.extend(property(item, *dimension).map(|points| (item.key.clone(), points)));
    }
    let look = file.table("look").iter().flat_map(Fields::all).filter_map(|item| Some((item.key.clone(), item.si(Dimension::NUMBER)?))).collect();
    Some(Material { id: id.text()?.into(), density: density?, properties, look })
}

/// One number for every temperature, or `[["20 K", "600 MPa"], ["295 K", "434 MPa"]]`.
fn property(item: &Item, dimension: Dimension) -> Option<Vec<(f64, f64)>> {
    if !item.is_list() {
        return item.si(dimension).map(|value| vec![(ROOM, value)]);
    }
    let point = |item: &Item| {
        let pair = item.list()?;
        let [at, is] = &pair[..] else {
            item.wrong("here a temperature and a value are wanted");
            return None;
        };
        Some((at.si(Dimension::TEMPERATURE)?, is.si(dimension)?))
    };
    let points: Vec<(f64, f64)> = item.list()?.iter().map(point).collect::<Vec<_>>().into_iter().collect::<Option<_>>()?;
    if points.is_empty() || points.windows(2).any(|pair| pair[1].0 <= pair[0].0) {
        item.wrong("the temperatures go up, and there is one at least");
    }
    Some(points)
}

/// The temperature at which a number stands that holds for all of them, K.
const ROOM: f64 = 295.0;
