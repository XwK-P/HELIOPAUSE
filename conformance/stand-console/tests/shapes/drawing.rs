//! BEN-21: what is drawn is what was designed.

use std::collections::BTreeSet;

use conformance_register::{largest, report, smallest};
use conformance_stand_console::articles::{DESIGNS, Engine, TANKS, Tank, X};
use conformance_stand_console::contour::Point;
use conformance_stand_console::outline::from_profile;
use conformance_stand_console::pack::{self, Pick};
use conformance_stand_console::skin::Skin;
use helio_math::DVec3;
use helio_shape::article::{AttachPoint, Level, Physical, ShapeDef, build_mesh, build_physical};

/// The corners of the triangles as places in the half-plane through the axis, each once.
pub fn corners(skin: &Skin) -> Vec<Point> {
    let mut all: Vec<Point> = skin.points.iter().map(|point| [point.x, point.y.hypot(point.z)]).collect();
    all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    all.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-7); // not a limit: the corners of one ring, but for rounding
    all
}

/// The corners that lie farthest one way along the axis: how far that is, and the smallest and largest distance from it.
pub fn end(corners: &[Point], way: f64) -> [f64; 3] {
    let far = largest(corners.iter().map(|corner| way * corner[0]));
    let ring: Vec<f64> = corners.iter().filter(|corner| far - way * corner[0] < 1e-6).map(|corner| corner[1]).collect(); // not a limit: which corners lie at the end
    [way * far, smallest(ring.iter().copied()), largest(ring)]
}

/// What was measured less what was designed. Meters.
#[derive(Default)]
struct Engines {
    throat: Vec<f64>,
    chamber: Vec<f64>,
    exit: Vec<f64>,
    chamber_length: Vec<f64>,
    length: Vec<f64>,
    walls: Vec<f64>,
}

impl Engines {
    /// The hot wall alone, from the plate of the injector to the exit.
    fn add(&mut self, engine: &Engine, hot_wall: &ShapeDef) {
        let skin = Skin::of(&build_mesh(hot_wall, Level::Touch).expect("this engine can exist"));
        let corners = corners(&skin);
        let nearest = smallest(corners.iter().map(|corner| corner[1]));
        let throat = corners.iter().find(|corner| corner[1] - nearest < 1e-6).expect("one of them is the nearest"); // not a limit: finds the throat
        let ([start, inside, outside], [exit, lip, _]) = (end(&corners, -1.0), end(&corners, 1.0));
        self.throat.push(2.0 * throat[1] - engine.throat);
        self.chamber.push(2.0 * inside - engine.chamber_diameter());
        self.exit.push(2.0 * lip - engine.exit_diameter());
        self.chamber_length.push(throat[0] - start - engine.chamber_length());
        self.length.push(exit - start - engine.length());
        // The wall is cut along its normal at both ends. Between them no two corners of its two sides may be closer.
        let profiles = [(start, engine.chamber()), (throat[0], engine.nozzle())].map(|(from, profile)| (from, from_profile(&profile)));
        let is_inside = |corner: &Point| smallest(profiles.iter().map(|(from, away)| away([corner[0] - from, corner[1]]))) < engine.wall / 2.0; // not a limit: on which side of the wall it lies
        let (inner, outer): (Vec<Point>, Vec<Point>) = corners.iter().partition(|corner| is_inside(corner));
        let across = |from: Point| smallest(outer.iter().map(|to| (to[0] - from[0]).hypot(to[1] - from[1])));
        let away_from_the_throat = |corner: &&Point| (corner[0] - throat[0]).abs() > 2.0 * engine.wall; // not a limit: at the throat two pieces meet at an angle
        let thinnest = smallest(inner.iter().filter(away_from_the_throat).map(|corner| across(*corner)));
        self.walls.extend([outside - inside, across([exit, lip]), thinnest].map(|wall| wall - engine.wall));
    }
}

fn worst(errors: Vec<f64>) -> f64 {
    largest(errors.into_iter().map(f64::abs)) * 1000.0
}

#[derive(Default)]
struct Tanks {
    diameter: Vec<f64>,
    barrel: Vec<f64>,
    length: Vec<f64>,
    skins: Vec<f64>,
}

