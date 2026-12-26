//! Generated geometry: plain arrays, no graphics (docs/tech/06, section 2).
//!
//! Scene axes: meters, y up, the origin on the ground directly below the nozzle.
//! The deflector turns the exhaust toward +x.

mod mesh;
mod stand;

pub use mesh::{MaterialId, Mesh, Vertex};
pub use stand::{EngineShape, LampSpec, StandLayout, build_scene};
