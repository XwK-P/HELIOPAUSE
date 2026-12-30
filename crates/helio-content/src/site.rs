//! Sites and bodies (docs/tech/06, section 7.2).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Chosen;

#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    pub id: String,
    pub position: Position,
    pub works: Vec<WorkAt>,
    pub stores: Vec<Store>,
    pub crews: Vec<Crew>,
    pub jobs: Vec<Job>,
}

/// A place on the ground. Angles in radians, heights in meters over the reference surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub body: String,
    pub latitude: f64,
    pub longitude: f64,
    pub height: f64,
}

/// A fixed work, such as `stand`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkAt {
    pub name: String,
    /// Such as `base.test-stand`.
    pub of: String,
    /// How many tests it takes at once.
    pub places: u32,
    pub values: BTreeMap<String, Chosen>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Store {
    pub name: String,
    /// kg, when it is full.
    pub holds: f64,
    /// The seconds in which an empty one fills up, at a steady rate.
    pub refilled: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crew {
    pub name: String,
    pub people: f64,
    /// Seconds of work of each in a day.
    pub each: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub name: String,
    pub crew: String,
    /// The job that it follows, or `firing`.
    pub after: Option<String>,
    /// Seconds of one person's work that the Site itself adds.
    pub hours: f64,
    /// Seconds.
    pub shortest: f64,
}

/// A planet or a moon. Its size and its mass stand in the ephemeris.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub id: String,
    /// By the name that the ephemeris has for it.
    pub ephemeris: String,
    /// The model of its atmosphere, such as `earth`.
    pub atmosphere: Option<String>,
    pub landable: bool,
}