impl Tanks {
    /// Barrel and domes alone.
    fn add(&mut self, tank: &Tank, skin: &ShapeDef) {
        let skin = Skin::of(&build_mesh(skin, Level::Touch).expect("this tank can exist"));
        let mut rings: Vec<f64> =
            skin.cut(DVec3::new(0.43 * tank.barrel, 0.0, 0.0), X).iter().filter(|ring| ring.is_around()).map(|ring| ring.radius()).collect();
        rings.sort_by(f64::total_cmp);
        let [inside, outside] = rings[..] else { panic!("a cut through the barrel shows the two sides of its skin, and here are {} lines", rings.len()) };
        self.diameter.push(2.0 * inside - tank.diameter);
        self.skins.push(outside - inside - tank.barrel_skin);
        // The barrel ends where the inside begins to close.
        let straight: Vec<f64> = corners(&skin).iter().filter(|corner| (corner[1] - inside).abs() < 1e-6).map(|corner| corner[0]).collect(); // not a limit: which corners the barrel has
        self.barrel.push(largest(straight.iter().copied()) - smallest(straight) - tank.barrel);
        // A hair beside the axis, where many triangles meet.
        let middle = DVec3::new(tank.barrel / 2.0, 1.7e-5, 0.9e-5);
        let ends = [X, -X].map(|way| match skin.along(middle, way)[..] {
            [inside, outside] => [inside, outside],
            ref other => panic!("from the middle to the top of a dome one skin is in the way, and here are {} surfaces", other.len()),
        });
        self.length.push(ends[0][0] + ends[1][0] - tank.length());
        self.skins.extend(ends.map(|[inside, outside]| outside - inside - tank.dome_skin));
    }
}

#[test]
fn engines_by_hand() {
    let mut engines = Engines::default();
    DESIGNS.iter().for_each(|engine| engines.add(engine, &engine.hot_wall()));
    report("BEN-21", "engines by hand: largest error of the throat", worst(engines.throat));
    report("BEN-21", "engines by hand: largest error of the chamber's diameter", worst(engines.chamber));
    report("BEN-21", "engines by hand: largest error of the exit", worst(engines.exit));
    report("BEN-21", "engines by hand: largest error of the chamber's length", worst(engines.chamber_length));
    report("BEN-21", "engines by hand: largest error of the length", worst(engines.length));
    report("BEN-21", "engines by hand: largest error of the wall", worst(engines.walls));
}

#[test]
fn tanks_by_hand() {
    let mut tanks = Tanks::default();
    TANKS.iter().for_each(|tank| tanks.add(tank, &tank.skin()));
    report("BEN-21", "tanks by hand: largest error of the diameter", worst(tanks.diameter));
    report("BEN-21", "tanks by hand: largest error of the barrel", worst(tanks.barrel));
    report("BEN-21", "tanks by hand: largest error of the length", worst(tanks.length));
    report("BEN-21", "tanks by hand: largest error of a skin", worst(tanks.skins));
}

/// The same out of the family file that ships: its expressions have to make these sizes from the values of the design.
#[test]
fn engines_from_the_pack() {
    let family = pack::family(pack::ENGINE);
    let mut engines = Engines::default();
    for engine in &DESIGNS {
        let values = pack::design(family, &engine.picks()).expect("the family has these values");
        engines.add(engine, &pack::only(pack::shape_of(family, &values, pack::base()), &["chamber_wall", "bell_wall"]));
    }
    report("BEN-21", "engines from the pack: largest error of the throat", worst(engines.throat));
    report("BEN-21", "engines from the pack: largest error of the chamber's diameter", worst(engines.chamber));
    report("BEN-21", "engines from the pack: largest error of the exit", worst(engines.exit));
    report("BEN-21", "engines from the pack: largest error of the chamber's length", worst(engines.chamber_length));
    report("BEN-21", "engines from the pack: largest error of the length", worst(engines.length));
    report("BEN-21", "engines from the pack: largest error of the wall", worst(engines.walls));
}

#[test]
fn tanks_from_the_pack() {
    let family = pack::family(pack::TANK);
    let mut tanks = Tanks::default();
    for tank in &TANKS {
        let values = pack::design(family, &tank.picks()).expect("the family has these values");
        tanks.add(tank, &pack::only(pack::shape_of(family, &values, pack::base()), &["barrel", "domes"]));
    }
    report("BEN-21", "tanks from the pack: largest error of the diameter", worst(tanks.diameter));
    report("BEN-21", "tanks from the pack: largest error of the barrel", worst(tanks.barrel));
    report("BEN-21", "tanks from the pack: largest error of the length", worst(tanks.length));
    report("BEN-21", "tanks from the pack: largest error of a skin", worst(tanks.skins));
}

/// How many of these parts a design of the family doesn't have, and how many it has beyond them, each by its name and metal.
/// A layer of 0 mm may be in the list or not.
fn unlike(family: &str, picks: &[(&str, &str)], wanted: &[(&str, &str)]) -> usize {
    let family = pack::family(family);
    let picks: Vec<(&str, Pick)> = picks.iter().map(|(name, pick)| (*name, Pick::Name((*pick).into()))).collect();
    let values = pack::design(family, &picks).expect("the family has these values");
    let physical = build_physical(&pack::shape_of(family, &values, pack::base())).expect("this design can exist");
    // not a limit: a layer without a thickness
    let there = physical.elements.into_iter().filter(|element| element.wall_volume != 0.0).map(|element| (element.name, element.material));
    let wanted: BTreeSet<(String, String)> = wanted.iter().map(|(name, metal)| ((*name).into(), (*metal).into())).collect();
    there.collect::<BTreeSet<_>>().symmetric_difference(&wanted).inspect(|part| println!("in one of the two lists only: {part:?}")).count()
}

