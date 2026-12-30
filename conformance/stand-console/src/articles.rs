//! The parts of the Stand as the documents describe them, written out by hand: what the two walls of an engine and the skin of
//! a tank are (docs/design/articles/03, sections 3.11 and 3.12, and 04, sections 4.10 and 4.11). So the shapes can be tested
//! before a family file exists, and apart from it.

use helio_math::DVec3;
use helio_shape::article::{Piece, Primitive, Profile, ShapeDef};

use crate::contour::chamber_length;
use crate::pack::Pick;

/// The x axis of a part is its own.
pub const X: DVec3 = DVec3::new(1.0, 0.0, 0.0);
/// Of a bolt, between two of them, and the width of a plate.
const DETAIL: [f64; 3] = [0.012, 5.0, 1.2];

/// A wall around the axis, whose profile begins at `at`.
pub fn wall(name: &str, profile: Profile, thickness: f64, at: DVec3, axis: DVec3) -> Piece {
    Piece { primitive: Primitive::Shell(profile), thickness: Some(thickness), ..piece(name, at, axis) }
}

pub fn solid(name: &str, profile: Profile, at: DVec3, axis: DVec3) -> Piece {
    Piece { primitive: Primitive::Solid(profile), ..piece(name, at, axis) }
}

/// Through these points of the part.
pub fn pipe(name: &str, diameter: f64, thickness: Option<f64>, bend: f64, path: Vec<DVec3>) -> Piece {
    Piece { primitive: Primitive::Pipe { diameter, bend, path }, thickness, ..piece(name, DVec3::ZERO, X) }
}

pub fn piece(name: &str, at: DVec3, axis: DVec3) -> Piece {
    Piece {
        name: name.into(),
        primitive: Primitive::Solid(Profile::Cylinder { diameter: 1.0, length: 1.0 }),
        material: "steel-304l".into(),
        density: 7900.0,
        thickness: None,
        offset: 0.0,
        at,
        axis,
        joint: None,
    }
}

pub fn part(pieces: Vec<Piece>) -> ShapeDef {
    ShapeDef { pieces, detail: DETAIL, ..ShapeDef::default() }
}

/// The numbers of an engine that its hot wall follows from. SI.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    pub name: &'static str,
    pub throat: f64,
    pub area_ratio: f64,
    pub contraction: f64,
    pub characteristic: f64,
    /// Share of a cone of 15°.
    pub bell: f64,
    pub wall: f64,
    /// Bar. The bell and the chamber don't depend on it, but pumps and lines do.
    pub pressure: f64,
}

const A: Engine = Engine { name: "A", throat: 0.240, area_ratio: 4.0, contraction: 3.0, characteristic: 1.0, bell: 0.8, wall: 0.0025, pressure: 16.0 };

/// The ten designs of 3.12, with the walls that its table gives.
pub const DESIGNS: [Engine; 10] = [
    A,
    Engine { name: "B", pressure: 20.0, wall: 0.0031, ..A },
    Engine { name: "C", throat: 0.120, ..A },
    Engine { name: "D", throat: 0.300, area_ratio: 6.0, wall: 0.0031, ..A },
    Engine { name: "E", pressure: 30.0, wall: 0.0034, ..A },
    Engine { name: "F", pressure: 18.0, ..A },
    Engine { name: "G", ..A },
    Engine { name: "H", ..A },
    Engine { name: "I", contraction: 2.0, characteristic: 0.8, ..A },
    Engine { name: "J", bell: 1.0, ..A },
];

impl Engine {
    pub fn chamber_diameter(&self) -> f64 {
        self.throat * self.contraction.sqrt()
    }

    pub fn exit_diameter(&self) -> f64 {
        self.throat * self.area_ratio.sqrt()
    }

    pub fn chamber_length(&self) -> f64 {
        chamber_length(self.throat, self.contraction, self.characteristic)
    }

    /// Injector to exit.
    pub fn length(&self) -> f64 {
        self.chamber_length() + self.bell * (self.exit_diameter() - self.throat) / 2.0 / 15.0_f64.to_radians().tan()
    }

    /// What sets the same engine in the family of the pack.
    pub fn picks(&self) -> Vec<(&'static str, Pick)> {
        let numbers = [
            ("throat_diameter", self.throat),
            ("area_ratio", self.area_ratio),
            ("contraction_ratio", self.contraction),
            ("characteristic_length", self.characteristic),
            ("bell_length", self.bell),
            ("wall_thickness", self.wall),
            ("chamber_pressure", self.pressure * 1e5),
        ];
        numbers.map(|(name, value)| (name, Pick::Near(value))).to_vec()
    }

    pub fn chamber(&self) -> Profile {
        Profile::Chamber { throat: self.throat, contraction: self.contraction, length: self.chamber_length() }
    }

    pub fn nozzle(&self) -> Profile {
        Profile::Bell { throat: self.throat, exit: self.exit_diameter(), length_percent: 100.0 * self.bell }
    }

    /// The two pieces of the hot wall. The origin is the middle of the throat.
    pub fn hot_wall(&self) -> ShapeDef {
        let chamber = wall("chamber_wall", self.chamber(), self.wall, DVec3::new(-self.chamber_length(), 0.0, 0.0), X);
        part(vec![chamber, wall("bell_wall", self.nozzle(), self.wall, DVec3::ZERO, X)])
    }
}

/// The numbers of a tank that its skin follows from. SI.
#[derive(Clone, Copy, Debug)]
pub struct Tank {
    /// By its name among the choices of the family.
    pub contents: &'static str,
    pub diameter: f64,
    pub barrel: f64,
    pub barrel_skin: f64,
    pub dome_skin: f64,
}

/// The two supplied tanks (4.11).
pub const TANKS: [Tank; 2] = [
    Tank { contents: "lox", diameter: 1.10, barrel: 1.12, barrel_skin: 0.0016, dome_skin: 0.0016 },
    Tank { contents: "ethanol75", diameter: 1.10, barrel: 1.17, barrel_skin: 0.0016, dome_skin: 0.0016 },
];

impl Tank {
    /// What sets the same tank in the family of the pack.
    pub fn picks(&self) -> Vec<(&'static str, Pick)> {
        let numbers = [("diameter", self.diameter), ("barrel_length", self.barrel), ("barrel_skin", self.barrel_skin), ("dome_skin", self.dome_skin)];
        let contents = ("contents", Pick::Name(self.contents.into()));
        numbers.map(|(name, value)| (name, Pick::Near(value))).into_iter().chain([contents]).collect()
    }

    /// Dome to dome, inside.
    pub fn length(&self) -> f64 {
        self.barrel + self.diameter * std::f64::consts::FRAC_1_SQRT_2
    }

    /// The barrel and its two domes. The origin is the middle of the lower dome's rim, and x points up.
    pub fn skin(&self) -> ShapeDef {
        let dome = Profile::Dome { diameter: self.diameter, aspect: std::f64::consts::FRAC_1_SQRT_2 };
        let barrel = wall("barrel", Profile::Cylinder { diameter: self.diameter, length: self.barrel }, self.barrel_skin, DVec3::ZERO, X);
        let lower = wall("domes", dome.clone(), self.dome_skin, DVec3::ZERO, -X);
        part(vec![barrel, lower, wall("domes", dome, self.dome_skin, DVec3::new(self.barrel, 0.0, 0.0), X)])
    }
}
