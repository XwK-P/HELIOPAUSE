//! BEN-21: what is drawn is what was designed.

use conformance_register::{largest, report, smallest};
use conformance_stand_console::articles::{DESIGNS, Engine, TANKS, Tank, X};
use conformance_stand_console::contour::Point;
use conformance_stand_console::outline::from_profile;
use conformance_stand_console::pack;
use conformance_stand_console::skin::Skin;
use helio_math::DVec3;
use helio_shape::article::{Level, ShapeDef, build_mesh};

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
