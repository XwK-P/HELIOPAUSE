//! Generated geometry: plain arrays, no graphics (docs/tech/06, section 2).
//!
//! `article` and `console` are for every part that somebody designs. The rest is the night engine's stand, modeled by hand.
//!
//! Scene axes: meters, y up, the origin on the ground directly below the nozzle.
//! The deflector turns the exhaust toward +x. The cameras stand on the +z side.

#![no_std]

extern crate alloc;

pub mod article;
mod bucket;
mod buildings;
pub mod console;
mod decks;
mod desert;
mod engine;
mod feed;
mod lamps;
mod layout;
mod mesh;
mod parts;
mod piping;
mod reflected;
mod rigging;
mod site;
mod stand;
mod steel;
mod sweep;
mod tanks;
mod text;
mod tower;
mod vec;
mod vehicles;

pub use desert::ground_height;
pub use engine::EngineShape;
pub use lamps::LampSpec;
pub use layout::StandLayout;
pub use mesh::{MaterialId, Mesh, Skin, Vertex};
pub use stand::build_scene;
