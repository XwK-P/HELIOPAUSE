//! A scenario file: one craft, where it starts, and the sky it flies in (conformance/ground/README.md).

use std::sync::Arc;

use helio_ephemeris::{Body, Ephemeris};
use helio_frames::{BodyId, FrameId, State};
use helio_sched::{ObjectId, StaticData};
use helio_time::SimTime;
use helio_world::campaign::{Craft, World};
use serde::{Deserialize, Serialize};
use sim_orbit::{Bulk, Flight};

/// The planets from 1951 to 2149. They are part of the program, so it needs no file beside it.
static PLANETS: &[u8] = include_bytes!("../../helio-ephemeris/tables/planets.bin");

/// The craft of a scenario. There is only one.
pub const CRAFT: ObjectId = ObjectId(1);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    start: Start,
    craft: CraftEntry,
    #[serde(default)]
    body: Vec<BodyEntry>,
    #[serde(default)]
    check: Vec<Check>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Start {
    Ticks(i64),
    Utc(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CraftEntry {
    name: String,
    mass: f64,
    sunlit_area: f64,
    about: String,
    r: [f64; 3],
    v: [f64; 3],
    #[serde(default)]
    targets: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyEntry {
    name: String,
    gm: f64,
    radius: f64,
    sphere: Option<f64>,
    at: [f64; 3],
}

/// What must hold at the end of the flight.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub id: String,
    pub quantity: Quantity,
    pub from: String,
    pub below: f64,
    pub state: Expected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Quantity {
    /// From the center of a body, m.
    Distance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Expected {
    Passing,
    /// It may fail for now.
    Target,
}

pub struct Scenario {
    pub data: Arc<StaticData>,
    pub world: World,
    pub checks: Vec<Check>,
}

impl Scenario {
    /// Why it can't be used, if it can't.
    pub fn read(path: &str) -> Result<Scenario, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path} can't be read: {e}."))?;
        Scenario::from_text(&text).map_err(|e| format!("{path}: {e}"))
    }

    pub fn from_text(text: &str) -> Result<Scenario, String> {
        let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
        let sky = if file.body.is_empty() { real_sky()? } else { made_sky(file.body)? };
        let start = match file.start {
            Start::Ticks(ticks) => SimTime(ticks),
            Start::Utc(date) => utc(&date)?,
        };
        let start = known(&sky, start)?;
        let craft = craft(&sky, start, file.craft)?;
        for check in &file.check {
            body(&sky, &check.from)?;
            finite("below", &[check.below])?;
        }
        let data = Arc::new(StaticData::planets(sky));
        let mut world = World::new(start, data.hash());
        world.crafts.0.insert(CRAFT, craft);
        Ok(Scenario { data, world, checks: file.check })
    }
}

fn real_sky() -> Result<Ephemeris, String> {
    Ephemeris::from_file(PLANETS).map_err(|e| format!("The planets can't be used: {}.", e.0))
}

/// A sky for tests, in which the right answer is known in closed form.
fn made_sky(entries: Vec<BodyEntry>) -> Result<Ephemeris, String> {
    let mut bodies: Vec<(Body, helio_math::DVec3)> = Vec::new();
    for BodyEntry { name, gm, radius, sphere, at } in entries {
        finite("at", &at)?;
        for (what, value) in [("gm", gm), ("radius", radius), ("sphere", sphere.unwrap_or(1.0))] {
            above_zero(what, value)?;
        }
        if name == BARYCENTER || bodies.iter().any(|(body, _)| body.name == name) {
            return Err(format!("Another body is called {name}."));
        }
        bodies.push((Body::still(&name, gm, radius, sphere), at.into()));
    }
    let without = bodies.iter().filter(|(body, _)| body.sphere.is_none()).count();
    if without != 1 {
        return Err(format!("One body has no sphere of influence, and here {without} have none."));
    }
    Ok(Ephemeris::at_rest(bodies))
}

fn craft(sky: &Ephemeris, start: SimTime, entry: CraftEntry) -> Result<Craft, String> {
    let CraftEntry { name, mass, sunlit_area, about, r, v, targets } = entry;
    finite("r", &r)?;
    finite("v", &v)?;
    above_zero("mass", mass)?;
    finite("sunlit_area", &[sunlit_area])?;
    if sunlit_area < 0.0 {
        return Err("sunlit_area is less than zero.".into());
    }
    let targets = targets.iter().map(|target| body(sky, target)).collect::<Result<Vec<BodyId>, String>>()?;
    if (1..targets.len()).any(|n| targets[..n].contains(&targets[n])) {
        return Err("A target is there twice.".into());
    }
    let (from, first) = (frame(sky, &about)?, State { r: r.into(), v: v.into() });
    if sky.bodies().any(|(id, _)| (sky.state(id, from, start.into()).r - first.r).length() < 1.0) {
        return Err("The craft starts at the center of a body.".into());
    }
    let bulk = Bulk { mass, sunlit_area };
    let coast = Flight { sky, bulk, targets: &targets, held: None }.begin(start, from, first);
    Ok(Craft { name, bulk, targets, held: None, warned: false, coast })
}

pub const BARYCENTER: &str = "barycenter";

/// A body by its name.
pub fn body(sky: &Ephemeris, name: &str) -> Result<BodyId, String> {
    sky.find(name).ok_or(format!("There is no body called {name}."))
}

/// A place to measure from.
pub fn frame(sky: &Ephemeris, name: &str) -> Result<FrameId, String> {
    if name == BARYCENTER { Ok(FrameId::Barycentric) } else { body(sky, name).map(FrameId::Body) }
}

/// A date as a time.
pub fn utc(date: &str) -> Result<SimTime, String> {
    helio_time::from_utc(date).ok_or(format!("{date} is not a date in UTC such as 1977-09-05T12:56:00Z."))
}

/// A time at which the sky is known.
pub fn known(sky: &Ephemeris, at: SimTime) -> Result<SimTime, String> {
    if sky.is_known(at) { Ok(at) } else { Err(format!("Where the bodies are at {} is not known.", at.0)) }
}

/// Beyond this the square of a distance or its cube over a pull may not be a number any more.
const LARGEST: f64 = 1e30;

fn finite(what: &str, values: &[f64]) -> Result<(), String> {
    if values.iter().all(|x| x.abs() <= LARGEST) { Ok(()) } else { Err(format!("{what} is not a number up to {LARGEST:e}.")) }
}

fn above_zero(what: &str, value: f64) -> Result<(), String> {
    if value > 0.0 { finite(what, &[value]) } else { Err(format!("{what} is not a number above zero.")) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const GOOD: &str = r#"
start = "1977-09-05T12:56:00Z"
[craft]
name = "probe"
mass = 822
sunlit_area = 0.0
about = "rock"
r = [2.0e6, 0, 0]
v = [0, 0, 0]
targets = ["rock"]
[[body]]
name = "star"
gm = 1.0
radius = 1.0
at = [0, 0, 0]
[[body]]
name = "rock"
gm = 1.0
radius = 1.0
sphere = 5.0e6
at = [1.0e9, 0, 0]
"#;

    #[test]
    fn reads_a_scenario() {
        let read = Scenario::from_text(GOOD).expect("it can be used");
        let craft = &read.world.crafts.0[&CRAFT];
        assert_eq!((craft.name.as_str(), craft.bulk.mass, craft.targets.as_slice()), ("probe", 822.0, [BodyId(1)].as_slice()));
        assert_eq!((craft.coast.origin, craft.coast.state.r.x), (BodyId(1), 2.0e6));
        assert_eq!(Some(read.world.clock), helio_time::from_utc("1977-09-05T12:56:00Z"));
    }

    #[test]
    fn refuses_what_has_no_meaning() {
        let changes = [
            ("start = \"1977-09-05T12:56:00Z\"", "start = 9000000000000000000"),
            ("mass = 822", "mass = 0"),
            ("sunlit_area = 0.0", "sunlit_area = -1.0"),
            ("r = [2.0e6, 0, 0]", "r = [0, 0, 0]"),
            ("r = [2.0e6, 0, 0]", "r = [inf, 0, 0]"),
            ("v = [0, 0, 0]", "v = [0, nan, 0]"),
            ("v = [0, 0, 0]", "v = [0, 0, 1e31]"),
            ("mass = 822", "mass = nan"),
            ("targets = [\"rock\"]", "targets = [\"rock\", \"rock\"]"),
            ("targets = [\"rock\"]", "targets = [\"moon\"]"),
            ("name = \"star\"", "name = \"rock\""),
            ("name = \"star\"", "name = \"barycenter\""),
            ("sphere = 5.0e6", ""),
            ("sphere = 5.0e6", "sphere = -5.0e6"),
        ];
        for (what, instead) in changes {
            assert!(GOOD.contains(what), "{what}");
            assert!(Scenario::from_text(&GOOD.replacen(what, instead, 1)).is_err(), "{instead}");
        }
    }
}