/// The tables of docs/design/articles/03, section 3.11, and 04, section 4.10. An artist may refine a part but not leave it out.
#[test]
fn every_part_of_the_tables() {
    let engine = |wall: &str| {
        let steel = ["injector", "outer_wall", "exit_ring", "turbopump", "lines"].map(|part| (part, "steel-304l"));
        let wanted = [&steel[..], &[("chamber_wall", wall), ("bell_wall", wall), ("peroxide_tank", "al-2219")]].concat();
        unlike(pack::ENGINE, &[("wall_material", wall)], &wanted)
    };
    let engines: usize = ["nickel", "copper-chromium", "steel-304l"].map(engine).into_iter().sum();
    report("BEN-21", "engines from the pack in three wall metals: parts missing, too many or of another metal", engines as f64);
    let tank = |[metal, insulation]: [&str; 2]| {
        let foam = (insulation == "foam").then_some(("foam", "foam"));
        let shell = ["barrel", "domes", "line"].map(|part| (part, metal));
        let wanted: Vec<_> = shell.into_iter().chain([("gas_fittings", "steel-304l")]).chain(foam).collect();
        unlike(pack::TANK, &[("material", metal), ("insulation", insulation)], &wanted)
    };
    let tanks: usize = [["al-2219", "none"], ["al-2219", "foam"], ["steel-304l", "none"]].map(tank).into_iter().sum();
    report("BEN-21", "tanks from the pack with foam, without and of steel: parts missing, too many or of another metal", tanks as f64);
}

/// How far a point to attach to lies from a stretch of the part's axis, m. Nothing if it isn't there once or is of another kind.
fn off_the_axis(physical: &Physical, id: &str, kind: &str, [low, high]: [f64; 2]) -> f64 {
    let all: Vec<&AttachPoint> = physical.attach.iter().filter(|point| point.id == id && point.kind == kind).collect();
    let [point] = all[..] else { return f64::NAN };
    let beside = [low - point.at.x, point.at.x - high].into_iter().fold(0.0, f64::max); // not a limit: 0 between the two ends
    beside.hypot(point.at.y.hypot(point.at.z))
}

/// Of 3.11: the mount in the middle of the plate, which is 20 mm thick and lies on a dome with a wall of 2 mm, and the two
/// inlets side by side on the upper end of the drum.
#[test]
fn points_of_the_engine() {
    let family = pack::family(pack::ENGINE);
    let mut errors = Vec::new();
    for engine in &DESIGNS {
        let values = pack::design(family, &engine.picks()).expect("the family has these values");
        let physical = build_physical(&pack::shape_of(family, &values, pack::base())).expect("this engine can exist");
        let dome = engine.chamber_length() + 0.1 * engine.throat + engine.chamber_diameter() / 4.0;
        errors.push(off_the_axis(&physical, "mount", "thrust", [-dome - 0.022, -dome]));
        let drum = physical.elements.iter().find(|element| element.name == "turbopump").map_or(DVec3::ZERO * f64::NAN, |drum| drum.center);
        let wide = engine.throat * (engine.pressure / 16.0).sqrt();
        let high = 1.5 * engine.throat * (1.57e5 / pack::number(family, &values, "pump_inlet_pressure")).sqrt();
        let inlets = ["oxygen_inlet", "fuel_inlet"]
            .map(|id| physical.attach.iter().find(|point| point.id == id && point.kind == "propellant-line").map(|point| point.at));
        errors.extend(inlets.map(|at| at.map_or(f64::NAN, |at| (at.x + high).hypot(((at.y - drum.y).hypot(at.z - drum.z) - wide / 2.0).max(0.0))))); // not a limit: 0 on the end of the drum
        errors.push(if inlets[0] == inlets[1] { f64::NAN } else { 0.0 });
    }
    report("BEN-21", "engines from the pack: how far a point to attach to lies from its place", worst(errors));
}

/// Of 4.10: the saddle at the origin, and the outlet at the lower end of the line, which begins inside the lower dome or
/// outside of it.
#[test]
fn points_of_the_tank() {
    let family = pack::family(pack::TANK);
    let mut errors = Vec::new();
    for tank in &TANKS {
        let values = pack::design(family, &tank.picks()).expect("the family has these values");
        let physical = build_physical(&pack::shape_of(family, &values, pack::base())).expect("this tank can exist");
        let end = -tank.diameter / 2.0 * std::f64::consts::FRAC_1_SQRT_2 - pack::number(family, &values, "line_length");
        errors.push(off_the_axis(&physical, "saddle", "tank", [0.0, 0.0]));
        errors.push(off_the_axis(&physical, "outlet", "propellant-line", [end - tank.dome_skin, end]));
    }
    report("BEN-21", "tanks from the pack: how far a point to attach to lies from its place", worst(errors));
}
