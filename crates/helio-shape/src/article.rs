//! A part from its definition: what has mass and touches things, and what is drawn (docs/tech/06, section 2). `helio-content`
//! works the expressions of a family file out first, so only numbers come in here.

use alloc::string::String;
use alloc::vec::Vec;

use helio_math::DVec3;

use crate::Mesh;

/// Every piece of a part, with its numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeDef {
    pub pieces: Vec<Piece>,
    pub attach: Vec<AttachPoint>,
    /// Of a bolt, the distance between two of them in diameters, and the width of a plate.
    pub detail: [f64; 3],
    /// What the figure `dry_mass` says, kg. Every element's share is scaled so that they add up to it.
    pub mass: Option<f64>,
    /// Its serial number and what else is painted on it.
    pub painted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// Such as `nozzle`.
    pub name: String,
    pub primitive: Primitive,
    pub material: String,
    /// kg/m³.
    pub density: f64,
    /// Of the wall, m, along the normal of the surface. Nothing for a solid.
    pub thickness: Option<f64>,
    /// Puts the wall parallel to its profile, this far out.
    pub offset: f64,
    pub at: DVec3,
    pub axis: DVec3,
    /// It ends on this face of another piece, such as `chamber.end`.
    pub joint: Option<String>,
}

/// Lengths in meters, angles in radians.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    /// A wall around an axis.
    Shell(Profile),
    Solid(Profile),
    /// Along a path through these points.
    Pipe {
        diameter: f64,
        bend: f64,
        path: Vec<DVec3>,
    },
    Flange {
        diameter: f64,
        bolts: u32,
    },
    Plate {
        size: [f64; 3],
        bevel: f64,
    },
    Bracket {
        size: [f64; 3],
        ribs: u32,
    },
    /// A hole in another piece.
    Opening {
        diameter: f64,
    },
}

/// A line that is turned around the axis.
#[derive(Clone, Debug, PartialEq)]
pub enum Profile {
    Bell {
        throat: f64,
        exit: f64,
        length_percent: f64,
    },
    Chamber {
        throat: f64,
        contraction: f64,
        length: f64,
    },
    /// `aspect` is its depth over its radius.
    Dome {
        diameter: f64,
        aspect: f64,
    },
    Cylinder {
        diameter: f64,
        length: f64,
    },
    Cone {
        from: f64,
        to: f64,
        length: f64,
    },
    /// Along the axis, and the radius there.
    Points(Vec<[f64; 2]>),
}

/// A point at which another part can be joined.
#[derive(Clone, Debug, PartialEq)]
pub struct AttachPoint {
    pub id: String,
    pub kind: String,
    pub at: DVec3,
    pub axis: DVec3,
    pub diameter: f64,
}

/// What physics needs of a part, in its own frame. SI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Physical {
    pub elements: Vec<Element>,
    pub stations: Vec<Station>,
    /// The corners of each convex piece.
    pub collision: Vec<Vec<DVec3>>,
    pub attach: Vec<AttachPoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub name: String,
    pub material: String,
    pub mass: f64,
    pub wall_volume: f64,
    /// For each height of filling the volume below it and the middle of that.
    pub fill: Vec<(f64, f64, DVec3)>,
    pub outer_area: f64,
    pub inner_area: f64,
    /// Of the wall.
    pub center: DVec3,
    /// Of the wall about its middle, for each unit of density: xx, yy, zz, xy, xz, yz.
    pub second_moments: [f64; 6],
}

/// A cut across the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Station {
    pub along: f64,
    pub section: f64,
    pub second_moments: [f64; 2],
    pub thickness: f64,
}

/// How finely it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// For what stands within reach of the hand.
    Touch,
    Near,
    Middle,
    Far,
    Farthest,
}

impl Level {
    /// The largest gap between the surface and its triangles, m, and the fewest sides of something round. Nothing for the last
    /// one, which has about 200 triangles.
    pub fn fineness(self) -> Option<(f64, u32)> {
        match self {
            Level::Touch => Some((1e-4, 32)),
            Level::Near => Some((2e-3, 24)),
            Level::Middle => Some((0.02, 12)),
            Level::Far => Some((0.2, 8)),
            Level::Farthest => None,
        }
    }
}

/// Why no such thing can exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeError {
    /// Such as `chamber-too-short` or `outlet-too-wide`.
    pub id: String,
    pub piece: String,
}

/// Mass, collision and the points to join to. It never depends on how the part is drawn.
///
/// # Errors
/// The numbers describe nothing that can exist.
pub fn build_physical(def: &ShapeDef) -> Result<Physical, ShapeError> {
    let _ = def;
    unimplemented!("stand/shapes")
}

/// The part as triangles.
///
/// # Errors
/// The numbers describe nothing that can exist.
pub fn build_mesh(def: &ShapeDef, level: Level) -> Result<Mesh, ShapeError> {
    let _ = (def, level);
    unimplemented!("stand/shapes")
}

/// Whether a name or a number on a part is one of a real maker's marks, which nothing that we generate may show.
pub fn is_real_mark(words: &str) -> bool {
    let _ = words;
    unimplemented!("stand/shapes")
}
