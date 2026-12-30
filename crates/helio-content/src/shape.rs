//! What a part looks like and where another one can hang on it (docs/tech/06, section 7.1). `helio-shape` makes the geometry.

use alloc::string::String;
use alloc::vec::Vec;

use helio_units::Expression;

/// A part of the shape, such as `nozzle`.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub name: String,
    pub subsystem: Option<String>,
    /// One for each piece. A part that is one piece has one.
    pub pieces: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// Such as `shell` (docs/tech/06, section 1).
    pub primitive: String,
    /// Such as `bell`.
    pub profile: Option<String>,
    pub material: String,
    pub thickness: Option<Expression>,
    /// Puts a wall parallel to its profile.
    pub offset: Option<Expression>,
    pub at: Vec<Expression>,
    pub axis: Vec<Expression>,
    /// Ends it on another one: `part.face`.
    pub joint: Option<String>,
    pub only_if: Option<Expression>,
    /// The arguments of the primitive and its profile, such as `throat_diameter`.
    pub with: Vec<(String, Expression)>,
}

/// A point at which another part can be joined.
#[derive(Clone, Debug, PartialEq)]
pub struct Attach {
    pub id: String,
    /// Such as `thrust`, `propellant-line` or `tank`. Only points of one kind go together.
    pub kind: String,
    /// The part of the shape that it is on.
    pub on: String,
    pub at: Vec<Expression>,
    pub only_if: Option<Expression>,
    /// Such as the `diameter` of a flange.
    pub with: Vec<(String, Expression)>,
}

/// Bolts and plates (docs/tech/06, section 3).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Detail {
    /// The diameter of a fastener, m.
    pub fastener: f64,
    /// Between two of them, in diameters.
    pub pitch: f64,
    pub plate_width: f64,
}
