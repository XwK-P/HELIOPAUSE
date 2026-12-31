//! Typed definitions: what a content pack says of parts, designs, Sites and words (docs/tech/06, section 7), and the lists that the
//! guided steps read (docs/design/teaching/02-guided-steps.md).
//!
//! Nothing here opens a file. `helio-content-load` reads the texts and hands over a [`Content`], or says what is wrong with them.
#![no_std]
extern crate alloc;

pub mod acts;
pub mod bracket;
mod campaign;
mod design;
mod facts;
mod family;
pub mod geometry;
mod material;
pub mod schema;
mod shape;
mod site;
mod text;
pub mod write;

pub use campaign::{BeforeUnit, Campaign, Fired};
pub use design::{Block, Chosen, Draft, DraftPart, Joint, OpenPart, Point, Solve, Values, Vehicle};
pub use facts::{Fact, Happens, Holds, Known, Says};
pub use family::{Channel, ChannelKind, Constant, Family, Instrument, LoadOf, Offered, Parameter, Range, Sensors, Status, WorkTable};
pub use material::Material;
pub use shape::{Attach, Detail, Piece, Shape};
pub use site::{Body, Crew, Job, Position, Site, Store, WorkAt};
pub use text::{NoWords, Step, Term, Texts};

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

/// Everything that the packs in use define, by id. It never changes while a campaign runs on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Content {
    pub packs: Vec<Pack>,
    pub families: BTreeMap<String, Arc<Family>>,
    /// Those that come with a pack, such as `base.stand-engine`.
    pub blocks: BTreeMap<String, Arc<Block>>,
    pub vehicles: BTreeMap<String, Arc<Vehicle>>,
    /// The types of fixed works, such as `base.test-stand`. They are written like a family, without subsystems and without hours.
    pub works: BTreeMap<String, Arc<Family>>,
    pub sites: BTreeMap<String, Arc<Site>>,
    pub bodies: BTreeMap<String, Arc<Body>>,
    pub materials: BTreeMap<String, Arc<Material>>,
    /// The texts of the supplied Procedures by the id in their header. `helio-procedure` reads them.
    pub procedures: BTreeMap<String, Arc<str>>,
    pub texts: Arc<Texts>,
    pub campaign: Arc<Campaign>,
    /// Of the text of all files. Whoever made a World with other content can't go on with this.
    pub hash: u64,
}

/// A folder with a `pack.toml`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pack {
    pub id: String,
    pub version: String,
    /// Its id and the lowest version that will do.
    pub needs: Vec<(String, String)>,
    pub license: String,
    pub hash: u64,
}

/// What is wrong with a file, so that its author finds it (CON-11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// From the folder of the packs.
    pub file: String,
    /// Counted from 1.
    pub line: u32,
    /// Such as `parameters.throat_diameter.step`.
    pub field: String,
    pub why: String,
}
